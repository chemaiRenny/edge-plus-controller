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
use elevate_characteristics::core::{ApplicationBank, OperatingMode, SystemVital};
use elevate_characteristics_roam::{Ignition, LockState, Roam, SetLock, Tamper};
use elevate_protocol::crypto::{AesCrypto, Iv, Nonce, Psk};
use elevate_protocol::v2;
use elevate_protocol::DeviceId;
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
use elevate_sdk::Publish as PublishTrait;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::mutex::Mutex;
use embassy_sync::pubsub::Subscriber as PubSubSubscriber;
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

    /// Live Elevate session, kept open across HF cycles to avoid repeated
    /// TCP + handshake overhead. Dropped when a send fails or after an
    /// LF/LowVoltage cycle (modem deactivates).
    connection: Option<ElevateClient<M::TcpStream, AesCrypto>>,

    /// True while the modem is activated (network registered, PDP context up).
    modem_active: bool,

    /// IMEI queried once on first modem activation, cached for later cycles.
    cached_imei: Option<heapless::String<16>>,

    /// Active firmware bank — reported to the OTA server each LF cycle.
    active_bank: ApplicationBank,

    /// Whether we are already inside an HF streak.
    /// Used to call the OTA server exactly once on HF entry rather than every cycle.
    in_hf: bool,
}

impl<M: CellularModem> Publisher<M> {
    /// Construct a new Publisher.
    ///
    /// # Arguments
    ///
    /// - `telemetry_ctx`    — Owned modem + endpoint URL.
    /// - `state_sub`        — Subscriber handle (paired with VCU service publisher).
    /// - `provisioning_info`— Factory provisioning data; `None` on sim/STM32.
    /// - `active_bank`      — Firmware bank currently executing (for OTA vitals).
    pub fn new(
        telemetry_ctx: TelemetryContext<M>,
        state_sub: PubSubSubscriber<'static, CriticalSectionRawMutex, SharedVehicleState, 1, 1, 1>,
        provisioning_info: Option<ProvisionInfo>,
        active_bank: ApplicationBank,
    ) -> Self {
        Self {
            telemetry_ctx,
            state_sub,
            provisioning_info,
            connection: None,
            modem_active: false,
            cached_imei: None,
            active_bank,
            in_hf: false,
        }
    }

    // ─── Private helpers ──────────────────────────────────────────────────────

    /// Activate the modem, sync NTP, and wait for network registration.
    /// No-op if the modem is already active. Matches roam-edge-xl's
    /// `ensure_server()` initialisation path.
    async fn ensure_modem_active(&mut self) -> Result<(), ClientError> {
        if self.modem_active {
            return Ok(());
        }
        let apn_str = {
            let mut apn = memory_layout::apn::Operator::Safaricom.default_apn();
            if let Some(p) = &self.provisioning_info {
                if let memory_layout::apn::Apn::Operator(op) = &p.apn {
                    apn = op.default_apn();
                }
            }
            apn
        };
        defmt::info!("Publisher: setting APN: {}", apn_str);
        self.telemetry_ctx.modem.set_apn(apn_str);

        defmt::info!("Publisher: activating modem...");
        // Order mirrors roam-edge-xl: activate → sync_ntp → wait_for_registration.
        // sync_ntp drives registration; calling wait_for_registration first races it.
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
        self.cached_imei = self.telemetry_ctx.modem.get_imei().await;
        match &self.cached_imei {
            Some(i) => defmt::info!("Publisher: IMEI: {}", i.as_str()),
            None => defmt::warn!("Publisher: IMEI unavailable, falling back to device-id announce"),
        }
        self.modem_active = true;
        Ok(())
    }

    /// Drop the session and deactivate the modem. Matches roam-edge-xl's
    /// `uninitialize()`.
    async fn uninitialize(&mut self) {
        self.connection = None;
        let _ = self.telemetry_ctx.modem.deactivate().await;
        self.modem_active = false;
    }

    /// Open a TCP connection + Elevate handshake to the main data server and
    /// store it in `self.connection`. No-op if a session is already open.
    async fn open_main_connection(&mut self) -> Result<(), ClientError> {
        if self.connection.is_some() {
            defmt::info!("Publisher: session reused (skipping TCP + handshake)");
            return Ok(());
        }
        let cloud_info = self
            .provisioning_info
            .as_ref()
            .map(|p| (p.device_id, p.url.clone()));
        let Some((device_id, url)) = cloud_info else {
            return Ok(());
        };

        const ELEVATE_PORT: u16 = 8923;
        defmt::info!("Publisher: device_id={} url={}", device_id, url.as_str());

        // Fixed shared PSK for the main data server (roam-edge-xl gen_crypto(ota_server: false)).
        let psk_bytes: [u8; 32] = [
            164u8, 247, 221, 174, 204, 176, 113, 129, 201, 151, 162, 128, 104, 227, 90, 109, 116,
            59, 144, 41, 182, 86, 153, 5, 2, 82, 254, 149, 149, 183, 6, 168,
        ];

        let micros = embassy_time::Instant::now().as_micros();
        let mut nonce_bytes = [0u8; 32];
        nonce_bytes[..8].copy_from_slice(&micros.to_le_bytes());
        let mut seed_bytes = [0u8; 16];
        seed_bytes[..8].copy_from_slice(&micros.wrapping_add(1).to_le_bytes());

        let nonce = Nonce::from(&nonce_bytes);
        let seed = Iv::from(&seed_bytes);
        let psk = Psk::from(&psk_bytes);
        let crypto = AesCrypto::new(&psk, nonce, seed).map_err(|_| ClientError::UnexpectedEof)?;

        defmt::info!(
            "Publisher: dialing TCP to {}:{}",
            url.as_str(),
            ELEVATE_PORT
        );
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
                defmt::error!(
                    "Publisher: TCP connect to {}:{} FAILED",
                    url.as_str(),
                    ELEVATE_PORT
                );
                return Err(ClientError::UnexpectedEof);
            }
        };

        let imei_ref = self.cached_imei.as_deref();
        let client =
            match ElevateClient::connect_stream(stream, device_id, imei_ref, nonce_bytes, crypto)
                .await
            {
                Ok(c) => {
                    defmt::info!("Publisher: Elevate handshake OK");
                    c
                }
                Err(e) => {
                    defmt::error!("Publisher: Elevate handshake FAILED: {:?}", e);
                    return Err(ClientError::UnexpectedEof);
                }
            };

        self.connection = Some(client);
        Ok(())
    }

    /// Encode and send all vehicle state characteristics to the main server.
    ///
    /// Takes the session from `self.connection` for the duration of the send and
    /// restores it on success. On IO error the `?` operator returns from this
    /// function (not from `publish`), dropping the session — the caller must
    /// call `uninitialize` before the next retry.
    async fn send_vitals(&mut self, state: &SharedVehicleState) -> Result<(), ClientError> {
        let Some(mut client) = self.connection.take() else {
            return Ok(()); // no provisioning info — sim / STM32 build
        };

        let timestamp = self.telemetry_ctx.modem.get_timestamp().await.ok();
        defmt::info!("Publisher: cloud session active, publishing...");

        let mut tmp = [0u8; 128];

        macro_rules! publish_field {
            ($field:expr, $char_id:expr) => {
                if let Some(ref val) = $field {
                    let len = msgpck_rs::pack_slice(&mut tmp, val).unwrap_or(0);
                    if len > 0 {
                        let msg = v2::Message::from_payload(v2::Payload::Publish(v2::Publish {
                            characteristic_id: $char_id,
                            payload: &tmp[..len],
                            timestamp,
                        }));
                        client
                            .send(&msg)
                            .await
                            .map_err(|_| ClientError::UnexpectedEof)?;
                    }
                }
            };
        }

        publish_field!(state.screen_stats, 350u16);
        publish_field!(state.ctrl_disp, 351u16);
        publish_field!(state.controller_status, 352u16);
        publish_field!(state.battery_charge, 354u16);
        publish_field!(state.battery_health, 355u16);
        publish_field!(state.battery_details, 356u16);
        publish_field!(state.battery_meta, 357u16);
        publish_field!(state.battery_ntc, 358u16);
        publish_field!(state.battery_cell_volts, 359u16);
        publish_field!(state.battery_soc_temp, 363u16);
        publish_field!(state.battery_serial, 364u16);
        publish_field!(state.ignition, 361u16);
        publish_field!(state.lock_status, 360u16);
        publish_field!(state.tamper, 362u16);

        defmt::info!("Publisher: all characteristics sent");
        self.connection = Some(client); // keep session alive for next HF cycle
        Ok(())
    }

    // ─── Public publish entry point ───────────────────────────────────────────

    /// Run one full publish cycle.
    ///
    /// Exactly mirrors roam-edge-xl's publish flow:
    ///
    /// **HF entry** (first call after a non-HF period):
    /// 1. Activate modem
    /// 2. OTA server check (retry up to 10×, non-fatal)
    /// 3. Main server publish (session reused across HF cycles)
    /// 4. On failure: `uninitialize()` — caller retries with exponential backoff
    ///
    /// **HF subsequent cycles**: skip OTA, reuse session, publish, uninitialize on failure.
    ///
    /// **LF / LowVoltage**:
    /// 1. Activate modem
    /// 2. Main server publish (capture result — do NOT return on error yet)
    /// 3. Drop main session
    /// 4. OTA server (retry up to 10×, non-fatal, **always** even if main failed)
    /// 5. `uninitialize()` — modem off until next cycle
    /// 6. Return main server result to caller
    pub async fn publish(&mut self, operating_mode: OperatingMode) -> Result<(), ClientError> {
        // ── 1. Activate modem ────────────────────────────────────────────────────
        if let Err(e) = self.ensure_modem_active().await {
            self.uninitialize().await;
            return Err(e);
        }

        // ── 2. OTA check on HF entry ─────────────────────────────────────────────
        // Called once per HF streak — before the first main-server publish.
        // Matches roam-edge-xl's high_frequency(): OTA is attempted before the
        // HF loop begins, allowing the server to queue an update immediately.
        if matches!(operating_mode, OperatingMode::HF) && !self.in_hf {
            self.publish_ota_server(operating_mode).await; // non-fatal; has internal retry
            self.in_hf = true;
        }

        // ── 3. Collect vehicle state ─────────────────────────────────────────────
        let state = self.state_sub.try_next_message_pure().unwrap_or_default();
        let mut publish_buffer = [0u8; 896];
        let offset = collect_shared_state_bytes(&state, &mut publish_buffer)
            .await
            .unwrap_or(0);
        defmt::info!("Publisher: payload assembled ({} bytes)", offset);

        // ── 4. Open main server session ──────────────────────────────────────────
        if let Err(e) = self.open_main_connection().await {
            if !matches!(operating_mode, OperatingMode::HF) {
                // LF: still attempt OTA before giving up on this cycle.
                self.publish_ota_server(operating_mode).await;
                self.in_hf = false;
            }
            self.uninitialize().await;
            return Err(e);
        }

        // ── 5. Publish to main server ────────────────────────────────────────────
        // `send_vitals` captures its own Result — the `?` inside it does NOT
        // propagate to this function. This lets LF always call OTA afterwards.
        let main_result = self.send_vitals(&state).await;

        // ── 6. HF path ───────────────────────────────────────────────────────────
        if matches!(operating_mode, OperatingMode::HF) {
            if main_result.is_err() {
                // Full uninitialize on failure — modem cold-starts on next retry.
                // Matches roam-edge-xl high_frequency_publish() → uninitialize().
                self.uninitialize().await;
            }
            defmt::info!("Publisher: HF cycle complete");
            return main_result;
        }

        // ── 7. LF / LowVoltage path ──────────────────────────────────────────────
        // Drop main session and fully deactivate the modem before attempting OTA.
        //
        // The ElevateClient TcpStream uses an async-drop: AT+QICLOSE is queued to
        // the DropPump task but has NOT executed by the time we reach here (only ~7 ms
        // after send_vitals). If we dial the OTA server while the main TCP socket is
        // still half-closing at the modem level, the first OTA AT+QIOPEN gets a 46 s
        // timeout. Calling uninitialize() here sends AT+QIDEACT which closes *all*
        // connections at the modem level immediately, giving OTA a clean slate.
        self.connection = None;
        self.uninitialize().await;

        // OTA is always attempted here — even if main publish failed.
        // Matches roam-edge-xl low_frequency(): OTA loop runs before checking result.
        self.publish_ota_server(operating_mode).await;

        // Final cleanup: OTA success leaves the modem on; all-retries-failed leaves it
        // off. uninitialize() is safe to call in either case (errors are ignored).
        self.uninitialize().await;
        self.in_hf = false;

        defmt::info!("Publisher: LF cycle complete");
        main_result
    }

    /// Connect to the OTA server and send a `SystemVital`.
    ///
    /// Retries up to 10 times with a flat 5 s wait between attempts — matching
    /// roam-edge-xl's `for _ in 0..PUBLISH_ATTEMPTS` loop with `uninitialize()`
    /// on each failure. After all 10 attempts the function returns silently;
    /// OTA failure is never fatal.
    ///
    /// On platforms without a real modem (sim, STM32) `connect_tcp` returns
    /// `Err` immediately on the first attempt and the loop exits quickly.
    async fn publish_ota_server(&mut self, operating_mode: OperatingMode) {
        let cloud_info = self.provisioning_info.as_ref().map(|p| {
            let mut psk_bytes = [0u8; 32];
            psk_bytes.copy_from_slice(&p.psk[..]);
            (p.device_id, psk_bytes)
        });
        let Some((device_id, psk_bytes)) = cloud_info else {
            return;
        };

        const OTA_HOST: &str = "23.251.128.10";
        const OTA_PORT: u16 = 8888;

        for attempt in 1u8..=10 {
            // ensure_modem_active() is a no-op when already active; on attempt 1
            // after the pre-OTA uninitialize() it powers the modem back on so
            // try_ota_once() always runs with an active modem.
            if self.ensure_modem_active().await.is_err() {
                defmt::warn!("Publisher: OTA modem activation failed, giving up");
                return;
            }
            match self
                .try_ota_once(device_id, &psk_bytes, OTA_HOST, OTA_PORT, operating_mode)
                .await
            {
                Ok(()) => {
                    defmt::info!("Publisher: OTA server session complete");
                    return;
                }
                Err(_) => {
                    defmt::warn!("Publisher: OTA attempt {}/10 failed", attempt);
                    self.uninitialize().await;
                    if attempt < 10 {
                        embassy_time::Timer::after(embassy_time::Duration::from_secs(5)).await;
                    }
                }
            }
        }
        defmt::warn!("Publisher: OTA failed all 10 attempts, continuing");
    }

    /// Single OTA connection attempt. Returns `Ok` only if the `SystemVital`
    /// was successfully sent.
    async fn try_ota_once(
        &mut self,
        device_id: DeviceId,
        psk_bytes: &[u8; 32],
        host: &str,
        port: u16,
        operating_mode: OperatingMode,
    ) -> Result<(), ClientError> {
        let micros = embassy_time::Instant::now().as_micros();
        let mut nonce_bytes = [0u8; 32];
        nonce_bytes[..8].copy_from_slice(&micros.to_le_bytes());
        let mut seed_bytes = [0u8; 16];
        seed_bytes[..8].copy_from_slice(&micros.wrapping_add(1).to_le_bytes());

        let nonce = Nonce::from(&nonce_bytes);
        let seed = Iv::from(&seed_bytes);
        let psk = Psk::from(psk_bytes);
        let crypto =
            AesCrypto::new(&psk, nonce, seed).map_err(|_| ClientError::UnexpectedEof)?;

        defmt::info!("Publisher: dialing OTA server {}:{}", host, port);
        let stream = self
            .telemetry_ctx
            .modem
            .connect_tcp(host, port)
            .await
            .map_err(|_| ClientError::UnexpectedEof)?;

        // OTA server uses device UUID announce (no IMEI).
        let mut client =
            ElevateClient::connect_stream(stream, device_id, None, nonce_bytes, crypto)
                .await
                .map_err(|_| ClientError::UnexpectedEof)?;

        let uptime_secs = embassy_time::Instant::now().as_micros() / 1_000_000;
        let mut version_map =
            heapless::LinearMap::<heapless::String<32>, heapless::String<32>, 8>::new();
        let _ = version_map.insert(
            heapless::String::try_from("application").unwrap_or_default(),
            heapless::String::try_from(env!("CARGO_PKG_VERSION")).unwrap_or_default(),
        );
        let vital = SystemVital {
            uptime: uptime_secs,
            restarts: 0,
            mode: operating_mode,
            version_map,
            active_application_bank: self.active_bank,
        };

        let mut tmp = [0u8; 128];
        let len =
            msgpck_rs::pack_slice(&mut tmp, &vital).map_err(|_| ClientError::UnexpectedEof)?;
        let msg = v2::Message::from_payload(v2::Payload::Publish(v2::Publish {
            characteristic_id: 34u16,
            payload: &tmp[..len],
            timestamp: None,
        }));
        client
            .send(&msg)
            .await
            .map_err(|_| ClientError::UnexpectedEof)?;

        defmt::info!("Publisher: OTA SystemVital sent OK");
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
