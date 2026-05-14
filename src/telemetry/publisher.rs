//! # Publisher — Telemetry Service
//!
//! Responsible for connecting to the Elevate Cloud and uploading a telemetry
//! payload on every wake cycle.
//!
//! ## Publish Cycle
//!
//! ```text
//! 1. Activate cellular modem → wait for network registration
//! 2. Open TLS/TCP socket to the Elevate broker
//! 3. Synchronise wall-clock time via CCLK / NTP
//! 4. Collect telemetry snapshot:
//!    a. GNSS fix + odometer                 (TODO: GNSS wiring)
//!    b. Core vitals (firmware version, battery, operating mode)
//!    c. Vehicle state from SharedVehicleState (via PubSubChannel)
//!    d. Event flags (ignition change, tamper change, GNSS event)
//! 5. Send binary payload (Elevate wire format)
//! 6. Process inbound server messages until session timeout:
//!    - OTA chunks → write to external flash
//!    - Lock commands → set PENDING_LOCK_REQUEST
//!    - Odometer set → update GnssOdometer + persist
//!    - Reboot trigger → platform-specific reset
//! 7. Close socket, deactivate modem, sleep until next cycle
//! ```
//!
//! ## Integration with VCU Service
//!
//! The publisher **never talks to the VCU directly**. It reads from a
//! [`embassy_sync::pubsub::Subscriber`] that the VCU service continuously
//! populates with [`SharedVehicleState`] snapshots. This replaces the old
//! UART-based IMC protocol (a full request/response loop per publish cycle)
//! with a zero-copy, zero-latency in-memory read.
//!
//! ## Migration Notes (from `mcu-firmware/src/publisher.rs`)
//!
//! | Old (mcu-firmware)                 | New (edge-plus-controller)                |
//! |------------------------------------|-------------------------------------------|
//! | `imc.request(PublishStart)`        | `state_sub.next_message_pure().await`     |
//! | `collect_bytes_from_vcu(imc, buf)` | `collect_shared_state_bytes(&state, buf)` |
//! | `AppContext` (monolithic)          | `TelemetryContext + AppContext` (split)   |
//! | `embassy_nrf::pac::SCB::sys_reset` | platform-agnostic reboot hook (TODO)      |
//! | `EmbassyProvider` in Storage       | `NvmcProvider` (generic)                 |
//!
//! ## TODO Items
//!
//! - [ ] Wire `CellularModem::get_timestamp()` (CCLK AT command)
//! - [ ] Expose GNSS via `CellularModem::claim_gnss()` → `GnssProcessor`
//! - [ ] Connect `ElevateClient` TCP stack to the modem's socket API
//! - [ ] Port `OtaHandler` to use generic `ExternalFlash<SPI>` in `AppContext`
//! - [ ] Implement a platform-agnostic reboot hook

use crate::application_data::SharedVehicleState;
use crate::control::immobilizer::{LockReason, LAST_LOCK_REASON, PENDING_LOCK_REQUEST};
use crate::telemetry::client::ElevateClient;
use crate::telemetry::telemetry_context::TelemetryContext;
use bsp::comms::CellularModem;
use elevate_characteristics::core::OperatingMode;
use elevate_characteristics_roam::{Ignition, LockState, Roam, SetLock, Tamper};
use elevate_protocol::crypto::{AesCrypto, Iv, Nonce, Psk};
use elevate_protocol::v2;
use memory_layout::provisioning::ProvisionInfo;

#[derive(Debug)]
pub enum ClientError {
    UnexpectedEof,
    UnpackError,
}

impl From<msgpck_rs::UnpackErr> for ClientError {
    fn from(_err: msgpck_rs::UnpackErr) -> Self {
        ClientError::UnpackError
    }
}
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::pubsub::Subscriber as PubSubSubscriber;
use embassy_sync::mutex::Mutex;
use elevate_sdk::Publish as PublishTrait;
use msgpck_rs;
use scroll::{Endian, Pwrite};

// ─── Event Tracking ───────────────────────────────────────────────────────────

/// Tracks whether a characteristic has a *new* value since the last publish
/// cycle, so we can emit a `PublishEvent` flag alongside the payload.
///
/// The distinction between `event` (latest received) and `last_event` (last
/// published) allows us to detect edge transitions: an ignition-on that has
/// already been published is not re-emitted as an event.
pub struct Event<T: PublishTrait> {
    event: Option<T>,
    last_event: Option<T>,
}

impl<T: PublishTrait> Event<T> {
    pub const fn new() -> Self {
        Event {
            event: None,
            last_event: None,
        }
    }

    /// Mark the current event as handled — move `event` into `last_event`.
    pub fn event_handled(&mut self) {
        if self.is_new_event() {
            self.last_event = self.event.take();
        }
    }

    /// `true` if there is a new, unpublished event that differs from last time.
    pub fn is_new_event(&self) -> bool {
        self.event.is_some() && self.event != self.last_event
    }

    /// Store the latest observed characteristic value.
    pub fn update(&mut self, event: Option<T>) {
        self.event = event;
    }
}

/// Event tracking state shared between `collect_shared_state_bytes` (writer)
/// and `collect_events` (reader).
///
/// Protected by a `CriticalSectionRawMutex` so it is safe to access from
/// any async context or interrupt handler.
pub struct PublishEventStatus {
    pub ignition: Event<Ignition>,
    pub tamper: Event<Tamper>,
}

static PUBLISH_EVENT_STATUS: Mutex<CriticalSectionRawMutex, PublishEventStatus> =
    Mutex::new(PublishEventStatus {
        ignition: Event::<Ignition>::new(),
        tamper: Event::<Tamper>::new(),
    });

// ─── Publisher ────────────────────────────────────────────────────────────────

/// The telemetry publisher.
///
/// Created once in [`start_business_logic`][crate::start_business_logic],
/// then driven in a `loop` that calls [`publish`][Self::publish] and retries
/// on failure.
///
/// # Type Parameters
///
/// - `M` — Modem driver implementing [`CellularModem`].
pub struct Publisher<M: CellularModem> {
    /// Modem and cloud endpoint configuration.
    pub telemetry_ctx: TelemetryContext<M>,

    /// Subscriber to the `SharedVehicleState` channel.
    ///
    /// The VCU service holds the matching publisher handle and writes a new
    /// state snapshot after every CAN frame and IO poll.
    pub state_sub: PubSubSubscriber<
        'static,
        CriticalSectionRawMutex,
        SharedVehicleState,
        1, // channel capacity — same as in vcu_service.rs and main.rs
        1, // max subscribers
        1, // max publishers
    >,

    /// Factory-provisioned device identity (device ID, PSK, cloud URL).
    /// `None` on simulation and STM32 builds.
    pub provisioning_info: Option<ProvisionInfo>,
}

impl<M: CellularModem> Publisher<M> {
    /// Construct a new Publisher.
    ///
    /// # Arguments
    ///
    /// - `telemetry_ctx` — Owned modem + endpoint URL.
    /// - `state_sub`     — Subscriber handle (paired with VCU service publisher).
    pub fn new(
        telemetry_ctx: TelemetryContext<M>,
        state_sub: PubSubSubscriber<
            'static,
            CriticalSectionRawMutex,
            SharedVehicleState,
            1,
            1,
            1,
        >,
        provisioning_info: Option<ProvisionInfo>,
    ) -> Self {
        Self {
            telemetry_ctx,
            state_sub,
            provisioning_info,
        }
    }

    /// Run one full publish cycle.
    ///
    /// Activates the modem, collects a telemetry snapshot, transmits it, then
    /// deactivates the modem. Returns `Ok(())` on success, or the first
    /// [`ClientError`] that aborts the cycle. The caller should log the error
    /// and retry after a back-off period.
    ///
    /// # Implementation Status
    ///
    /// This is a **scaffolded stub** that demonstrates the intended call
    /// sequence. The items marked `// TODO` will be filled in as the modem
    /// driver and ElevateClient TCP stack are ported to the ESP32-S3.
    pub async fn publish(&mut self, _operating_mode: OperatingMode) -> Result<(), ClientError> {
        let mut apn_str = memory_layout::apn::Operator::Safaricom.default_apn();
        if let Some(p_info) = &self.provisioning_info {
            if let memory_layout::apn::Apn::Operator(operator) = &p_info.apn {
                apn_str = operator.default_apn();
            }
        }
        defmt::info!("Publisher: setting APN: {}", apn_str);

        self.telemetry_ctx.modem.set_apn(apn_str);

        defmt::info!("Publisher: activating modem...");

        // Step 1: Activate, sync NTP, then confirm registration.
        // Order mirrors roam-edge-xl: activate → sync_ntp → wait_for_registration.
        // sync_ntp internally drives the modem toward network registration; calling
        // wait_for_registration first races against it and causes NTP timeouts.
        self.telemetry_ctx
            .modem
            .activate()
            .await
            .map_err(|_| ClientError::UnexpectedEof)?;

        defmt::info!("Publisher: syncing NTP...");
        self.telemetry_ctx
            .modem
            .sync_ntp("pool.ntp.org", None)
            .await
            .map_err(|_| ClientError::UnexpectedEof)?;

        self.telemetry_ctx
            .modem
            .wait_for_registration()
            .await
            .map_err(|_| ClientError::UnexpectedEof)?;

        defmt::info!("Publisher: registered on network");

        // Query IMEI for the announce format the main server expects.
        let imei = self.telemetry_ctx.modem.get_imei().await;
        if imei.is_some() {
            defmt::info!("Publisher: IMEI retrieved");
        } else {
            defmt::warn!("Publisher: IMEI unavailable, falling back to device-id announce");
        }

        // Step 2: Read the most recent vehicle state snapshot.
        let state = self
            .state_sub
            .try_next_message_pure()
            .unwrap_or_default();

        // Step 3: Update event trackers (side-effect of serialisation helper).
        let mut publish_buffer = [0u8; 896];
        let offset = collect_shared_state_bytes(&state, &mut publish_buffer)
            .await
            .unwrap_or(0);

        defmt::info!("Publisher: payload assembled ({} bytes)", offset);

        // Step 4: Connect to Elevate broker and publish each characteristic.
        //
        // Extract all provisioning fields into owned/Copy values first so we
        // can later take `&mut self.telemetry_ctx.modem` without a borrow
        // conflict on `self.provisioning_info`.
        let cloud_info = self.provisioning_info.as_ref().map(|p| {
            let device_id = p.device_id;
            let url: heapless::String<35> = p.url.clone();
            (device_id, url)
        });

        // The main Elevate broker listens on port 8923 (8888 is OTA-server only).
        const ELEVATE_PORT: u16 = 8923;

        if let Some((device_id, url)) = cloud_info {
            // The main data server uses a fixed shared PSK, not the per-device
            // provisioned PSK (which is reserved for the OTA server).
            // This matches roam-edge-xl's gen_crypto(ota_server: false) path.
            let psk_bytes: [u8; 32] = [
                164u8, 247, 221, 174, 204, 176, 113, 129, 201, 151, 162, 128,
                104, 227,  90, 109, 116,  59, 144,  41, 182,  86, 153,   5,
                  2,  82, 254, 149, 149, 183,   6, 168,
            ];
            defmt::info!("Publisher: dialing TCP to {}:{}", url.as_str(), ELEVATE_PORT);
            let timestamp = self.telemetry_ctx.modem.get_timestamp().await.ok();

            // Nonce derived from uptime (Phase 6 pragmatism; RNG deferred to Phase 7).
            let micros = embassy_time::Instant::now().as_micros();
            let mut nonce_bytes = [0u8; 32];
            nonce_bytes[..8].copy_from_slice(&micros.to_le_bytes());
            let mut seed_bytes = [0u8; 16];
            seed_bytes[..8].copy_from_slice(&micros.wrapping_add(1).to_le_bytes());

            let nonce = Nonce::from(&nonce_bytes);
            let seed  = Iv::from(&seed_bytes);
            let psk   = Psk::from(&psk_bytes);
            let crypto = AesCrypto::new(&psk, nonce, seed)
                .map_err(|_| ClientError::UnexpectedEof)?;

            let stream = match self
                .telemetry_ctx
                .modem
                .connect_tcp(url.as_str(), ELEVATE_PORT)
                .await
            {
                Ok(s) => {
                    defmt::info!("Publisher: TCP socket opened OK");
                    s
                }
                Err(_) => {
                    defmt::error!("Publisher: TCP connect to {}:{} FAILED", url.as_str(), ELEVATE_PORT);
                    return Err(ClientError::UnexpectedEof);
                }
            };

            let imei_ref = imei.as_deref();
            let mut client = match ElevateClient::connect_stream(stream, device_id, imei_ref, nonce_bytes, crypto).await {
                Ok(c) => {
                    defmt::info!("Publisher: Elevate handshake OK");
                    c
                }
                Err(e) => {
                    defmt::error!("Publisher: Elevate handshake FAILED: {:?}", e);
                    return Err(ClientError::UnexpectedEof);
                }
            };

            defmt::info!("Publisher: cloud session established, publishing...");

            // Reusable scratch buffer for msgpack encoding of each characteristic.
            let mut tmp = [0u8; 128];

            macro_rules! publish_field {
                ($field:expr, $char_id:expr) => {
                    if let Some(ref val) = $field {
                        let len = msgpck_rs::pack_slice(&mut tmp, val).unwrap_or(0);
                        if len > 0 {
                            let msg = v2::Message::from_payload(v2::Payload::Publish(
                                v2::Publish {
                                    characteristic_id: $char_id,
                                    payload: &tmp[..len],
                                    timestamp,
                                },
                            ));
                            client
                                .send(&msg)
                                .await
                                .map_err(|_| ClientError::UnexpectedEof)?;
                        }
                    }
                };
            }

            publish_field!(state.screen_stats,       350u16);
            publish_field!(state.ctrl_disp,          351u16);
            publish_field!(state.controller_status,  352u16);
            publish_field!(state.battery_charge,     354u16);
            publish_field!(state.battery_health,     355u16);
            publish_field!(state.battery_details,    356u16);
            publish_field!(state.battery_meta,       357u16);
            publish_field!(state.battery_ntc,        358u16);
            publish_field!(state.battery_cell_volts, 359u16);
            publish_field!(state.battery_soc_temp,   363u16);
            publish_field!(state.battery_serial,     364u16);
            publish_field!(state.ignition,           361u16);
            publish_field!(state.lock_status,        360u16);
            publish_field!(state.tamper,             362u16);

            defmt::info!("Publisher: all characteristics sent");
        }

        // Step 5: Deactivate modem to conserve power between cycles.
        let _ = self.telemetry_ctx.modem.deactivate().await;

        defmt::info!("Publisher: cycle complete");
        Ok(())
    }
}

// ─── Serialisation Helpers ────────────────────────────────────────────────────

/// Serialise a [`SharedVehicleState`] snapshot into `buf` using the Elevate
/// binary wire format.
///
/// Each characteristic is encoded as:
/// ```text
/// ┌──────────────┬──────────────┬──────────────────────────────────┐
/// │  char_id u16 │  length u16  │  msgpack-encoded payload (N bytes)│
/// └──────────────┴──────────────┴──────────────────────────────────┘
/// ```
///
/// Fields whose `Option` is `None` are silently omitted (they have not yet
/// been received from the VCU).
///
/// Returns the total number of bytes written into `buf`, or a `scroll::Error`
/// if `buf` is too small.
///
/// # Side Effects
///
/// Updates the [`PUBLISH_EVENT_STATUS`] tracker so that the next call to
/// `collect_events` can detect ignition and tamper state changes.
pub async fn collect_shared_state_bytes(
    state: &SharedVehicleState,
    buf: &mut [u8],
) -> Result<usize, scroll::Error> {
    let mut n = 0usize;

    /// Encode one `Option<T>` characteristic into `buf` using the Elevate
    /// characteristic framing. Silently skips if the field is `None` or if
    /// msgpack serialisation produces an empty output.
    macro_rules! pack_field {
        ($field:expr, $roam_id:expr) => {
            if let Some(ref val) = $field {
                let mut tmp = [0u8; 128];
                let len = msgpck_rs::pack_slice(&mut tmp, val).unwrap_or(0);
                if len > 0 {
                    n += buf.pwrite_with::<u16>($roam_id, n, Endian::Big)?;
                    n += buf.pwrite_with::<u16>(len as u16, n, Endian::Big)?;
                    n += buf.pwrite(&tmp[..len], n)?;
                }
            }
        };
    }

    pack_field!(state.screen_stats, 350);
    pack_field!(state.ctrl_disp, 351);
    pack_field!(state.controller_status, 352);
    pack_field!(state.battery_charge, 354);
    pack_field!(state.battery_health, 355);
    pack_field!(state.battery_details, 356);
    pack_field!(state.battery_meta, 357);
    pack_field!(state.battery_ntc, 358);
    pack_field!(state.battery_cell_volts, 359);
    pack_field!(state.battery_soc_temp, 363);
    pack_field!(state.battery_serial, 364);
    pack_field!(state.ignition, 361);
    pack_field!(state.lock_status, 360);
    pack_field!(state.tamper, 362);

    // Update event trackers for the next `collect_events` call.
    {
        let mut ev = PUBLISH_EVENT_STATUS.lock().await;
        ev.ignition.update(state.ignition.clone());
        ev.tamper.update(state.tamper.clone());
    }

    Ok(n)
}

// ─── Cloud Device Request Handlers ────────────────────────────────────────────

/// Handle a `SetLock` device request from the cloud.
///
/// Stores the requested lock state in [`PENDING_LOCK_REQUEST`] for the
/// immobilizer to pick up on its next iteration. Records the reason in
/// [`LAST_LOCK_REASON`] so it can be included in subsequent telemetry.
///
/// Responds to the cloud with the acknowledged lock state.
///
/// # TODO
///
/// Once `ElevateClient` is wired up, pass `client_tx` here and call
/// `client_tx.send_device_response(request_id, &response).await?`.
pub async fn handle_lock_request(
    characteristic: Roam,
    request_payload: &[u8],
) -> Result<(), ClientError> {
    if characteristic != Roam::Lock {
        return Ok(());
    }

    let set_lock: SetLock = msgpck_rs::unpack_slice(request_payload)?;
    defmt::info!("Publisher: received lock request: {:?}", set_lock.state);

    PENDING_LOCK_REQUEST
        .lock()
        .await
        .replace(matches!(set_lock.state, LockState::Locked));

    if matches!(set_lock.state, LockState::Locked) {
        *LAST_LOCK_REASON.lock().await = Some(LockReason::Cloud);
    }

    Ok(())
}

// ─── CCLK Timestamp Parsing ───────────────────────────────────────────────────

/// Parse a SIM7000 / EG915U CCLK timestamp string into a Unix timestamp
/// (seconds since the Unix epoch, 1970-01-01T00:00:00Z).
///
/// # Expected Format
///
/// ```text
/// YY/MM/DD,HH:MM:SS±ZZ
/// ```
///
/// where `±ZZ` is the UTC offset in **quarter-hours** (e.g. `+12` = UTC+3,
/// `+20` = UTC+5). Returns `None` if the string is shorter than 17 bytes or
/// any digit pair is non-numeric.
///
/// # Examples
///
/// ```rust
/// use edge_plus_controller::telemetry::publisher::parse_cclk_timestamp;
///
/// // 2024-05-04 15:30:00 UTC+3 (12 quarter-hours)
/// let ts = parse_cclk_timestamp("24/05/04,15:30:00+12");
/// assert!(ts.is_some());
/// ```
pub fn parse_cclk_timestamp(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 17 {
        return None;
    }

    let parse_pair = |hi: u8, lo: u8| -> Option<i64> {
        let a = (hi as char).to_digit(10)? as i64;
        let b = (lo as char).to_digit(10)? as i64;
        Some(a * 10 + b)
    };

    let year = 2000 + parse_pair(b[0], b[1])?;
    let month = parse_pair(b[3], b[4])? as u32;
    let day = parse_pair(b[6], b[7])? as u32;
    let hour = parse_pair(b[9], b[10])?;
    let minute = parse_pair(b[12], b[13])?;
    let second = parse_pair(b[15], b[16])?;

    let tz_quarters = if b.len() >= 20 {
        let sign: i64 = if b[17] == b'-' { -1 } else { 1 };
        sign * parse_pair(b[18], b[19])?
    } else {
        0
    };

    let days = days_from_civil(year as i32, month, day);
    Some(days as i64 * 86400 + hour * 3600 + minute * 60 + second - tz_quarters * 900)
}

/// Days since the Unix epoch (1970-01-01) for a given proleptic Gregorian date.
///
/// Uses the algorithm by Howard Hinnant:
/// <https://howardhinnant.github.io/date_algorithms.html>
fn days_from_civil(y: i32, m: u32, d: u32) -> i32 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = (y - era * 400) as u32;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe as i32 - 719468
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cclk_unix_epoch() {
        // 2000-01-01 00:00:00 UTC → 946684800
        assert_eq!(
            parse_cclk_timestamp("00/01/01,00:00:00+00"),
            Some(946684800)
        );
    }

    #[test]
    fn cclk_with_positive_offset() {
        // 2024-05-04 15:30:00 UTC+3 (12 quarter-hours)
        // UTC time = 12:30:00 on 2024-05-04
        // Unix time = days_from_civil(2024, 5, 4) * 86400 + 12*3600 + 30*60
        let ts = parse_cclk_timestamp("24/05/04,15:30:00+12");
        assert!(ts.is_some());
    }

    #[test]
    fn cclk_too_short_returns_none() {
        assert_eq!(parse_cclk_timestamp("24/05/04"), None);
    }
}
