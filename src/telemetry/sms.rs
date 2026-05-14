use bsp::comms::{ReceivedSms, SmsHandler};
use core::fmt::Write as FmtWrite;
use heapless::String;

use crate::control::immobilizer::{LockReason, LAST_LOCK_REASON, PENDING_LOCK_REQUEST};
use crate::telemetry::gnss_state::LAST_GNSS;

// ─── SMS password ─────────────────────────────────────────────────────────────

const SMS_PASSWORD: &str = "test 7182";

// ─── Commands ─────────────────────────────────────────────────────────────────

#[derive(Debug, defmt::Format)]
pub enum SmsCommand {
    Test,
    /// Reply with the latest GNSS fix (lat, lon, Google Maps URL).
    Ggps,
    /// Reply with the current immobilizer relay state.
    GetIo,
    /// Set the immobilizer relay. `true` = lock, `false` = unlock.
    SetDigOut(bool),
    /// Trigger a software reset.
    CpuReset,
    /// Reply with the last lock reason string.
    GetLockReason,
}

impl SmsCommand {
    pub fn from_sms(text: &str) -> Option<Self> {
        let text = text.trim();
        let command = text.strip_prefix(SMS_PASSWORD)?.trim();

        if command.starts_with("test") {
            return Some(SmsCommand::Test);
        }
        if command.starts_with("ggps") {
            return Some(SmsCommand::Ggps);
        }
        if command.starts_with("getio") {
            return Some(SmsCommand::GetIo);
        }
        if command.starts_with("cpureset") {
            return Some(SmsCommand::CpuReset);
        }
        if command.starts_with("getlockreason") {
            return Some(SmsCommand::GetLockReason);
        }

        if command.starts_with("setdigout") {
            let (_, val_str) = command.split_once(' ')?;
            return match val_str.trim().parse::<u8>().ok()? {
                0 => Some(SmsCommand::SetDigOut(false)),
                1 => Some(SmsCommand::SetDigOut(true)),
                _ => None,
            };
        }

        None
    }
}

// ─── Handler ──────────────────────────────────────────────────────────────────

/// Process one inbound SMS and return the reply body.
///
/// Returns `None` if the SMS does not contain a valid password-prefixed command.
pub async fn handle_sms(sms: &ReceivedSms) -> Option<String<160>> {
    let command = SmsCommand::from_sms(&sms.message)?;
    defmt::info!("SMS command from {}: {:?}", sms.sender.as_str(), command);

    let response: String<160> = match command {
        SmsCommand::Test => "test received".into(),

        SmsCommand::Ggps => {
            let fix = LAST_GNSS.lock().await.clone();
            let mut msg = String::new();
            match fix {
                Some(f) if f.fix_quality > 0 => {
                    write!(
                        msg,
                        "Lat:{} Lon:{} http://maps.google.com/?q={},{}",
                        f.latitude, f.longitude, f.latitude, f.longitude
                    )
                    .ok()?;
                }
                _ => {
                    write!(msg, "No GPS fix").ok()?;
                }
            }
            msg
        }

        SmsCommand::GetIo => {
            let pending = PENDING_LOCK_REQUEST.lock().await;
            let locked = pending.unwrap_or(false);
            if locked {
                "DO1:1".into()
            } else {
                "DO1:0".into()
            }
        }

        SmsCommand::SetDigOut(val) => {
            *PENDING_LOCK_REQUEST.lock().await = Some(val);
            if val {
                *LAST_LOCK_REASON.lock().await = Some(LockReason::Sms);
            }
            let mut msg = String::new();
            write!(msg, "DO1: will be set to {}", val as u8).ok()?;
            msg
        }

        SmsCommand::CpuReset => {
            defmt::warn!("SMS: cpureset requested — resetting");
            defmt::flush();
            // Platform-agnostic reset: panic triggers the configured panic handler.
            // On ESP32 this calls esp_restart(); on STM32 it calls NVIC::sys_reset().
            panic!("sms cpureset");
        }

        SmsCommand::GetLockReason => match *LAST_LOCK_REASON.lock().await {
            Some(LockReason::SimCardNotDetected) => "LR:no_sim".into(),
            Some(LockReason::Cloud) => "LR:cloud".into(),
            Some(LockReason::Sms) => "LR:sms".into(),
            None => "LR:none".into(),
        },
    };

    Some(response)
}

// ─── SMS loop ─────────────────────────────────────────────────────────────────

/// Continuously receive and handle inbound SMS commands.
///
/// `sms` is an independently-owned [`SmsHandler`] that shares the underlying
/// AT command channel with the publisher's modem handle. No external mutex is
/// needed — the EG915U driver serialises AT commands internally. On platforms
/// with no modem (`NullSmsStream`) this loop parks forever without burning CPU.
pub async fn sms_loop(mut sms: impl SmsHandler) -> ! {
    loop {
        match sms.wait_for_sms().await {
            Ok(received) => {
                if let Some(reply) = handle_sms(&received).await {
                    if let Err(_) = sms.send_sms(received.sender.as_str(), reply.as_str()).await {
                        defmt::warn!("SMS: failed to send reply to {}", received.sender.as_str());
                    }
                } else {
                    defmt::warn!(
                        "SMS: unrecognised command from {}",
                        received.sender.as_str()
                    );
                }
            }
            Err(_) => {
                embassy_time::Timer::after(embassy_time::Duration::from_millis(100)).await;
            }
        }
    }
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_test_command() {
        let cmd = SmsCommand::from_sms("test 7182 test");
        assert!(matches!(cmd, Some(SmsCommand::Test)));
    }

    #[test]
    fn parses_setdigout_lock() {
        let cmd = SmsCommand::from_sms("test 7182 setdigout 1");
        assert!(matches!(cmd, Some(SmsCommand::SetDigOut(true))));
    }

    #[test]
    fn parses_setdigout_unlock() {
        let cmd = SmsCommand::from_sms("test 7182 setdigout 0");
        assert!(matches!(cmd, Some(SmsCommand::SetDigOut(false))));
    }

    #[test]
    fn rejects_wrong_password() {
        assert!(SmsCommand::from_sms("wrong 1234 test").is_none());
    }

    #[test]
    fn rejects_unknown_command() {
        assert!(SmsCommand::from_sms("test 7182 unknowncmd").is_none());
    }

    #[test]
    fn parses_ggps() {
        assert!(matches!(
            SmsCommand::from_sms("test 7182 ggps"),
            Some(SmsCommand::Ggps)
        ));
    }

    #[test]
    fn parses_get_lock_reason() {
        assert!(matches!(
            SmsCommand::from_sms("test 7182 getlockreason"),
            Some(SmsCommand::GetLockReason)
        ));
    }
}
