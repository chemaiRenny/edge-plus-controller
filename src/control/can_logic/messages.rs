// Generated code!
#![allow(unused_comparisons, unreachable_patterns)]
#![allow(clippy::let_and_return, clippy::eq_op)]
#![allow(
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::absurd_extreme_comparisons
)]
#![deny(clippy::integer_arithmetic)]

//! Message definitions from file `"roam.dbc"`
//!
//! - Version: `Version("HIPBNYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYY/4/%%%/4/'%**4YYY///")`

#[cfg(feature = "arb")]
use arbitrary::{Arbitrary, Unstructured};
use bitvec::prelude::*;
use core::ops::BitOr;

/// All messages
#[derive(Clone)]
#[cfg_attr(feature = "debug", derive(Debug))]
pub enum Messages {
    /// SCREEN_STATS
    ScreenStats(ScreenStats),
    /// CTRL_DISP
    CtrlDisp(CtrlDisp),
    /// CONTROLLER_STATUS
    ControllerStatus(ControllerStatus),
    /// VECTOR__INDEPENDENT_SIG_MSG
    VectorIndependentSigMsg(VectorIndependentSigMsg),
    /// QS_CONTROLLER_SCREEN
    QsControllerScreen(QsControllerScreen),
    /// SP_BATTERY_1
    SpBattery1(SpBattery1),
    /// SP_BATTERY_2
    SpBattery2(SpBattery2),
    /// SP_BATTERY_18
    SpBattery18(SpBattery18),
    /// SP_BATTERY_19
    SpBattery19(SpBattery19),
    /// SP_BATTERY_3
    SpBattery3(SpBattery3),
    /// SP_BATTERY_6
    SpBattery6(SpBattery6),
    /// SP_BATTERY_5
    SpBattery5(SpBattery5),
    /// SP_BATTERY_4
    SpBattery4(SpBattery4),
    /// SP_BATTERY_7
    SpBattery7(SpBattery7),
    /// SP_BATTERY_8
    SpBattery8(SpBattery8),
    /// SP_BATTERY_9
    SpBattery9(SpBattery9),
    /// SP_BATTERY_10
    SpBattery10(SpBattery10),
    /// SP_BATTERY_11
    SpBattery11(SpBattery11),
    /// SP_BATTERY_12
    SpBattery12(SpBattery12),
    /// SP_BATTERY_13
    SpBattery13(SpBattery13),
    /// SP_BATTERY_14
    SpBattery14(SpBattery14),
    /// SP_BATTERY_15
    SpBattery15(SpBattery15),
    /// SP_BATTERY_16
    SpBattery16(SpBattery16),
    /// SP_BATTERY_17
    SpBattery17(SpBattery17),
    /// SP_BATTERY_20
    SpBattery20(SpBattery20),
    /// SP_BATTERY_21
    SpBattery21(SpBattery21),
    /// SP_BATTERY_22
    SpBattery22(SpBattery22),
}

impl Messages {
    /// Read message from CAN frame
    #[inline(never)]
    pub fn from_can_message(id: u32, payload: &[u8]) -> Result<Self, CanError> {
        use core::convert::TryFrom;

        let res = match id {
            270930010 => Messages::ScreenStats(ScreenStats::try_from(payload)?),
            270929954 => Messages::CtrlDisp(CtrlDisp::try_from(payload)?),
            270929955 => Messages::ControllerStatus(ControllerStatus::try_from(payload)?),
            3221225472 => {
                Messages::VectorIndependentSigMsg(VectorIndependentSigMsg::try_from(payload)?)
            }
            270929954 => Messages::QsControllerScreen(QsControllerScreen::try_from(payload)?),
            256 => Messages::SpBattery1(SpBattery1::try_from(payload)?),
            257 => Messages::SpBattery2(SpBattery2::try_from(payload)?),
            270930001 => Messages::SpBattery18(SpBattery18::try_from(payload)?),
            270930002 => Messages::SpBattery19(SpBattery19::try_from(payload)?),
            258 => Messages::SpBattery3(SpBattery3::try_from(payload)?),
            261 => Messages::SpBattery6(SpBattery6::try_from(payload)?),
            260 => Messages::SpBattery5(SpBattery5::try_from(payload)?),
            259 => Messages::SpBattery4(SpBattery4::try_from(payload)?),
            262 => Messages::SpBattery7(SpBattery7::try_from(payload)?),
            263 => Messages::SpBattery8(SpBattery8::try_from(payload)?),
            264 => Messages::SpBattery9(SpBattery9::try_from(payload)?),
            265 => Messages::SpBattery10(SpBattery10::try_from(payload)?),
            266 => Messages::SpBattery11(SpBattery11::try_from(payload)?),
            267 => Messages::SpBattery12(SpBattery12::try_from(payload)?),
            268 => Messages::SpBattery13(SpBattery13::try_from(payload)?),
            269 => Messages::SpBattery14(SpBattery14::try_from(payload)?),
            270 => Messages::SpBattery15(SpBattery15::try_from(payload)?),
            271 => Messages::SpBattery16(SpBattery16::try_from(payload)?),
            272 => Messages::SpBattery17(SpBattery17::try_from(payload)?),
            273 => Messages::SpBattery20(SpBattery20::try_from(payload)?),
            274 => Messages::SpBattery21(SpBattery21::try_from(payload)?),
            275 => Messages::SpBattery22(SpBattery22::try_from(payload)?),
            n => return Err(CanError::UnknownMessageId(n)),
        };
        Ok(res)
    }
}

/// SCREEN_STATS
///
/// - ID: 270930010 (0x1026105a)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct ScreenStats {
    raw: [u8; 8],
}

impl ScreenStats {
    pub const MESSAGE_ID: u32 = 270930010;

    pub const ODOMETER_MIN: u32 = 0_u32;
    pub const ODOMETER_MAX: u32 = 99999_u32;
    pub const TRIPMETER_MIN: f32 = 0_f32;
    pub const TRIPMETER_MAX: f32 = 1024_f32;
    pub const SPEED_DISPLAY_MIN: u8 = 0_u8;
    pub const SPEED_DISPLAY_MAX: u8 = 199_u8;
    pub const COUNT_MIN: u16 = 0_u16;
    pub const COUNT_MAX: u16 = 65535_u16;

    /// Construct new SCREEN_STATS from values
    pub fn new(
        odometer: u32,
        tripmeter: f32,
        speed_display: u8,
        count: u16,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_odometer(odometer)?;
        res.set_tripmeter(tripmeter)?;
        res.set_speed_display(speed_display)?;
        res.set_count(count)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// Odometer
    ///
    /// - Min: 0
    /// - Max: 99999
    /// - Unit: "Total distance driven in kilometers"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn odometer(&self) -> u32 {
        self.odometer_raw()
    }

    /// Get raw value of Odometer
    ///
    /// - Start bit: 0
    /// - Signal size: 24 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn odometer_raw(&self) -> u32 {
        let signal = self.raw.view_bits::<Lsb0>()[0..24].load_le::<u32>();

        signal
    }

    /// Set value of Odometer
    #[inline(always)]
    pub fn set_odometer(&mut self, value: u32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u32 || 99999_u32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270930010,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[0..24].store_le(value);
        Ok(())
    }

    /// Tripmeter
    ///
    /// - Min: 0
    /// - Max: 1024
    /// - Unit: "Trip distance in kilometers"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn tripmeter(&self) -> f32 {
        self.tripmeter_raw()
    }

    /// Get raw value of Tripmeter
    ///
    /// - Start bit: 24
    /// - Signal size: 16 bits
    /// - Factor: 0.1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn tripmeter_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Lsb0>()[24..40].load_le::<u16>();

        let factor = 0.1_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of Tripmeter
    #[inline(always)]
    pub fn set_tripmeter(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 1024_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270930010,
            });
        }
        let factor = 0.1_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Lsb0>()[24..40].store_le(value);
        Ok(())
    }

    /// SpeedDisplay
    ///
    /// - Min: 0
    /// - Max: 199
    /// - Unit: "km/h"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn speed_display(&self) -> u8 {
        self.speed_display_raw()
    }

    /// Get raw value of SpeedDisplay
    ///
    /// - Start bit: 40
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn speed_display_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[40..48].load_le::<u8>();

        signal
    }

    /// Set value of SpeedDisplay
    #[inline(always)]
    pub fn set_speed_display(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 199_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270930010,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[40..48].store_le(value);
        Ok(())
    }

    /// Count
    ///
    /// - Min: 0
    /// - Max: 65535
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn count(&self) -> u16 {
        self.count_raw()
    }

    /// Get raw value of Count
    ///
    /// - Start bit: 48
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn count_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Lsb0>()[48..64].load_le::<u16>();

        signal
    }

    /// Set value of Count
    #[inline(always)]
    pub fn set_count(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 65535_u16 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270930010,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[48..64].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for ScreenStats {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for ScreenStats {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("ScreenStats")
                .field("odometer", &self.odometer())
                .field("tripmeter", &self.tripmeter())
                .field("speed_display", &self.speed_display())
                .field("count", &self.count())
                .finish()
        } else {
            f.debug_tuple("ScreenStats").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for ScreenStats {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let odometer = u.int_in_range(0..=99999)?;
        let tripmeter = u.float_in_range(0_f32..=1024_f32)?;
        let speed_display = u.int_in_range(0..=199)?;
        let count = u.int_in_range(0..=65535)?;
        ScreenStats::new(odometer, tripmeter, speed_display, count)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// CTRL_DISP
///
/// - ID: 270929954 (0x10261022)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct CtrlDisp {
    raw: [u8; 8],
}

impl CtrlDisp {
    pub const MESSAGE_ID: u32 = 270929954;

    pub const PRND_MIN: u8 = 0_u8;
    pub const PRND_MAX: u8 = 3_u8;
    pub const GEARS_MIN: f32 = 1_f32;
    pub const GEARS_MAX: f32 = 4_f32;
    pub const RPM_MIN: u16 = 0_u16;
    pub const RPM_MAX: u16 = 0_u16;
    pub const BATTERY_VOLTAGE_MIN: f32 = 0_f32;
    pub const BATTERY_VOLTAGE_MAX: f32 = 0_f32;
    pub const BATTERY_CURRENT_MIN: f32 = 0_f32;
    pub const BATTERY_CURRENT_MAX: f32 = 0_f32;

    /// Construct new CTRL_DISP from values
    pub fn new(
        moto_error: bool,
        hall_error: bool,
        throttle_error: bool,
        controller_error: bool,
        brake_error: bool,
        lamehome: bool,
        lock_moto_mark: bool,
        brake_mark: bool,
        cruise_mark: bool,
        side_brake_mark: bool,
        prnd: u8,
        gears: f32,
        rpm: u16,
        battery_voltage: f32,
        battery_current: f32,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_moto_error(moto_error)?;
        res.set_hall_error(hall_error)?;
        res.set_throttle_error(throttle_error)?;
        res.set_controller_error(controller_error)?;
        res.set_brake_error(brake_error)?;
        res.set_lamehome(lamehome)?;
        res.set_lock_moto_mark(lock_moto_mark)?;
        res.set_brake_mark(brake_mark)?;
        res.set_cruise_mark(cruise_mark)?;
        res.set_side_brake_mark(side_brake_mark)?;
        res.set_prnd(prnd)?;
        res.set_gears(gears)?;
        res.set_rpm(rpm)?;
        res.set_battery_voltage(battery_voltage)?;
        res.set_battery_current(battery_current)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// MotoError
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn moto_error(&self) -> bool {
        self.moto_error_raw()
    }

    /// Get raw value of MotoError
    ///
    /// - Start bit: 0
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn moto_error_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[0..1].load_le::<u8>();

        signal == 1
    }

    /// Set value of MotoError
    #[inline(always)]
    pub fn set_moto_error(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[0..1].store_le(value);
        Ok(())
    }

    /// HallError
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn hall_error(&self) -> bool {
        self.hall_error_raw()
    }

    /// Get raw value of HallError
    ///
    /// - Start bit: 1
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn hall_error_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[1..2].load_le::<u8>();

        signal == 1
    }

    /// Set value of HallError
    #[inline(always)]
    pub fn set_hall_error(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[1..2].store_le(value);
        Ok(())
    }

    /// ThrottleError
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn throttle_error(&self) -> bool {
        self.throttle_error_raw()
    }

    /// Get raw value of ThrottleError
    ///
    /// - Start bit: 2
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn throttle_error_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[2..3].load_le::<u8>();

        signal == 1
    }

    /// Set value of ThrottleError
    #[inline(always)]
    pub fn set_throttle_error(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[2..3].store_le(value);
        Ok(())
    }

    /// ControllerError
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn controller_error(&self) -> bool {
        self.controller_error_raw()
    }

    /// Get raw value of ControllerError
    ///
    /// - Start bit: 3
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn controller_error_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[3..4].load_le::<u8>();

        signal == 1
    }

    /// Set value of ControllerError
    #[inline(always)]
    pub fn set_controller_error(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[3..4].store_le(value);
        Ok(())
    }

    /// BrakeError
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn brake_error(&self) -> bool {
        self.brake_error_raw()
    }

    /// Get raw value of BrakeError
    ///
    /// - Start bit: 4
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn brake_error_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[4..5].load_le::<u8>();

        signal == 1
    }

    /// Set value of BrakeError
    #[inline(always)]
    pub fn set_brake_error(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[4..5].store_le(value);
        Ok(())
    }

    /// Lamehome
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn lamehome(&self) -> bool {
        self.lamehome_raw()
    }

    /// Get raw value of Lamehome
    ///
    /// - Start bit: 5
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn lamehome_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[5..6].load_le::<u8>();

        signal == 1
    }

    /// Set value of Lamehome
    #[inline(always)]
    pub fn set_lamehome(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[5..6].store_le(value);
        Ok(())
    }

    /// LockMotoMark
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: "1=Lock"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn lock_moto_mark(&self) -> bool {
        self.lock_moto_mark_raw()
    }

    /// Get raw value of LockMotoMark
    ///
    /// - Start bit: 8
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn lock_moto_mark_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[8..9].load_le::<u8>();

        signal == 1
    }

    /// Set value of LockMotoMark
    #[inline(always)]
    pub fn set_lock_moto_mark(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[8..9].store_le(value);
        Ok(())
    }

    /// BrakeMark
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: "1=Brake"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn brake_mark(&self) -> bool {
        self.brake_mark_raw()
    }

    /// Get raw value of BrakeMark
    ///
    /// - Start bit: 9
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn brake_mark_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[9..10].load_le::<u8>();

        signal == 1
    }

    /// Set value of BrakeMark
    #[inline(always)]
    pub fn set_brake_mark(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[9..10].store_le(value);
        Ok(())
    }

    /// CruiseMark
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: "1=Cruise"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn cruise_mark(&self) -> bool {
        self.cruise_mark_raw()
    }

    /// Get raw value of CruiseMark
    ///
    /// - Start bit: 10
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn cruise_mark_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[10..11].load_le::<u8>();

        signal == 1
    }

    /// Set value of CruiseMark
    #[inline(always)]
    pub fn set_cruise_mark(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[10..11].store_le(value);
        Ok(())
    }

    /// SideBrakeMark
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: "1=Side brake"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn side_brake_mark(&self) -> bool {
        self.side_brake_mark_raw()
    }

    /// Get raw value of SideBrakeMark
    ///
    /// - Start bit: 11
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn side_brake_mark_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[11..12].load_le::<u8>();

        signal == 1
    }

    /// Set value of SideBrakeMark
    #[inline(always)]
    pub fn set_side_brake_mark(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[11..12].store_le(value);
        Ok(())
    }

    /// PRND
    ///
    /// - Min: 0
    /// - Max: 3
    /// - Unit: "00=P, 01=R, 10=N, 11=D"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn prnd(&self) -> u8 {
        self.prnd_raw()
    }

    /// Get raw value of PRND
    ///
    /// - Start bit: 12
    /// - Signal size: 2 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn prnd_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[12..14].load_le::<u8>();

        signal
    }

    /// Set value of PRND
    #[inline(always)]
    pub fn set_prnd(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 3_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270929954,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[12..14].store_le(value);
        Ok(())
    }

    /// Gears
    ///
    /// - Min: 1
    /// - Max: 4
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn gears(&self) -> f32 {
        self.gears_raw()
    }

    /// Get raw value of Gears
    ///
    /// - Start bit: 14
    /// - Signal size: 2 bits
    /// - Factor: 1
    /// - Offset: 1
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn gears_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Lsb0>()[14..16].load_le::<u8>();

        let factor = 1_f32;
        let offset = 1_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of Gears
    #[inline(always)]
    pub fn set_gears(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 1_f32 || 4_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270929954,
            });
        }
        let factor = 1_f32;
        let offset = 1_f32;
        let value = ((value - offset) / factor) as u8;

        self.raw.view_bits_mut::<Lsb0>()[14..16].store_le(value);
        Ok(())
    }

    /// RPM
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: "RPM"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn rpm(&self) -> u16 {
        self.rpm_raw()
    }

    /// Get raw value of RPM
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn rpm_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Lsb0>()[16..32].load_le::<u16>();

        signal
    }

    /// Set value of RPM
    #[inline(always)]
    pub fn set_rpm(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 0_u16 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270929954,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[16..32].store_le(value);
        Ok(())
    }

    /// BatteryVoltage
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: "V"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_voltage(&self) -> f32 {
        self.battery_voltage_raw()
    }

    /// Get raw value of BatteryVoltage
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Factor: 0.1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn battery_voltage_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Lsb0>()[32..48].load_le::<u16>();

        let signal = i16::from_ne_bytes(signal.to_ne_bytes());
        let factor = 0.1_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of BatteryVoltage
    #[inline(always)]
    pub fn set_battery_voltage(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270929954,
            });
        }
        let factor = 0.1_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as i16;

        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw.view_bits_mut::<Lsb0>()[32..48].store_le(value);
        Ok(())
    }

    /// BatteryCurrent
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: "A"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_current(&self) -> f32 {
        self.battery_current_raw()
    }

    /// Get raw value of BatteryCurrent
    ///
    /// - Start bit: 48
    /// - Signal size: 16 bits
    /// - Factor: 0.1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn battery_current_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Lsb0>()[48..64].load_le::<u16>();

        let signal = i16::from_ne_bytes(signal.to_ne_bytes());
        let factor = 0.1_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of BatteryCurrent
    #[inline(always)]
    pub fn set_battery_current(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270929954,
            });
        }
        let factor = 0.1_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as i16;

        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw.view_bits_mut::<Lsb0>()[48..64].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for CtrlDisp {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for CtrlDisp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("CtrlDisp")
                .field("moto_error", &self.moto_error())
                .field("hall_error", &self.hall_error())
                .field("throttle_error", &self.throttle_error())
                .field("controller_error", &self.controller_error())
                .field("brake_error", &self.brake_error())
                .field("lamehome", &self.lamehome())
                .field("lock_moto_mark", &self.lock_moto_mark())
                .field("brake_mark", &self.brake_mark())
                .field("cruise_mark", &self.cruise_mark())
                .field("side_brake_mark", &self.side_brake_mark())
                .field("prnd", &self.prnd())
                .field("gears", &self.gears())
                .field("rpm", &self.rpm())
                .field("battery_voltage", &self.battery_voltage())
                .field("battery_current", &self.battery_current())
                .finish()
        } else {
            f.debug_tuple("CtrlDisp").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for CtrlDisp {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let moto_error = u.int_in_range(0..=1)? == 1;
        let hall_error = u.int_in_range(0..=1)? == 1;
        let throttle_error = u.int_in_range(0..=1)? == 1;
        let controller_error = u.int_in_range(0..=1)? == 1;
        let brake_error = u.int_in_range(0..=1)? == 1;
        let lamehome = u.int_in_range(0..=1)? == 1;
        let lock_moto_mark = u.int_in_range(0..=1)? == 1;
        let brake_mark = u.int_in_range(0..=1)? == 1;
        let cruise_mark = u.int_in_range(0..=1)? == 1;
        let side_brake_mark = u.int_in_range(0..=1)? == 1;
        let prnd = u.int_in_range(0..=3)?;
        let gears = u.float_in_range(1_f32..=4_f32)?;
        let rpm = u.int_in_range(0..=0)?;
        let battery_voltage = u.float_in_range(0_f32..=0_f32)?;
        let battery_current = u.float_in_range(0_f32..=0_f32)?;
        CtrlDisp::new(
            moto_error,
            hall_error,
            throttle_error,
            controller_error,
            brake_error,
            lamehome,
            lock_moto_mark,
            brake_mark,
            cruise_mark,
            side_brake_mark,
            prnd,
            gears,
            rpm,
            battery_voltage,
            battery_current,
        )
        .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// CONTROLLER_STATUS
///
/// - ID: 270929955 (0x10261023)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct ControllerStatus {
    raw: [u8; 8],
}

impl ControllerStatus {
    pub const MESSAGE_ID: u32 = 270929955;

    pub const CONTROLLER_TEMPERATURE_MIN: u8 = 0_u8;
    pub const CONTROLLER_TEMPERATURE_MAX: u8 = 255_u8;
    pub const MOTOR_TEMPERATURE_MIN: u8 = 0_u8;
    pub const MOTOR_TEMPERATURE_MAX: u8 = 255_u8;
    pub const ANALOG_SWITCH_STATUS_MIN: u8 = 0_u8;
    pub const ANALOG_SWITCH_STATUS_MAX: u8 = 0_u8;
    pub const THROTTLE_SIGNAL_MIN: u8 = 0_u8;
    pub const THROTTLE_SIGNAL_MAX: u8 = 100_u8;

    /// Construct new CONTROLLER_STATUS from values
    pub fn new(
        controller_temperature: u8,
        motor_temperature: u8,
        analog_switch_status: u8,
        throttle_signal: u8,
        over_current: bool,
        over_voltage: bool,
        under_voltage: bool,
        controller_overtemp: bool,
        motor_overtemp: bool,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_controller_temperature(controller_temperature)?;
        res.set_motor_temperature(motor_temperature)?;
        res.set_analog_switch_status(analog_switch_status)?;
        res.set_throttle_signal(throttle_signal)?;
        res.set_over_current(over_current)?;
        res.set_over_voltage(over_voltage)?;
        res.set_under_voltage(under_voltage)?;
        res.set_controller_overtemp(controller_overtemp)?;
        res.set_motor_overtemp(motor_overtemp)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// ControllerTemperature
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: "C°"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn controller_temperature(&self) -> u8 {
        self.controller_temperature_raw()
    }

    /// Get raw value of ControllerTemperature
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn controller_temperature_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[0..8].load_le::<u8>();

        signal
    }

    /// Set value of ControllerTemperature
    #[inline(always)]
    pub fn set_controller_temperature(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 255_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270929955,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[0..8].store_le(value);
        Ok(())
    }

    /// MotorTemperature
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: "C°"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn motor_temperature(&self) -> u8 {
        self.motor_temperature_raw()
    }

    /// Get raw value of MotorTemperature
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn motor_temperature_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[8..16].load_le::<u8>();

        signal
    }

    /// Set value of MotorTemperature
    #[inline(always)]
    pub fn set_motor_temperature(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 255_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270929955,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[8..16].store_le(value);
        Ok(())
    }

    /// AnalogSwitchStatus
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn analog_switch_status(&self) -> u8 {
        self.analog_switch_status_raw()
    }

    /// Get raw value of AnalogSwitchStatus
    ///
    /// - Start bit: 16
    /// - Signal size: 3 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn analog_switch_status_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[16..19].load_le::<u8>();

        signal
    }

    /// Set value of AnalogSwitchStatus
    #[inline(always)]
    pub fn set_analog_switch_status(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270929955,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[16..19].store_le(value);
        Ok(())
    }

    /// ThrottleSignal
    ///
    /// - Min: 0
    /// - Max: 100
    /// - Unit: "%"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn throttle_signal(&self) -> u8 {
        self.throttle_signal_raw()
    }

    /// Get raw value of ThrottleSignal
    ///
    /// - Start bit: 32
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn throttle_signal_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[32..40].load_le::<u8>();

        signal
    }

    /// Set value of ThrottleSignal
    #[inline(always)]
    pub fn set_throttle_signal(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 100_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270929955,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[32..40].store_le(value);
        Ok(())
    }

    /// OverCurrent
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn over_current(&self) -> bool {
        self.over_current_raw()
    }

    /// Get raw value of OverCurrent
    ///
    /// - Start bit: 48
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn over_current_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[48..49].load_le::<u8>();

        signal == 1
    }

    /// Set value of OverCurrent
    #[inline(always)]
    pub fn set_over_current(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[48..49].store_le(value);
        Ok(())
    }

    /// OverVoltage
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn over_voltage(&self) -> bool {
        self.over_voltage_raw()
    }

    /// Get raw value of OverVoltage
    ///
    /// - Start bit: 49
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn over_voltage_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[49..50].load_le::<u8>();

        signal == 1
    }

    /// Set value of OverVoltage
    #[inline(always)]
    pub fn set_over_voltage(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[49..50].store_le(value);
        Ok(())
    }

    /// UnderVoltage
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn under_voltage(&self) -> bool {
        self.under_voltage_raw()
    }

    /// Get raw value of UnderVoltage
    ///
    /// - Start bit: 50
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn under_voltage_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[50..51].load_le::<u8>();

        signal == 1
    }

    /// Set value of UnderVoltage
    #[inline(always)]
    pub fn set_under_voltage(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[50..51].store_le(value);
        Ok(())
    }

    /// ControllerOvertemp
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn controller_overtemp(&self) -> bool {
        self.controller_overtemp_raw()
    }

    /// Get raw value of ControllerOvertemp
    ///
    /// - Start bit: 51
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn controller_overtemp_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[51..52].load_le::<u8>();

        signal == 1
    }

    /// Set value of ControllerOvertemp
    #[inline(always)]
    pub fn set_controller_overtemp(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[51..52].store_le(value);
        Ok(())
    }

    /// MotorOvertemp
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn motor_overtemp(&self) -> bool {
        self.motor_overtemp_raw()
    }

    /// Get raw value of MotorOvertemp
    ///
    /// - Start bit: 52
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn motor_overtemp_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[52..53].load_le::<u8>();

        signal == 1
    }

    /// Set value of MotorOvertemp
    #[inline(always)]
    pub fn set_motor_overtemp(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[52..53].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for ControllerStatus {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for ControllerStatus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("ControllerStatus")
                .field("controller_temperature", &self.controller_temperature())
                .field("motor_temperature", &self.motor_temperature())
                .field("analog_switch_status", &self.analog_switch_status())
                .field("throttle_signal", &self.throttle_signal())
                .field("over_current", &self.over_current())
                .field("over_voltage", &self.over_voltage())
                .field("under_voltage", &self.under_voltage())
                .field("controller_overtemp", &self.controller_overtemp())
                .field("motor_overtemp", &self.motor_overtemp())
                .finish()
        } else {
            f.debug_tuple("ControllerStatus").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for ControllerStatus {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let controller_temperature = u.int_in_range(0..=255)?;
        let motor_temperature = u.int_in_range(0..=255)?;
        let analog_switch_status = u.int_in_range(0..=0)?;
        let throttle_signal = u.int_in_range(0..=100)?;
        let over_current = u.int_in_range(0..=1)? == 1;
        let over_voltage = u.int_in_range(0..=1)? == 1;
        let under_voltage = u.int_in_range(0..=1)? == 1;
        let controller_overtemp = u.int_in_range(0..=1)? == 1;
        let motor_overtemp = u.int_in_range(0..=1)? == 1;
        ControllerStatus::new(
            controller_temperature,
            motor_temperature,
            analog_switch_status,
            throttle_signal,
            over_current,
            over_voltage,
            under_voltage,
            controller_overtemp,
            motor_overtemp,
        )
        .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// VECTOR__INDEPENDENT_SIG_MSG
///
/// - ID: 3221225472 (0xc0000000)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct VectorIndependentSigMsg {
    raw: [u8; 8],
}

impl VectorIndependentSigMsg {
    pub const MESSAGE_ID: u32 = 3221225472;

    pub const SP_PACK_VOLTAGE_1_MIN: u8 = 0_u8;
    pub const SP_PACK_VOLTAGE_1_MAX: u8 = 255_u8;
    pub const NEW_SIGNAL_0047_MIN: u8 = 0_u8;
    pub const NEW_SIGNAL_0047_MAX: u8 = 0_u8;
    pub const SP_BMS_SOC_MIN: u8 = 0_u8;
    pub const SP_BMS_SOC_MAX: u8 = 100_u8;
    pub const SP_BMS_TEMPERATURE_MIN: i8 = -128_i8;
    pub const SP_BMS_TEMPERATURE_MAX: i8 = 127_i8;
    pub const ERROR_CODE_MIN: u8 = 0_u8;
    pub const ERROR_CODE_MAX: u8 = 0_u8;

    /// Construct new VECTOR__INDEPENDENT_SIG_MSG from values
    pub fn new(
        sp_pack_voltage_1: u8,
        new_signal_0047: u8,
        sp_bms_soc: u8,
        sp_bms_temperature: i8,
        error_code: u8,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_sp_pack_voltage_1(sp_pack_voltage_1)?;
        res.set_new_signal_0047(new_signal_0047)?;
        res.set_sp_bms_soc(sp_bms_soc)?;
        res.set_sp_bms_temperature(sp_bms_temperature)?;
        res.set_error_code(error_code)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// SP_PACK_VOLTAGE_1
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: "V"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_pack_voltage_1(&self) -> u8 {
        self.sp_pack_voltage_1_raw()
    }

    /// Get raw value of SP_PACK_VOLTAGE_1
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_pack_voltage_1_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[8..16].load_le::<u8>();

        signal
    }

    /// Set value of SP_PACK_VOLTAGE_1
    #[inline(always)]
    pub fn set_sp_pack_voltage_1(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 255_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 3221225472,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[8..16].store_le(value);
        Ok(())
    }

    /// NewSignal_0047
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn new_signal_0047(&self) -> u8 {
        self.new_signal_0047_raw()
    }

    /// Get raw value of NewSignal_0047
    ///
    /// - Start bit: 48
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn new_signal_0047_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[48..56].load_le::<u8>();

        signal
    }

    /// Set value of NewSignal_0047
    #[inline(always)]
    pub fn set_new_signal_0047(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 3221225472,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[48..56].store_le(value);
        Ok(())
    }

    /// SP_BMS_SOC
    ///
    /// - Min: 0
    /// - Max: 100
    /// - Unit: "%"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_bms_soc(&self) -> u8 {
        self.sp_bms_soc_raw()
    }

    /// Get raw value of SP_BMS_SOC
    ///
    /// - Start bit: 32
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_bms_soc_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[32..40].load_le::<u8>();

        signal
    }

    /// Set value of SP_BMS_SOC
    #[inline(always)]
    pub fn set_sp_bms_soc(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 100_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 3221225472,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[32..40].store_le(value);
        Ok(())
    }

    /// SP_BMS_TEMPERATURE
    ///
    /// - Min: -128
    /// - Max: 127
    /// - Unit: "C"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_bms_temperature(&self) -> i8 {
        self.sp_bms_temperature_raw()
    }

    /// Get raw value of SP_BMS_TEMPERATURE
    ///
    /// - Start bit: 40
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn sp_bms_temperature_raw(&self) -> i8 {
        let signal = self.raw.view_bits::<Lsb0>()[40..48].load_le::<u8>();

        let signal = i8::from_ne_bytes(signal.to_ne_bytes());
        signal
    }

    /// Set value of SP_BMS_TEMPERATURE
    #[inline(always)]
    pub fn set_sp_bms_temperature(&mut self, value: i8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < -128_i8 || 127_i8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 3221225472,
            });
        }
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw.view_bits_mut::<Lsb0>()[40..48].store_le(value);
        Ok(())
    }

    /// ERROR_CODE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn error_code(&self) -> u8 {
        self.error_code_raw()
    }

    /// Get raw value of ERROR_CODE
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn error_code_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[0..8].load_le::<u8>();

        signal
    }

    /// Set value of ERROR_CODE
    #[inline(always)]
    pub fn set_error_code(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 3221225472,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[0..8].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for VectorIndependentSigMsg {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for VectorIndependentSigMsg {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("VectorIndependentSigMsg")
                .field("sp_pack_voltage_1", &self.sp_pack_voltage_1())
                .field("new_signal_0047", &self.new_signal_0047())
                .field("sp_bms_soc", &self.sp_bms_soc())
                .field("sp_bms_temperature", &self.sp_bms_temperature())
                .field("error_code", &self.error_code())
                .finish()
        } else {
            f.debug_tuple("VectorIndependentSigMsg")
                .field(&self.raw)
                .finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for VectorIndependentSigMsg {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let sp_pack_voltage_1 = u.int_in_range(0..=255)?;
        let new_signal_0047 = u.int_in_range(0..=0)?;
        let sp_bms_soc = u.int_in_range(0..=100)?;
        let sp_bms_temperature = u.int_in_range(-128..=127)?;
        let error_code = u.int_in_range(0..=0)?;
        VectorIndependentSigMsg::new(
            sp_pack_voltage_1,
            new_signal_0047,
            sp_bms_soc,
            sp_bms_temperature,
            error_code,
        )
        .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// QS_CONTROLLER_SCREEN
///
/// - ID: 270929954 (0x10261022)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct QsControllerScreen {
    raw: [u8; 8],
}

impl QsControllerScreen {
    pub const MESSAGE_ID: u32 = 270929954;

    pub const QS_DRIVE_MIN: u8 = 0_u8;
    pub const QS_DRIVE_MAX: u8 = 3_u8;
    pub const QS_GEAR_MIN: u8 = 0_u8;
    pub const QS_GEAR_MAX: u8 = 3_u8;
    pub const QS_RPM_MIN: u16 = 0_u16;
    pub const QS_RPM_MAX: u16 = 65535_u16;
    pub const QS_BATTERY_VOLTAGE_MIN: u16 = 0_u16;
    pub const QS_BATTERY_VOLTAGE_MAX: u16 = 65535_u16;
    pub const QS_BATTERY_CURRENT_MIN: u16 = 0_u16;
    pub const QS_BATTERY_CURRENT_MAX: u16 = 65535_u16;

    /// Construct new QS_CONTROLLER_SCREEN from values
    pub fn new(
        qs_motor_error: bool,
        qs_hall_error: bool,
        qs_throttle_error: bool,
        qs_controller_error: bool,
        qs_brake_error: bool,
        qs_limphome: bool,
        reserved_1: bool,
        reserved_2: bool,
        qs_lock_motor_mark: bool,
        qs_cruise_mark: bool,
        qs_side_brake_mark: bool,
        qs_drive: u8,
        qs_gear: u8,
        qs_brake_mark: bool,
        qs_rpm: u16,
        qs_battery_voltage: u16,
        qs_battery_current: u16,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_qs_motor_error(qs_motor_error)?;
        res.set_qs_hall_error(qs_hall_error)?;
        res.set_qs_throttle_error(qs_throttle_error)?;
        res.set_qs_controller_error(qs_controller_error)?;
        res.set_qs_brake_error(qs_brake_error)?;
        res.set_qs_limphome(qs_limphome)?;
        res.set_reserved_1(reserved_1)?;
        res.set_reserved_2(reserved_2)?;
        res.set_qs_lock_motor_mark(qs_lock_motor_mark)?;
        res.set_qs_cruise_mark(qs_cruise_mark)?;
        res.set_qs_side_brake_mark(qs_side_brake_mark)?;
        res.set_qs_drive(qs_drive)?;
        res.set_qs_gear(qs_gear)?;
        res.set_qs_brake_mark(qs_brake_mark)?;
        res.set_qs_rpm(qs_rpm)?;
        res.set_qs_battery_voltage(qs_battery_voltage)?;
        res.set_qs_battery_current(qs_battery_current)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// QS_MOTOR_ERROR
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn qs_motor_error(&self) -> bool {
        self.qs_motor_error_raw()
    }

    /// Get raw value of QS_MOTOR_ERROR
    ///
    /// - Start bit: 0
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn qs_motor_error_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[0..1].load_le::<u8>();

        signal == 1
    }

    /// Set value of QS_MOTOR_ERROR
    #[inline(always)]
    pub fn set_qs_motor_error(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[0..1].store_le(value);
        Ok(())
    }

    /// QS_HALL_ERROR
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn qs_hall_error(&self) -> bool {
        self.qs_hall_error_raw()
    }

    /// Get raw value of QS_HALL_ERROR
    ///
    /// - Start bit: 1
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn qs_hall_error_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[1..2].load_le::<u8>();

        signal == 1
    }

    /// Set value of QS_HALL_ERROR
    #[inline(always)]
    pub fn set_qs_hall_error(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[1..2].store_le(value);
        Ok(())
    }

    /// QS_THROTTLE_ERROR
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn qs_throttle_error(&self) -> bool {
        self.qs_throttle_error_raw()
    }

    /// Get raw value of QS_THROTTLE_ERROR
    ///
    /// - Start bit: 2
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn qs_throttle_error_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[2..3].load_le::<u8>();

        signal == 1
    }

    /// Set value of QS_THROTTLE_ERROR
    #[inline(always)]
    pub fn set_qs_throttle_error(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[2..3].store_le(value);
        Ok(())
    }

    /// QS_CONTROLLER_ERROR
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn qs_controller_error(&self) -> bool {
        self.qs_controller_error_raw()
    }

    /// Get raw value of QS_CONTROLLER_ERROR
    ///
    /// - Start bit: 3
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn qs_controller_error_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[3..4].load_le::<u8>();

        signal == 1
    }

    /// Set value of QS_CONTROLLER_ERROR
    #[inline(always)]
    pub fn set_qs_controller_error(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[3..4].store_le(value);
        Ok(())
    }

    /// QS_BRAKE_ERROR
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn qs_brake_error(&self) -> bool {
        self.qs_brake_error_raw()
    }

    /// Get raw value of QS_BRAKE_ERROR
    ///
    /// - Start bit: 4
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn qs_brake_error_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[4..5].load_le::<u8>();

        signal == 1
    }

    /// Set value of QS_BRAKE_ERROR
    #[inline(always)]
    pub fn set_qs_brake_error(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[4..5].store_le(value);
        Ok(())
    }

    /// QS_LIMPHOME
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn qs_limphome(&self) -> bool {
        self.qs_limphome_raw()
    }

    /// Get raw value of QS_LIMPHOME
    ///
    /// - Start bit: 5
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn qs_limphome_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[5..6].load_le::<u8>();

        signal == 1
    }

    /// Set value of QS_LIMPHOME
    #[inline(always)]
    pub fn set_qs_limphome(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[5..6].store_le(value);
        Ok(())
    }

    /// RESERVED_1
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn reserved_1(&self) -> bool {
        self.reserved_1_raw()
    }

    /// Get raw value of RESERVED_1
    ///
    /// - Start bit: 6
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn reserved_1_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[6..7].load_le::<u8>();

        signal == 1
    }

    /// Set value of RESERVED_1
    #[inline(always)]
    pub fn set_reserved_1(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[6..7].store_le(value);
        Ok(())
    }

    /// RESERVED_2
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn reserved_2(&self) -> bool {
        self.reserved_2_raw()
    }

    /// Get raw value of RESERVED_2
    ///
    /// - Start bit: 7
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn reserved_2_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[7..8].load_le::<u8>();

        signal == 1
    }

    /// Set value of RESERVED_2
    #[inline(always)]
    pub fn set_reserved_2(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[7..8].store_le(value);
        Ok(())
    }

    /// QS_LOCK_MOTOR_MARK
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn qs_lock_motor_mark(&self) -> bool {
        self.qs_lock_motor_mark_raw()
    }

    /// Get raw value of QS_LOCK_MOTOR_MARK
    ///
    /// - Start bit: 8
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn qs_lock_motor_mark_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[8..9].load_le::<u8>();

        signal == 1
    }

    /// Set value of QS_LOCK_MOTOR_MARK
    #[inline(always)]
    pub fn set_qs_lock_motor_mark(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[8..9].store_le(value);
        Ok(())
    }

    /// QS_CRUISE_MARK
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn qs_cruise_mark(&self) -> bool {
        self.qs_cruise_mark_raw()
    }

    /// Get raw value of QS_CRUISE_MARK
    ///
    /// - Start bit: 10
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn qs_cruise_mark_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[10..11].load_le::<u8>();

        signal == 1
    }

    /// Set value of QS_CRUISE_MARK
    #[inline(always)]
    pub fn set_qs_cruise_mark(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[10..11].store_le(value);
        Ok(())
    }

    /// QS_SIDE_BRAKE_MARK
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn qs_side_brake_mark(&self) -> bool {
        self.qs_side_brake_mark_raw()
    }

    /// Get raw value of QS_SIDE_BRAKE_MARK
    ///
    /// - Start bit: 11
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn qs_side_brake_mark_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[11..12].load_le::<u8>();

        signal == 1
    }

    /// Set value of QS_SIDE_BRAKE_MARK
    #[inline(always)]
    pub fn set_qs_side_brake_mark(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[11..12].store_le(value);
        Ok(())
    }

    /// QS_DRIVE
    ///
    /// - Min: 0
    /// - Max: 3
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn qs_drive(&self) -> u8 {
        self.qs_drive_raw()
    }

    /// Get raw value of QS_DRIVE
    ///
    /// - Start bit: 12
    /// - Signal size: 2 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn qs_drive_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[12..14].load_le::<u8>();

        signal
    }

    /// Set value of QS_DRIVE
    #[inline(always)]
    pub fn set_qs_drive(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 3_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270929954,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[12..14].store_le(value);
        Ok(())
    }

    /// QS_GEAR
    ///
    /// - Min: 0
    /// - Max: 3
    /// - Unit: "GEAR"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn qs_gear(&self) -> u8 {
        self.qs_gear_raw()
    }

    /// Get raw value of QS_GEAR
    ///
    /// - Start bit: 14
    /// - Signal size: 2 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn qs_gear_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[14..16].load_le::<u8>();

        signal
    }

    /// Set value of QS_GEAR
    #[inline(always)]
    pub fn set_qs_gear(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 3_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270929954,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[14..16].store_le(value);
        Ok(())
    }

    /// QS_BRAKE_MARK
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn qs_brake_mark(&self) -> bool {
        self.qs_brake_mark_raw()
    }

    /// Get raw value of QS_BRAKE_MARK
    ///
    /// - Start bit: 9
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn qs_brake_mark_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[9..10].load_le::<u8>();

        signal == 1
    }

    /// Set value of QS_BRAKE_MARK
    #[inline(always)]
    pub fn set_qs_brake_mark(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[9..10].store_le(value);
        Ok(())
    }

    /// QS_RPM
    ///
    /// - Min: 0
    /// - Max: 65535
    /// - Unit: "RPM"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn qs_rpm(&self) -> u16 {
        self.qs_rpm_raw()
    }

    /// Get raw value of QS_RPM
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn qs_rpm_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Lsb0>()[16..32].load_le::<u16>();

        signal
    }

    /// Set value of QS_RPM
    #[inline(always)]
    pub fn set_qs_rpm(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 65535_u16 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270929954,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[16..32].store_le(value);
        Ok(())
    }

    /// QS_BATTERY_VOLTAGE
    ///
    /// - Min: 0
    /// - Max: 65535
    /// - Unit: "VOLTS"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn qs_battery_voltage(&self) -> u16 {
        self.qs_battery_voltage_raw()
    }

    /// Get raw value of QS_BATTERY_VOLTAGE
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn qs_battery_voltage_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Lsb0>()[32..48].load_le::<u16>();

        signal
    }

    /// Set value of QS_BATTERY_VOLTAGE
    #[inline(always)]
    pub fn set_qs_battery_voltage(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 65535_u16 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270929954,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[32..48].store_le(value);
        Ok(())
    }

    /// QS_BATTERY_CURRENT
    ///
    /// - Min: 0
    /// - Max: 65535
    /// - Unit: "AMPS"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn qs_battery_current(&self) -> u16 {
        self.qs_battery_current_raw()
    }

    /// Get raw value of QS_BATTERY_CURRENT
    ///
    /// - Start bit: 48
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn qs_battery_current_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Lsb0>()[48..64].load_le::<u16>();

        signal
    }

    /// Set value of QS_BATTERY_CURRENT
    #[inline(always)]
    pub fn set_qs_battery_current(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 65535_u16 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270929954,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[48..64].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for QsControllerScreen {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for QsControllerScreen {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("QsControllerScreen")
                .field("qs_motor_error", &self.qs_motor_error())
                .field("qs_hall_error", &self.qs_hall_error())
                .field("qs_throttle_error", &self.qs_throttle_error())
                .field("qs_controller_error", &self.qs_controller_error())
                .field("qs_brake_error", &self.qs_brake_error())
                .field("qs_limphome", &self.qs_limphome())
                .field("reserved_1", &self.reserved_1())
                .field("reserved_2", &self.reserved_2())
                .field("qs_lock_motor_mark", &self.qs_lock_motor_mark())
                .field("qs_cruise_mark", &self.qs_cruise_mark())
                .field("qs_side_brake_mark", &self.qs_side_brake_mark())
                .field("qs_drive", &self.qs_drive())
                .field("qs_gear", &self.qs_gear())
                .field("qs_brake_mark", &self.qs_brake_mark())
                .field("qs_rpm", &self.qs_rpm())
                .field("qs_battery_voltage", &self.qs_battery_voltage())
                .field("qs_battery_current", &self.qs_battery_current())
                .finish()
        } else {
            f.debug_tuple("QsControllerScreen")
                .field(&self.raw)
                .finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for QsControllerScreen {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let qs_motor_error = u.int_in_range(0..=1)? == 1;
        let qs_hall_error = u.int_in_range(0..=1)? == 1;
        let qs_throttle_error = u.int_in_range(0..=1)? == 1;
        let qs_controller_error = u.int_in_range(0..=1)? == 1;
        let qs_brake_error = u.int_in_range(0..=1)? == 1;
        let qs_limphome = u.int_in_range(0..=1)? == 1;
        let reserved_1 = u.int_in_range(0..=1)? == 1;
        let reserved_2 = u.int_in_range(0..=1)? == 1;
        let qs_lock_motor_mark = u.int_in_range(0..=1)? == 1;
        let qs_cruise_mark = u.int_in_range(0..=1)? == 1;
        let qs_side_brake_mark = u.int_in_range(0..=1)? == 1;
        let qs_drive = u.int_in_range(0..=3)?;
        let qs_gear = u.int_in_range(0..=3)?;
        let qs_brake_mark = u.int_in_range(0..=1)? == 1;
        let qs_rpm = u.int_in_range(0..=65535)?;
        let qs_battery_voltage = u.int_in_range(0..=65535)?;
        let qs_battery_current = u.int_in_range(0..=65535)?;
        QsControllerScreen::new(
            qs_motor_error,
            qs_hall_error,
            qs_throttle_error,
            qs_controller_error,
            qs_brake_error,
            qs_limphome,
            reserved_1,
            reserved_2,
            qs_lock_motor_mark,
            qs_cruise_mark,
            qs_side_brake_mark,
            qs_drive,
            qs_gear,
            qs_brake_mark,
            qs_rpm,
            qs_battery_voltage,
            qs_battery_current,
        )
        .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_1
///
/// - ID: 256 (0x100)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery1 {
    raw: [u8; 8],
}

impl SpBattery1 {
    pub const MESSAGE_ID: u32 = 256;

    pub const SP_PACK_VOLTAGE_MIN: f32 = 0_f32;
    pub const SP_PACK_VOLTAGE_MAX: f32 = 65536_f32;
    pub const SP_PACK_CURRENT_MIN: f32 = -32000_f32;
    pub const SP_PACK_CURRENT_MAX: f32 = 32000_f32;
    pub const SP_REMAINING_CAPACITY_MIN: f32 = 0_f32;
    pub const SP_REMAINING_CAPACITY_MAX: f32 = 65536_f32;
    pub const SP_CRC_1_MIN: u16 = 0_u16;
    pub const SP_CRC_1_MAX: u16 = 65535_u16;

    /// Construct new SP_BATTERY_1 from values
    pub fn new(
        sp_pack_voltage: f32,
        sp_pack_current: f32,
        sp_remaining_capacity: f32,
        sp_crc_1: u16,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_sp_pack_voltage(sp_pack_voltage)?;
        res.set_sp_pack_current(sp_pack_current)?;
        res.set_sp_remaining_capacity(sp_remaining_capacity)?;
        res.set_sp_crc_1(sp_crc_1)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// SP_PACK_VOLTAGE
    ///
    /// - Min: 0
    /// - Max: 65536
    /// - Unit: "V"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_pack_voltage(&self) -> f32 {
        self.sp_pack_voltage_raw()
    }

    /// Get raw value of SP_PACK_VOLTAGE
    ///
    /// - Start bit: 7
    /// - Signal size: 16 bits
    /// - Factor: 0.01
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_pack_voltage_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[0..16].load_be::<u16>();

        let factor = 0.01_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_PACK_VOLTAGE
    #[inline(always)]
    pub fn set_sp_pack_voltage(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 65536_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 256 });
        }
        let factor = 0.01_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[0..16].store_be(value);
        Ok(())
    }

    /// SP_PACK_CURRENT
    ///
    /// - Min: -32000
    /// - Max: 32000
    /// - Unit: "A"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_pack_current(&self) -> f32 {
        self.sp_pack_current_raw()
    }

    /// Get raw value of SP_PACK_CURRENT
    ///
    /// - Start bit: 23
    /// - Signal size: 16 bits
    /// - Factor: 0.01
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn sp_pack_current_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[16..32].load_be::<u16>();

        let signal = i16::from_ne_bytes(signal.to_ne_bytes());
        let factor = 0.01_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_PACK_CURRENT
    #[inline(always)]
    pub fn set_sp_pack_current(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < -32000_f32 || 32000_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 256 });
        }
        let factor = 0.01_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as i16;

        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw.view_bits_mut::<Msb0>()[16..32].store_be(value);
        Ok(())
    }

    /// SP_REMAINING_CAPACITY
    ///
    /// - Min: 0
    /// - Max: 65536
    /// - Unit: "AH"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_remaining_capacity(&self) -> f32 {
        self.sp_remaining_capacity_raw()
    }

    /// Get raw value of SP_REMAINING_CAPACITY
    ///
    /// - Start bit: 39
    /// - Signal size: 16 bits
    /// - Factor: 0.01
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_remaining_capacity_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[32..48].load_be::<u16>();

        let factor = 0.01_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_REMAINING_CAPACITY
    #[inline(always)]
    pub fn set_sp_remaining_capacity(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 65536_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 256 });
        }
        let factor = 0.01_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[32..48].store_be(value);
        Ok(())
    }

    /// SP_CRC_1
    ///
    /// - Min: 0
    /// - Max: 65535
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_crc_1(&self) -> u16 {
        self.sp_crc_1_raw()
    }

    /// Get raw value of SP_CRC_1
    ///
    /// - Start bit: 48
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_crc_1_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Lsb0>()[48..64].load_le::<u16>();

        signal
    }

    /// Set value of SP_CRC_1
    #[inline(always)]
    pub fn set_sp_crc_1(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 65535_u16 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 256 });
        }
        self.raw.view_bits_mut::<Lsb0>()[48..64].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery1 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery1 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery1")
                .field("sp_pack_voltage", &self.sp_pack_voltage())
                .field("sp_pack_current", &self.sp_pack_current())
                .field("sp_remaining_capacity", &self.sp_remaining_capacity())
                .field("sp_crc_1", &self.sp_crc_1())
                .finish()
        } else {
            f.debug_tuple("SpBattery1").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery1 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let sp_pack_voltage = u.float_in_range(0_f32..=65536_f32)?;
        let sp_pack_current = u.float_in_range(-32000_f32..=32000_f32)?;
        let sp_remaining_capacity = u.float_in_range(0_f32..=65536_f32)?;
        let sp_crc_1 = u.int_in_range(0..=65535)?;
        SpBattery1::new(
            sp_pack_voltage,
            sp_pack_current,
            sp_remaining_capacity,
            sp_crc_1,
        )
        .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_2
///
/// - ID: 257 (0x101)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery2 {
    raw: [u8; 8],
}

impl SpBattery2 {
    pub const MESSAGE_ID: u32 = 257;

    pub const SP_FULL_CAPACITY_MIN: f32 = 0_f32;
    pub const SP_FULL_CAPACITY_MAX: f32 = 65536_f32;
    pub const SP_CYCLE_COUNT_MIN: u16 = 0_u16;
    pub const SP_CYCLE_COUNT_MAX: u16 = 65535_u16;
    pub const SP_RSOC_MIN: u8 = 0_u8;
    pub const SP_RSOC_MAX: u8 = 100_u8;
    pub const SP_CRC_2_MIN: u16 = 0_u16;
    pub const SP_CRC_2_MAX: u16 = 0_u16;

    /// Construct new SP_BATTERY_2 from values
    pub fn new(
        sp_full_capacity: f32,
        sp_cycle_count: u16,
        sp_rsoc: u8,
        sp_crc_2: u16,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_sp_full_capacity(sp_full_capacity)?;
        res.set_sp_cycle_count(sp_cycle_count)?;
        res.set_sp_rsoc(sp_rsoc)?;
        res.set_sp_crc_2(sp_crc_2)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// SP_FULL_CAPACITY
    ///
    /// - Min: 0
    /// - Max: 65536
    /// - Unit: "AH"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_full_capacity(&self) -> f32 {
        self.sp_full_capacity_raw()
    }

    /// Get raw value of SP_FULL_CAPACITY
    ///
    /// - Start bit: 7
    /// - Signal size: 16 bits
    /// - Factor: 0.01
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_full_capacity_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[0..16].load_be::<u16>();

        let factor = 0.01_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_FULL_CAPACITY
    #[inline(always)]
    pub fn set_sp_full_capacity(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 65536_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 257 });
        }
        let factor = 0.01_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[0..16].store_be(value);
        Ok(())
    }

    /// SP_CYCLE_COUNT
    ///
    /// - Min: 0
    /// - Max: 65535
    /// - Unit: "CYCLES"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cycle_count(&self) -> u16 {
        self.sp_cycle_count_raw()
    }

    /// Get raw value of SP_CYCLE_COUNT
    ///
    /// - Start bit: 23
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cycle_count_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Msb0>()[16..32].load_be::<u16>();

        signal
    }

    /// Set value of SP_CYCLE_COUNT
    #[inline(always)]
    pub fn set_sp_cycle_count(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 65535_u16 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 257 });
        }
        self.raw.view_bits_mut::<Msb0>()[16..32].store_be(value);
        Ok(())
    }

    /// SP_RSOC
    ///
    /// - Min: 0
    /// - Max: 100
    /// - Unit: "%"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_rsoc(&self) -> u8 {
        self.sp_rsoc_raw()
    }

    /// Get raw value of SP_RSOC
    ///
    /// - Start bit: 47
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_rsoc_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Msb0>()[40..48].load_be::<u8>();

        signal
    }

    /// Set value of SP_RSOC
    #[inline(always)]
    pub fn set_sp_rsoc(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 100_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 257 });
        }
        self.raw.view_bits_mut::<Msb0>()[40..48].store_be(value);
        Ok(())
    }

    /// SP_CRC_2
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_crc_2(&self) -> u16 {
        self.sp_crc_2_raw()
    }

    /// Get raw value of SP_CRC_2
    ///
    /// - Start bit: 55
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_crc_2_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Msb0>()[48..64].load_be::<u16>();

        signal
    }

    /// Set value of SP_CRC_2
    #[inline(always)]
    pub fn set_sp_crc_2(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 0_u16 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 257 });
        }
        self.raw.view_bits_mut::<Msb0>()[48..64].store_be(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery2 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery2 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery2")
                .field("sp_full_capacity", &self.sp_full_capacity())
                .field("sp_cycle_count", &self.sp_cycle_count())
                .field("sp_rsoc", &self.sp_rsoc())
                .field("sp_crc_2", &self.sp_crc_2())
                .finish()
        } else {
            f.debug_tuple("SpBattery2").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery2 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let sp_full_capacity = u.float_in_range(0_f32..=65536_f32)?;
        let sp_cycle_count = u.int_in_range(0..=65535)?;
        let sp_rsoc = u.int_in_range(0..=100)?;
        let sp_crc_2 = u.int_in_range(0..=0)?;
        SpBattery2::new(sp_full_capacity, sp_cycle_count, sp_rsoc, sp_crc_2)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_18
///
/// - ID: 270930001 (0x10261051)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery18 {
    raw: [u8; 8],
}

impl SpBattery18 {
    pub const MESSAGE_ID: u32 = 270930001;

    pub const SP_HIGH_CELL_VOLTAGE_MIN: u16 = 0_u16;
    pub const SP_HIGH_CELL_VOLTAGE_MAX: u16 = 65535_u16;
    pub const SP_LOW_CELL_VOLTAGE_MIN: u16 = 0_u16;
    pub const SP_LOW_CELL_VOLTAGE_MAX: u16 = 65535_u16;
    pub const SP_PACK_SOC_MIN: u8 = 0_u8;
    pub const SP_PACK_SOC_MAX: u8 = 255_u8;
    pub const SP_PACK_HIGH_TEMP_MIN: i8 = -128_i8;
    pub const SP_PACK_HIGH_TEMP_MAX: i8 = 127_i8;
    pub const SP_PACK_LOW_TEMP_MIN: i8 = -128_i8;
    pub const SP_PACK_LOW_TEMP_MAX: i8 = 127_i8;

    /// Construct new SP_BATTERY_18 from values
    pub fn new(
        sp_high_cell_voltage: u16,
        sp_low_cell_voltage: u16,
        sp_pack_soc: u8,
        sp_pack_high_temp: i8,
        sp_pack_low_temp: i8,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_sp_high_cell_voltage(sp_high_cell_voltage)?;
        res.set_sp_low_cell_voltage(sp_low_cell_voltage)?;
        res.set_sp_pack_soc(sp_pack_soc)?;
        res.set_sp_pack_high_temp(sp_pack_high_temp)?;
        res.set_sp_pack_low_temp(sp_pack_low_temp)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// SP_HIGH_CELL_VOLTAGE
    ///
    /// - Min: 0
    /// - Max: 65535
    /// - Unit: "v"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_high_cell_voltage(&self) -> u16 {
        self.sp_high_cell_voltage_raw()
    }

    /// Get raw value of SP_HIGH_CELL_VOLTAGE
    ///
    /// - Start bit: 0
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_high_cell_voltage_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Lsb0>()[0..16].load_le::<u16>();

        signal
    }

    /// Set value of SP_HIGH_CELL_VOLTAGE
    #[inline(always)]
    pub fn set_sp_high_cell_voltage(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 65535_u16 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270930001,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[0..16].store_le(value);
        Ok(())
    }

    /// SP_LOW_CELL_VOLTAGE
    ///
    /// - Min: 0
    /// - Max: 65535
    /// - Unit: "v"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_low_cell_voltage(&self) -> u16 {
        self.sp_low_cell_voltage_raw()
    }

    /// Get raw value of SP_LOW_CELL_VOLTAGE
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_low_cell_voltage_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Lsb0>()[16..32].load_le::<u16>();

        signal
    }

    /// Set value of SP_LOW_CELL_VOLTAGE
    #[inline(always)]
    pub fn set_sp_low_cell_voltage(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 65535_u16 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270930001,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[16..32].store_le(value);
        Ok(())
    }

    /// SP_PACK_SOC
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: "%"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_pack_soc(&self) -> u8 {
        self.sp_pack_soc_raw()
    }

    /// Get raw value of SP_PACK_SOC
    ///
    /// - Start bit: 32
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_pack_soc_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[32..40].load_le::<u8>();

        signal
    }

    /// Set value of SP_PACK_SOC
    #[inline(always)]
    pub fn set_sp_pack_soc(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 255_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270930001,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[32..40].store_le(value);
        Ok(())
    }

    /// SP_PACK_HIGH_TEMP
    ///
    /// - Min: -128
    /// - Max: 127
    /// - Unit: "C"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_pack_high_temp(&self) -> i8 {
        self.sp_pack_high_temp_raw()
    }

    /// Get raw value of SP_PACK_HIGH_TEMP
    ///
    /// - Start bit: 40
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn sp_pack_high_temp_raw(&self) -> i8 {
        let signal = self.raw.view_bits::<Lsb0>()[40..48].load_le::<u8>();

        let signal = i8::from_ne_bytes(signal.to_ne_bytes());
        signal
    }

    /// Set value of SP_PACK_HIGH_TEMP
    #[inline(always)]
    pub fn set_sp_pack_high_temp(&mut self, value: i8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < -128_i8 || 127_i8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270930001,
            });
        }
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw.view_bits_mut::<Lsb0>()[40..48].store_le(value);
        Ok(())
    }

    /// SP_PACK_LOW_TEMP
    ///
    /// - Min: -128
    /// - Max: 127
    /// - Unit: "C"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_pack_low_temp(&self) -> i8 {
        self.sp_pack_low_temp_raw()
    }

    /// Get raw value of SP_PACK_LOW_TEMP
    ///
    /// - Start bit: 48
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn sp_pack_low_temp_raw(&self) -> i8 {
        let signal = self.raw.view_bits::<Lsb0>()[48..56].load_le::<u8>();

        let signal = i8::from_ne_bytes(signal.to_ne_bytes());
        signal
    }

    /// Set value of SP_PACK_LOW_TEMP
    #[inline(always)]
    pub fn set_sp_pack_low_temp(&mut self, value: i8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < -128_i8 || 127_i8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: 270930001,
            });
        }
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw.view_bits_mut::<Lsb0>()[48..56].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery18 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery18 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery18")
                .field("sp_high_cell_voltage", &self.sp_high_cell_voltage())
                .field("sp_low_cell_voltage", &self.sp_low_cell_voltage())
                .field("sp_pack_soc", &self.sp_pack_soc())
                .field("sp_pack_high_temp", &self.sp_pack_high_temp())
                .field("sp_pack_low_temp", &self.sp_pack_low_temp())
                .finish()
        } else {
            f.debug_tuple("SpBattery18").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery18 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let sp_high_cell_voltage = u.int_in_range(0..=65535)?;
        let sp_low_cell_voltage = u.int_in_range(0..=65535)?;
        let sp_pack_soc = u.int_in_range(0..=255)?;
        let sp_pack_high_temp = u.int_in_range(-128..=127)?;
        let sp_pack_low_temp = u.int_in_range(-128..=127)?;
        SpBattery18::new(
            sp_high_cell_voltage,
            sp_low_cell_voltage,
            sp_pack_soc,
            sp_pack_high_temp,
            sp_pack_low_temp,
        )
        .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_19
///
/// - ID: 270930002 (0x10261052)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery19 {
    raw: [u8; 8],
}

impl SpBattery19 {
    pub const MESSAGE_ID: u32 = 270930002;

    /// Construct new SP_BATTERY_19 from values
    pub fn new() -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery19 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery19 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery19").finish()
        } else {
            f.debug_tuple("SpBattery19").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery19 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        SpBattery19::new().map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_3
///
/// - ID: 258 (0x102)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery3 {
    raw: [u8; 8],
}

impl SpBattery3 {
    pub const MESSAGE_ID: u32 = 258;

    pub const SP_RESERVED_MIN: u8 = 0_u8;
    pub const SP_RESERVED_MAX: u8 = 0_u8;
    pub const SP_CRC_3_MIN: u16 = 0_u16;
    pub const SP_CRC_3_MAX: u16 = 0_u16;

    /// Construct new SP_BATTERY_3 from values
    pub fn new(
        sp_cell1_balance: bool,
        sp_cell2_balance: bool,
        sp_cell3_balance: bool,
        sp_cell4_balance: bool,
        sp_cell5_balance: bool,
        sp_cell6_balance: bool,
        sp_cell7_balance: bool,
        sp_cell8_balance: bool,
        sp_cell9_balance: bool,
        sp_cell10_balance: bool,
        sp_cell11_balance: bool,
        sp_cell12_balance: bool,
        sp_cell13_balance: bool,
        sp_cell14_balance: bool,
        sp_cell15_balance: bool,
        sp_cell16_balance: bool,
        sp_cell17_balance: bool,
        sp_cell18_balance: bool,
        sp_cell19_balance: bool,
        sp_cell20_balance: bool,
        sp_cell21_balance: bool,
        sp_cell22_balance: bool,
        sp_cell23_balance: bool,
        sp_cell24_balance: bool,
        sp_cell25_balance: bool,
        sp_cell26_balance: bool,
        sp_cell27_balance: bool,
        sp_cell28_balance: bool,
        sp_cell29_balance: bool,
        sp_cell30_balance: bool,
        sp_cell31_balance: bool,
        sp_cell32_balance: bool,
        sp_single_ovp: bool,
        sp_single_uvp: bool,
        sp_group_ovp: bool,
        sp_group_uvp: bool,
        sp_charge_otp: bool,
        sp_charge_utp: bool,
        sp_discharge_otp: bool,
        sp_discharge_utp: bool,
        sp_charge_ocp: bool,
        sp_discharge_ocp: bool,
        sp_short_p: bool,
        sp_prot_ic_error: bool,
        sp_software_lock_mos: bool,
        sp_reserved: u8,
        sp_crc_3: u16,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_sp_cell1_balance(sp_cell1_balance)?;
        res.set_sp_cell2_balance(sp_cell2_balance)?;
        res.set_sp_cell3_balance(sp_cell3_balance)?;
        res.set_sp_cell4_balance(sp_cell4_balance)?;
        res.set_sp_cell5_balance(sp_cell5_balance)?;
        res.set_sp_cell6_balance(sp_cell6_balance)?;
        res.set_sp_cell7_balance(sp_cell7_balance)?;
        res.set_sp_cell8_balance(sp_cell8_balance)?;
        res.set_sp_cell9_balance(sp_cell9_balance)?;
        res.set_sp_cell10_balance(sp_cell10_balance)?;
        res.set_sp_cell11_balance(sp_cell11_balance)?;
        res.set_sp_cell12_balance(sp_cell12_balance)?;
        res.set_sp_cell13_balance(sp_cell13_balance)?;
        res.set_sp_cell14_balance(sp_cell14_balance)?;
        res.set_sp_cell15_balance(sp_cell15_balance)?;
        res.set_sp_cell16_balance(sp_cell16_balance)?;
        res.set_sp_cell17_balance(sp_cell17_balance)?;
        res.set_sp_cell18_balance(sp_cell18_balance)?;
        res.set_sp_cell19_balance(sp_cell19_balance)?;
        res.set_sp_cell20_balance(sp_cell20_balance)?;
        res.set_sp_cell21_balance(sp_cell21_balance)?;
        res.set_sp_cell22_balance(sp_cell22_balance)?;
        res.set_sp_cell23_balance(sp_cell23_balance)?;
        res.set_sp_cell24_balance(sp_cell24_balance)?;
        res.set_sp_cell25_balance(sp_cell25_balance)?;
        res.set_sp_cell26_balance(sp_cell26_balance)?;
        res.set_sp_cell27_balance(sp_cell27_balance)?;
        res.set_sp_cell28_balance(sp_cell28_balance)?;
        res.set_sp_cell29_balance(sp_cell29_balance)?;
        res.set_sp_cell30_balance(sp_cell30_balance)?;
        res.set_sp_cell31_balance(sp_cell31_balance)?;
        res.set_sp_cell32_balance(sp_cell32_balance)?;
        res.set_sp_single_ovp(sp_single_ovp)?;
        res.set_sp_single_uvp(sp_single_uvp)?;
        res.set_sp_group_ovp(sp_group_ovp)?;
        res.set_sp_group_uvp(sp_group_uvp)?;
        res.set_sp_charge_otp(sp_charge_otp)?;
        res.set_sp_charge_utp(sp_charge_utp)?;
        res.set_sp_discharge_otp(sp_discharge_otp)?;
        res.set_sp_discharge_utp(sp_discharge_utp)?;
        res.set_sp_charge_ocp(sp_charge_ocp)?;
        res.set_sp_discharge_ocp(sp_discharge_ocp)?;
        res.set_sp_short_p(sp_short_p)?;
        res.set_sp_prot_ic_error(sp_prot_ic_error)?;
        res.set_sp_software_lock_mos(sp_software_lock_mos)?;
        res.set_sp_reserved(sp_reserved)?;
        res.set_sp_crc_3(sp_crc_3)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// SP_CELL1_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell1_balance(&self) -> bool {
        self.sp_cell1_balance_raw()
    }

    /// Get raw value of SP_CELL1_BALANCE
    ///
    /// - Start bit: 0
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell1_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[0..1].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL1_BALANCE
    #[inline(always)]
    pub fn set_sp_cell1_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[0..1].store_le(value);
        Ok(())
    }

    /// SP_CELL2_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell2_balance(&self) -> bool {
        self.sp_cell2_balance_raw()
    }

    /// Get raw value of SP_CELL2_BALANCE
    ///
    /// - Start bit: 1
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell2_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[1..2].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL2_BALANCE
    #[inline(always)]
    pub fn set_sp_cell2_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[1..2].store_le(value);
        Ok(())
    }

    /// SP_CELL3_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell3_balance(&self) -> bool {
        self.sp_cell3_balance_raw()
    }

    /// Get raw value of SP_CELL3_BALANCE
    ///
    /// - Start bit: 2
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell3_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[2..3].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL3_BALANCE
    #[inline(always)]
    pub fn set_sp_cell3_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[2..3].store_le(value);
        Ok(())
    }

    /// SP_CELL4_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell4_balance(&self) -> bool {
        self.sp_cell4_balance_raw()
    }

    /// Get raw value of SP_CELL4_BALANCE
    ///
    /// - Start bit: 3
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell4_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[3..4].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL4_BALANCE
    #[inline(always)]
    pub fn set_sp_cell4_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[3..4].store_le(value);
        Ok(())
    }

    /// SP_CELL5_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell5_balance(&self) -> bool {
        self.sp_cell5_balance_raw()
    }

    /// Get raw value of SP_CELL5_BALANCE
    ///
    /// - Start bit: 4
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell5_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[4..5].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL5_BALANCE
    #[inline(always)]
    pub fn set_sp_cell5_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[4..5].store_le(value);
        Ok(())
    }

    /// SP_CELL6_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell6_balance(&self) -> bool {
        self.sp_cell6_balance_raw()
    }

    /// Get raw value of SP_CELL6_BALANCE
    ///
    /// - Start bit: 5
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell6_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[5..6].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL6_BALANCE
    #[inline(always)]
    pub fn set_sp_cell6_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[5..6].store_le(value);
        Ok(())
    }

    /// SP_CELL7_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell7_balance(&self) -> bool {
        self.sp_cell7_balance_raw()
    }

    /// Get raw value of SP_CELL7_BALANCE
    ///
    /// - Start bit: 6
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell7_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[6..7].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL7_BALANCE
    #[inline(always)]
    pub fn set_sp_cell7_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[6..7].store_le(value);
        Ok(())
    }

    /// SP_CELL8_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell8_balance(&self) -> bool {
        self.sp_cell8_balance_raw()
    }

    /// Get raw value of SP_CELL8_BALANCE
    ///
    /// - Start bit: 7
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell8_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[7..8].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL8_BALANCE
    #[inline(always)]
    pub fn set_sp_cell8_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[7..8].store_le(value);
        Ok(())
    }

    /// SP_CELL9_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell9_balance(&self) -> bool {
        self.sp_cell9_balance_raw()
    }

    /// Get raw value of SP_CELL9_BALANCE
    ///
    /// - Start bit: 8
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell9_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[8..9].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL9_BALANCE
    #[inline(always)]
    pub fn set_sp_cell9_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[8..9].store_le(value);
        Ok(())
    }

    /// SP_CELL10_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell10_balance(&self) -> bool {
        self.sp_cell10_balance_raw()
    }

    /// Get raw value of SP_CELL10_BALANCE
    ///
    /// - Start bit: 9
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell10_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[9..10].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL10_BALANCE
    #[inline(always)]
    pub fn set_sp_cell10_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[9..10].store_le(value);
        Ok(())
    }

    /// SP_CELL11_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell11_balance(&self) -> bool {
        self.sp_cell11_balance_raw()
    }

    /// Get raw value of SP_CELL11_BALANCE
    ///
    /// - Start bit: 10
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell11_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[10..11].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL11_BALANCE
    #[inline(always)]
    pub fn set_sp_cell11_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[10..11].store_le(value);
        Ok(())
    }

    /// SP_CELL12_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell12_balance(&self) -> bool {
        self.sp_cell12_balance_raw()
    }

    /// Get raw value of SP_CELL12_BALANCE
    ///
    /// - Start bit: 11
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell12_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[11..12].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL12_BALANCE
    #[inline(always)]
    pub fn set_sp_cell12_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[11..12].store_le(value);
        Ok(())
    }

    /// SP_CELL13_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell13_balance(&self) -> bool {
        self.sp_cell13_balance_raw()
    }

    /// Get raw value of SP_CELL13_BALANCE
    ///
    /// - Start bit: 12
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell13_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[12..13].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL13_BALANCE
    #[inline(always)]
    pub fn set_sp_cell13_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[12..13].store_le(value);
        Ok(())
    }

    /// SP_CELL14_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell14_balance(&self) -> bool {
        self.sp_cell14_balance_raw()
    }

    /// Get raw value of SP_CELL14_BALANCE
    ///
    /// - Start bit: 13
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell14_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[13..14].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL14_BALANCE
    #[inline(always)]
    pub fn set_sp_cell14_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[13..14].store_le(value);
        Ok(())
    }

    /// SP_CELL15_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell15_balance(&self) -> bool {
        self.sp_cell15_balance_raw()
    }

    /// Get raw value of SP_CELL15_BALANCE
    ///
    /// - Start bit: 14
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell15_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[14..15].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL15_BALANCE
    #[inline(always)]
    pub fn set_sp_cell15_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[14..15].store_le(value);
        Ok(())
    }

    /// SP_CELL16_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell16_balance(&self) -> bool {
        self.sp_cell16_balance_raw()
    }

    /// Get raw value of SP_CELL16_BALANCE
    ///
    /// - Start bit: 15
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell16_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[15..16].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL16_BALANCE
    #[inline(always)]
    pub fn set_sp_cell16_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[15..16].store_le(value);
        Ok(())
    }

    /// SP_CELL17_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell17_balance(&self) -> bool {
        self.sp_cell17_balance_raw()
    }

    /// Get raw value of SP_CELL17_BALANCE
    ///
    /// - Start bit: 16
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell17_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[16..17].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL17_BALANCE
    #[inline(always)]
    pub fn set_sp_cell17_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[16..17].store_le(value);
        Ok(())
    }

    /// SP_CELL18_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell18_balance(&self) -> bool {
        self.sp_cell18_balance_raw()
    }

    /// Get raw value of SP_CELL18_BALANCE
    ///
    /// - Start bit: 17
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell18_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[17..18].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL18_BALANCE
    #[inline(always)]
    pub fn set_sp_cell18_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[17..18].store_le(value);
        Ok(())
    }

    /// SP_CELL19_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell19_balance(&self) -> bool {
        self.sp_cell19_balance_raw()
    }

    /// Get raw value of SP_CELL19_BALANCE
    ///
    /// - Start bit: 18
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell19_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[18..19].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL19_BALANCE
    #[inline(always)]
    pub fn set_sp_cell19_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[18..19].store_le(value);
        Ok(())
    }

    /// SP_CELL20_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell20_balance(&self) -> bool {
        self.sp_cell20_balance_raw()
    }

    /// Get raw value of SP_CELL20_BALANCE
    ///
    /// - Start bit: 19
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell20_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[19..20].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL20_BALANCE
    #[inline(always)]
    pub fn set_sp_cell20_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[19..20].store_le(value);
        Ok(())
    }

    /// SP_CELL21_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell21_balance(&self) -> bool {
        self.sp_cell21_balance_raw()
    }

    /// Get raw value of SP_CELL21_BALANCE
    ///
    /// - Start bit: 20
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell21_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[20..21].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL21_BALANCE
    #[inline(always)]
    pub fn set_sp_cell21_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[20..21].store_le(value);
        Ok(())
    }

    /// SP_CELL22_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell22_balance(&self) -> bool {
        self.sp_cell22_balance_raw()
    }

    /// Get raw value of SP_CELL22_BALANCE
    ///
    /// - Start bit: 21
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell22_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[21..22].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL22_BALANCE
    #[inline(always)]
    pub fn set_sp_cell22_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[21..22].store_le(value);
        Ok(())
    }

    /// SP_CELL23_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell23_balance(&self) -> bool {
        self.sp_cell23_balance_raw()
    }

    /// Get raw value of SP_CELL23_BALANCE
    ///
    /// - Start bit: 22
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell23_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[22..23].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL23_BALANCE
    #[inline(always)]
    pub fn set_sp_cell23_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[22..23].store_le(value);
        Ok(())
    }

    /// SP_CELL24_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell24_balance(&self) -> bool {
        self.sp_cell24_balance_raw()
    }

    /// Get raw value of SP_CELL24_BALANCE
    ///
    /// - Start bit: 23
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell24_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[23..24].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL24_BALANCE
    #[inline(always)]
    pub fn set_sp_cell24_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[23..24].store_le(value);
        Ok(())
    }

    /// SP_CELL25_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell25_balance(&self) -> bool {
        self.sp_cell25_balance_raw()
    }

    /// Get raw value of SP_CELL25_BALANCE
    ///
    /// - Start bit: 24
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell25_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[24..25].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL25_BALANCE
    #[inline(always)]
    pub fn set_sp_cell25_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[24..25].store_le(value);
        Ok(())
    }

    /// SP_CELL26_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell26_balance(&self) -> bool {
        self.sp_cell26_balance_raw()
    }

    /// Get raw value of SP_CELL26_BALANCE
    ///
    /// - Start bit: 25
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell26_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[25..26].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL26_BALANCE
    #[inline(always)]
    pub fn set_sp_cell26_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[25..26].store_le(value);
        Ok(())
    }

    /// SP_CELL27_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell27_balance(&self) -> bool {
        self.sp_cell27_balance_raw()
    }

    /// Get raw value of SP_CELL27_BALANCE
    ///
    /// - Start bit: 26
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell27_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[26..27].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL27_BALANCE
    #[inline(always)]
    pub fn set_sp_cell27_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[26..27].store_le(value);
        Ok(())
    }

    /// SP_CELL28_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell28_balance(&self) -> bool {
        self.sp_cell28_balance_raw()
    }

    /// Get raw value of SP_CELL28_BALANCE
    ///
    /// - Start bit: 27
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell28_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[27..28].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL28_BALANCE
    #[inline(always)]
    pub fn set_sp_cell28_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[27..28].store_le(value);
        Ok(())
    }

    /// SP_CELL29_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell29_balance(&self) -> bool {
        self.sp_cell29_balance_raw()
    }

    /// Get raw value of SP_CELL29_BALANCE
    ///
    /// - Start bit: 28
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell29_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[28..29].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL29_BALANCE
    #[inline(always)]
    pub fn set_sp_cell29_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[28..29].store_le(value);
        Ok(())
    }

    /// SP_CELL30_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell30_balance(&self) -> bool {
        self.sp_cell30_balance_raw()
    }

    /// Get raw value of SP_CELL30_BALANCE
    ///
    /// - Start bit: 29
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell30_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[29..30].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL30_BALANCE
    #[inline(always)]
    pub fn set_sp_cell30_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[29..30].store_le(value);
        Ok(())
    }

    /// SP_CELL31_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell31_balance(&self) -> bool {
        self.sp_cell31_balance_raw()
    }

    /// Get raw value of SP_CELL31_BALANCE
    ///
    /// - Start bit: 30
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell31_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[30..31].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL31_BALANCE
    #[inline(always)]
    pub fn set_sp_cell31_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[30..31].store_le(value);
        Ok(())
    }

    /// SP_CELL32_BALANCE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell32_balance(&self) -> bool {
        self.sp_cell32_balance_raw()
    }

    /// Get raw value of SP_CELL32_BALANCE
    ///
    /// - Start bit: 31
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell32_balance_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[31..32].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CELL32_BALANCE
    #[inline(always)]
    pub fn set_sp_cell32_balance(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[31..32].store_le(value);
        Ok(())
    }

    /// SP_SINGLE_OVP
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_single_ovp(&self) -> bool {
        self.sp_single_ovp_raw()
    }

    /// Get raw value of SP_SINGLE_OVP
    ///
    /// - Start bit: 32
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_single_ovp_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[32..33].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_SINGLE_OVP
    #[inline(always)]
    pub fn set_sp_single_ovp(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[32..33].store_le(value);
        Ok(())
    }

    /// SP_SINGLE_UVP
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_single_uvp(&self) -> bool {
        self.sp_single_uvp_raw()
    }

    /// Get raw value of SP_SINGLE_UVP
    ///
    /// - Start bit: 33
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_single_uvp_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[33..34].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_SINGLE_UVP
    #[inline(always)]
    pub fn set_sp_single_uvp(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[33..34].store_le(value);
        Ok(())
    }

    /// SP_GROUP_OVP
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_group_ovp(&self) -> bool {
        self.sp_group_ovp_raw()
    }

    /// Get raw value of SP_GROUP_OVP
    ///
    /// - Start bit: 34
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_group_ovp_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[34..35].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_GROUP_OVP
    #[inline(always)]
    pub fn set_sp_group_ovp(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[34..35].store_le(value);
        Ok(())
    }

    /// SP_GROUP_UVP
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_group_uvp(&self) -> bool {
        self.sp_group_uvp_raw()
    }

    /// Get raw value of SP_GROUP_UVP
    ///
    /// - Start bit: 35
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_group_uvp_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[35..36].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_GROUP_UVP
    #[inline(always)]
    pub fn set_sp_group_uvp(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[35..36].store_le(value);
        Ok(())
    }

    /// SP_CHARGE_OTP
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_charge_otp(&self) -> bool {
        self.sp_charge_otp_raw()
    }

    /// Get raw value of SP_CHARGE_OTP
    ///
    /// - Start bit: 36
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_charge_otp_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[36..37].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CHARGE_OTP
    #[inline(always)]
    pub fn set_sp_charge_otp(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[36..37].store_le(value);
        Ok(())
    }

    /// SP_CHARGE_UTP
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_charge_utp(&self) -> bool {
        self.sp_charge_utp_raw()
    }

    /// Get raw value of SP_CHARGE_UTP
    ///
    /// - Start bit: 37
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_charge_utp_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[37..38].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CHARGE_UTP
    #[inline(always)]
    pub fn set_sp_charge_utp(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[37..38].store_le(value);
        Ok(())
    }

    /// SP_DISCHARGE_OTP
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_discharge_otp(&self) -> bool {
        self.sp_discharge_otp_raw()
    }

    /// Get raw value of SP_DISCHARGE_OTP
    ///
    /// - Start bit: 38
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_discharge_otp_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[38..39].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_DISCHARGE_OTP
    #[inline(always)]
    pub fn set_sp_discharge_otp(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[38..39].store_le(value);
        Ok(())
    }

    /// SP_DISCHARGE_UTP
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_discharge_utp(&self) -> bool {
        self.sp_discharge_utp_raw()
    }

    /// Get raw value of SP_DISCHARGE_UTP
    ///
    /// - Start bit: 39
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_discharge_utp_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[39..40].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_DISCHARGE_UTP
    #[inline(always)]
    pub fn set_sp_discharge_utp(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[39..40].store_le(value);
        Ok(())
    }

    /// SP_CHARGE_OCP
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_charge_ocp(&self) -> bool {
        self.sp_charge_ocp_raw()
    }

    /// Get raw value of SP_CHARGE_OCP
    ///
    /// - Start bit: 40
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_charge_ocp_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[40..41].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_CHARGE_OCP
    #[inline(always)]
    pub fn set_sp_charge_ocp(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[40..41].store_le(value);
        Ok(())
    }

    /// SP_DISCHARGE_OCP
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_discharge_ocp(&self) -> bool {
        self.sp_discharge_ocp_raw()
    }

    /// Get raw value of SP_DISCHARGE_OCP
    ///
    /// - Start bit: 41
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_discharge_ocp_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[41..42].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_DISCHARGE_OCP
    #[inline(always)]
    pub fn set_sp_discharge_ocp(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[41..42].store_le(value);
        Ok(())
    }

    /// SP_SHORT_P
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_short_p(&self) -> bool {
        self.sp_short_p_raw()
    }

    /// Get raw value of SP_SHORT_P
    ///
    /// - Start bit: 42
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_short_p_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[42..43].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_SHORT_P
    #[inline(always)]
    pub fn set_sp_short_p(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[42..43].store_le(value);
        Ok(())
    }

    /// SP_PROT_IC_ERROR
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_prot_ic_error(&self) -> bool {
        self.sp_prot_ic_error_raw()
    }

    /// Get raw value of SP_PROT_IC_ERROR
    ///
    /// - Start bit: 43
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_prot_ic_error_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[43..44].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_PROT_IC_ERROR
    #[inline(always)]
    pub fn set_sp_prot_ic_error(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[43..44].store_le(value);
        Ok(())
    }

    /// SP_SOFTWARE_LOCK_MOS
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_software_lock_mos(&self) -> bool {
        self.sp_software_lock_mos_raw()
    }

    /// Get raw value of SP_SOFTWARE_LOCK_MOS
    ///
    /// - Start bit: 44
    /// - Signal size: 1 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_software_lock_mos_raw(&self) -> bool {
        let signal = self.raw.view_bits::<Lsb0>()[44..45].load_le::<u8>();

        signal == 1
    }

    /// Set value of SP_SOFTWARE_LOCK_MOS
    #[inline(always)]
    pub fn set_sp_software_lock_mos(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[44..45].store_le(value);
        Ok(())
    }

    /// SP_RESERVED
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_reserved(&self) -> u8 {
        self.sp_reserved_raw()
    }

    /// Get raw value of SP_RESERVED
    ///
    /// - Start bit: 45
    /// - Signal size: 3 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_reserved_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[45..48].load_le::<u8>();

        signal
    }

    /// Set value of SP_RESERVED
    #[inline(always)]
    pub fn set_sp_reserved(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 258 });
        }
        self.raw.view_bits_mut::<Lsb0>()[45..48].store_le(value);
        Ok(())
    }

    /// SP_CRC_3
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_crc_3(&self) -> u16 {
        self.sp_crc_3_raw()
    }

    /// Get raw value of SP_CRC_3
    ///
    /// - Start bit: 48
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_crc_3_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Lsb0>()[48..64].load_le::<u16>();

        signal
    }

    /// Set value of SP_CRC_3
    #[inline(always)]
    pub fn set_sp_crc_3(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 0_u16 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 258 });
        }
        self.raw.view_bits_mut::<Lsb0>()[48..64].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery3 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery3 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery3")
                .field("sp_cell1_balance", &self.sp_cell1_balance())
                .field("sp_cell2_balance", &self.sp_cell2_balance())
                .field("sp_cell3_balance", &self.sp_cell3_balance())
                .field("sp_cell4_balance", &self.sp_cell4_balance())
                .field("sp_cell5_balance", &self.sp_cell5_balance())
                .field("sp_cell6_balance", &self.sp_cell6_balance())
                .field("sp_cell7_balance", &self.sp_cell7_balance())
                .field("sp_cell8_balance", &self.sp_cell8_balance())
                .field("sp_cell9_balance", &self.sp_cell9_balance())
                .field("sp_cell10_balance", &self.sp_cell10_balance())
                .field("sp_cell11_balance", &self.sp_cell11_balance())
                .field("sp_cell12_balance", &self.sp_cell12_balance())
                .field("sp_cell13_balance", &self.sp_cell13_balance())
                .field("sp_cell14_balance", &self.sp_cell14_balance())
                .field("sp_cell15_balance", &self.sp_cell15_balance())
                .field("sp_cell16_balance", &self.sp_cell16_balance())
                .field("sp_cell17_balance", &self.sp_cell17_balance())
                .field("sp_cell18_balance", &self.sp_cell18_balance())
                .field("sp_cell19_balance", &self.sp_cell19_balance())
                .field("sp_cell20_balance", &self.sp_cell20_balance())
                .field("sp_cell21_balance", &self.sp_cell21_balance())
                .field("sp_cell22_balance", &self.sp_cell22_balance())
                .field("sp_cell23_balance", &self.sp_cell23_balance())
                .field("sp_cell24_balance", &self.sp_cell24_balance())
                .field("sp_cell25_balance", &self.sp_cell25_balance())
                .field("sp_cell26_balance", &self.sp_cell26_balance())
                .field("sp_cell27_balance", &self.sp_cell27_balance())
                .field("sp_cell28_balance", &self.sp_cell28_balance())
                .field("sp_cell29_balance", &self.sp_cell29_balance())
                .field("sp_cell30_balance", &self.sp_cell30_balance())
                .field("sp_cell31_balance", &self.sp_cell31_balance())
                .field("sp_cell32_balance", &self.sp_cell32_balance())
                .field("sp_single_ovp", &self.sp_single_ovp())
                .field("sp_single_uvp", &self.sp_single_uvp())
                .field("sp_group_ovp", &self.sp_group_ovp())
                .field("sp_group_uvp", &self.sp_group_uvp())
                .field("sp_charge_otp", &self.sp_charge_otp())
                .field("sp_charge_utp", &self.sp_charge_utp())
                .field("sp_discharge_otp", &self.sp_discharge_otp())
                .field("sp_discharge_utp", &self.sp_discharge_utp())
                .field("sp_charge_ocp", &self.sp_charge_ocp())
                .field("sp_discharge_ocp", &self.sp_discharge_ocp())
                .field("sp_short_p", &self.sp_short_p())
                .field("sp_prot_ic_error", &self.sp_prot_ic_error())
                .field("sp_software_lock_mos", &self.sp_software_lock_mos())
                .field("sp_reserved", &self.sp_reserved())
                .field("sp_crc_3", &self.sp_crc_3())
                .finish()
        } else {
            f.debug_tuple("SpBattery3").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery3 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let sp_cell1_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell2_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell3_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell4_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell5_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell6_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell7_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell8_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell9_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell10_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell11_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell12_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell13_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell14_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell15_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell16_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell17_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell18_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell19_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell20_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell21_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell22_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell23_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell24_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell25_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell26_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell27_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell28_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell29_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell30_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell31_balance = u.int_in_range(0..=1)? == 1;
        let sp_cell32_balance = u.int_in_range(0..=1)? == 1;
        let sp_single_ovp = u.int_in_range(0..=1)? == 1;
        let sp_single_uvp = u.int_in_range(0..=1)? == 1;
        let sp_group_ovp = u.int_in_range(0..=1)? == 1;
        let sp_group_uvp = u.int_in_range(0..=1)? == 1;
        let sp_charge_otp = u.int_in_range(0..=1)? == 1;
        let sp_charge_utp = u.int_in_range(0..=1)? == 1;
        let sp_discharge_otp = u.int_in_range(0..=1)? == 1;
        let sp_discharge_utp = u.int_in_range(0..=1)? == 1;
        let sp_charge_ocp = u.int_in_range(0..=1)? == 1;
        let sp_discharge_ocp = u.int_in_range(0..=1)? == 1;
        let sp_short_p = u.int_in_range(0..=1)? == 1;
        let sp_prot_ic_error = u.int_in_range(0..=1)? == 1;
        let sp_software_lock_mos = u.int_in_range(0..=1)? == 1;
        let sp_reserved = u.int_in_range(0..=0)?;
        let sp_crc_3 = u.int_in_range(0..=0)?;
        SpBattery3::new(
            sp_cell1_balance,
            sp_cell2_balance,
            sp_cell3_balance,
            sp_cell4_balance,
            sp_cell5_balance,
            sp_cell6_balance,
            sp_cell7_balance,
            sp_cell8_balance,
            sp_cell9_balance,
            sp_cell10_balance,
            sp_cell11_balance,
            sp_cell12_balance,
            sp_cell13_balance,
            sp_cell14_balance,
            sp_cell15_balance,
            sp_cell16_balance,
            sp_cell17_balance,
            sp_cell18_balance,
            sp_cell19_balance,
            sp_cell20_balance,
            sp_cell21_balance,
            sp_cell22_balance,
            sp_cell23_balance,
            sp_cell24_balance,
            sp_cell25_balance,
            sp_cell26_balance,
            sp_cell27_balance,
            sp_cell28_balance,
            sp_cell29_balance,
            sp_cell30_balance,
            sp_cell31_balance,
            sp_cell32_balance,
            sp_single_ovp,
            sp_single_uvp,
            sp_group_ovp,
            sp_group_uvp,
            sp_charge_otp,
            sp_charge_utp,
            sp_discharge_otp,
            sp_discharge_utp,
            sp_charge_ocp,
            sp_discharge_ocp,
            sp_short_p,
            sp_prot_ic_error,
            sp_software_lock_mos,
            sp_reserved,
            sp_crc_3,
        )
        .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_6
///
/// - ID: 261 (0x105)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery6 {
    raw: [u8; 8],
}

impl SpBattery6 {
    pub const MESSAGE_ID: u32 = 261;

    pub const SP_NTC_1_MIN: f32 = -32000_f32;
    pub const SP_NTC_1_MAX: f32 = 32000_f32;
    pub const SP_NTC_2_MIN: f32 = -32000_f32;
    pub const SP_NTC_2_MAX: f32 = 32000_f32;
    pub const SP_NTC_3_MIN: f32 = -32000_f32;
    pub const SP_NTC_3_MAX: f32 = 32000_f32;
    pub const SP_CRC_6_MIN: u16 = 0_u16;
    pub const SP_CRC_6_MAX: u16 = 0_u16;

    /// Construct new SP_BATTERY_6 from values
    pub fn new(
        sp_ntc_1: f32,
        sp_ntc_2: f32,
        sp_ntc_3: f32,
        sp_crc_6: u16,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_sp_ntc_1(sp_ntc_1)?;
        res.set_sp_ntc_2(sp_ntc_2)?;
        res.set_sp_ntc_3(sp_ntc_3)?;
        res.set_sp_crc_6(sp_crc_6)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// SP_NTC_1
    ///
    /// - Min: -32000
    /// - Max: 32000
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_ntc_1(&self) -> f32 {
        self.sp_ntc_1_raw()
    }

    /// Get raw value of SP_NTC_1
    ///
    /// - Start bit: 7
    /// - Signal size: 16 bits
    /// - Factor: 0.1
    /// - Offset: -273.1
    /// - Byte order: BigEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn sp_ntc_1_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[0..16].load_be::<u16>();

        let signal = i16::from_ne_bytes(signal.to_ne_bytes());
        let factor = 0.1_f32;
        let offset = -273.1_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_NTC_1
    #[inline(always)]
    pub fn set_sp_ntc_1(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < -32000_f32 || 32000_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 261 });
        }
        let factor = 0.1_f32;
        let offset = -273.1_f32;
        let value = ((value - offset) / factor) as i16;

        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw.view_bits_mut::<Msb0>()[0..16].store_be(value);
        Ok(())
    }

    /// SP_NTC_2
    ///
    /// - Min: -32000
    /// - Max: 32000
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_ntc_2(&self) -> f32 {
        self.sp_ntc_2_raw()
    }

    /// Get raw value of SP_NTC_2
    ///
    /// - Start bit: 23
    /// - Signal size: 16 bits
    /// - Factor: 0.1
    /// - Offset: -273.1
    /// - Byte order: BigEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn sp_ntc_2_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[16..32].load_be::<u16>();

        let signal = i16::from_ne_bytes(signal.to_ne_bytes());
        let factor = 0.1_f32;
        let offset = -273.1_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_NTC_2
    #[inline(always)]
    pub fn set_sp_ntc_2(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < -32000_f32 || 32000_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 261 });
        }
        let factor = 0.1_f32;
        let offset = -273.1_f32;
        let value = ((value - offset) / factor) as i16;

        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw.view_bits_mut::<Msb0>()[16..32].store_be(value);
        Ok(())
    }

    /// SP_NTC_3
    ///
    /// - Min: -32000
    /// - Max: 32000
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_ntc_3(&self) -> f32 {
        self.sp_ntc_3_raw()
    }

    /// Get raw value of SP_NTC_3
    ///
    /// - Start bit: 39
    /// - Signal size: 16 bits
    /// - Factor: 0.1
    /// - Offset: -273.1
    /// - Byte order: BigEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn sp_ntc_3_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[32..48].load_be::<u16>();

        let signal = i16::from_ne_bytes(signal.to_ne_bytes());
        let factor = 0.1_f32;
        let offset = -273.1_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_NTC_3
    #[inline(always)]
    pub fn set_sp_ntc_3(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < -32000_f32 || 32000_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 261 });
        }
        let factor = 0.1_f32;
        let offset = -273.1_f32;
        let value = ((value - offset) / factor) as i16;

        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw.view_bits_mut::<Msb0>()[32..48].store_be(value);
        Ok(())
    }

    /// SP_CRC_6
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_crc_6(&self) -> u16 {
        self.sp_crc_6_raw()
    }

    /// Get raw value of SP_CRC_6
    ///
    /// - Start bit: 48
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_crc_6_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Lsb0>()[48..64].load_le::<u16>();

        signal
    }

    /// Set value of SP_CRC_6
    #[inline(always)]
    pub fn set_sp_crc_6(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 0_u16 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 261 });
        }
        self.raw.view_bits_mut::<Lsb0>()[48..64].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery6 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery6 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery6")
                .field("sp_ntc_1", &self.sp_ntc_1())
                .field("sp_ntc_2", &self.sp_ntc_2())
                .field("sp_ntc_3", &self.sp_ntc_3())
                .field("sp_crc_6", &self.sp_crc_6())
                .finish()
        } else {
            f.debug_tuple("SpBattery6").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery6 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let sp_ntc_1 = u.float_in_range(-32000_f32..=32000_f32)?;
        let sp_ntc_2 = u.float_in_range(-32000_f32..=32000_f32)?;
        let sp_ntc_3 = u.float_in_range(-32000_f32..=32000_f32)?;
        let sp_crc_6 = u.int_in_range(0..=0)?;
        SpBattery6::new(sp_ntc_1, sp_ntc_2, sp_ntc_3, sp_crc_6)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_5
///
/// - ID: 260 (0x104)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery5 {
    raw: [u8; 8],
}

impl SpBattery5 {
    pub const MESSAGE_ID: u32 = 260;

    pub const SP_NUMBER_BATT_STRINGS_MIN: u8 = 0_u8;
    pub const SP_NUMBER_BATT_STRINGS_MAX: u8 = 0_u8;
    pub const SP_NUMBER_NTC_MIN: u8 = 0_u8;
    pub const SP_NUMBER_NTC_MAX: u8 = 0_u8;
    pub const SP_CRC_5_MIN: u64 = 0_u64;
    pub const SP_CRC_5_MAX: u64 = 0_u64;

    /// Construct new SP_BATTERY_5 from values
    pub fn new(
        sp_number_batt_strings: u8,
        sp_number_ntc: u8,
        sp_crc_5: u64,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_sp_number_batt_strings(sp_number_batt_strings)?;
        res.set_sp_number_ntc(sp_number_ntc)?;
        res.set_sp_crc_5(sp_crc_5)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// SP_NUMBER_BATT_STRINGS
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_number_batt_strings(&self) -> u8 {
        self.sp_number_batt_strings_raw()
    }

    /// Get raw value of SP_NUMBER_BATT_STRINGS
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_number_batt_strings_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[0..8].load_le::<u8>();

        signal
    }

    /// Set value of SP_NUMBER_BATT_STRINGS
    #[inline(always)]
    pub fn set_sp_number_batt_strings(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 260 });
        }
        self.raw.view_bits_mut::<Lsb0>()[0..8].store_le(value);
        Ok(())
    }

    /// SP_NUMBER_NTC
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_number_ntc(&self) -> u8 {
        self.sp_number_ntc_raw()
    }

    /// Get raw value of SP_NUMBER_NTC
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_number_ntc_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[8..16].load_le::<u8>();

        signal
    }

    /// Set value of SP_NUMBER_NTC
    #[inline(always)]
    pub fn set_sp_number_ntc(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 260 });
        }
        self.raw.view_bits_mut::<Lsb0>()[8..16].store_le(value);
        Ok(())
    }

    /// SP_CRC_5
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_crc_5(&self) -> u64 {
        self.sp_crc_5_raw()
    }

    /// Get raw value of SP_CRC_5
    ///
    /// - Start bit: 16
    /// - Signal size: 48 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_crc_5_raw(&self) -> u64 {
        let signal = self.raw.view_bits::<Lsb0>()[16..64].load_le::<u64>();

        signal
    }

    /// Set value of SP_CRC_5
    #[inline(always)]
    pub fn set_sp_crc_5(&mut self, value: u64) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u64 || 0_u64 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 260 });
        }
        self.raw.view_bits_mut::<Lsb0>()[16..64].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery5 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery5 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery5")
                .field("sp_number_batt_strings", &self.sp_number_batt_strings())
                .field("sp_number_ntc", &self.sp_number_ntc())
                .field("sp_crc_5", &self.sp_crc_5())
                .finish()
        } else {
            f.debug_tuple("SpBattery5").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery5 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let sp_number_batt_strings = u.int_in_range(0..=0)?;
        let sp_number_ntc = u.int_in_range(0..=0)?;
        let sp_crc_5 = u.int_in_range(0..=0)?;
        SpBattery5::new(sp_number_batt_strings, sp_number_ntc, sp_crc_5)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_4
///
/// - ID: 259 (0x103)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery4 {
    raw: [u8; 8],
}

impl SpBattery4 {
    pub const MESSAGE_ID: u32 = 259;

    pub const SP_MOS_TUBE_STATUS_MIN: u16 = 0_u16;
    pub const SP_MOS_TUBE_STATUS_MAX: u16 = 0_u16;
    pub const SP_PRODUCTION_DATE_MIN: u16 = 0_u16;
    pub const SP_PRODUCTION_DATE_MAX: u16 = 0_u16;
    pub const SP_SW_VERSION_MIN: u16 = 0_u16;
    pub const SP_SW_VERSION_MAX: u16 = 0_u16;
    pub const SP_CRC_4_MIN: u16 = 0_u16;
    pub const SP_CRC_4_MAX: u16 = 0_u16;

    /// Construct new SP_BATTERY_4 from values
    pub fn new(
        sp_mos_tube_status: u16,
        sp_production_date: u16,
        sp_sw_version: u16,
        sp_crc_4: u16,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_sp_mos_tube_status(sp_mos_tube_status)?;
        res.set_sp_production_date(sp_production_date)?;
        res.set_sp_sw_version(sp_sw_version)?;
        res.set_sp_crc_4(sp_crc_4)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// SP_MOS_TUBE_STATUS
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_mos_tube_status(&self) -> u16 {
        self.sp_mos_tube_status_raw()
    }

    /// Get raw value of SP_MOS_TUBE_STATUS
    ///
    /// - Start bit: 7
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_mos_tube_status_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Msb0>()[0..16].load_be::<u16>();

        signal
    }

    /// Set value of SP_MOS_TUBE_STATUS
    #[inline(always)]
    pub fn set_sp_mos_tube_status(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 0_u16 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 259 });
        }
        self.raw.view_bits_mut::<Msb0>()[0..16].store_be(value);
        Ok(())
    }

    /// SP_PRODUCTION_DATE
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_production_date(&self) -> u16 {
        self.sp_production_date_raw()
    }

    /// Get raw value of SP_PRODUCTION_DATE
    ///
    /// - Start bit: 23
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_production_date_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Msb0>()[16..32].load_be::<u16>();

        signal
    }

    /// Set value of SP_PRODUCTION_DATE
    #[inline(always)]
    pub fn set_sp_production_date(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 0_u16 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 259 });
        }
        self.raw.view_bits_mut::<Msb0>()[16..32].store_be(value);
        Ok(())
    }

    /// SP_SW_VERSION
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_sw_version(&self) -> u16 {
        self.sp_sw_version_raw()
    }

    /// Get raw value of SP_SW_VERSION
    ///
    /// - Start bit: 39
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_sw_version_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Msb0>()[32..48].load_be::<u16>();

        signal
    }

    /// Set value of SP_SW_VERSION
    #[inline(always)]
    pub fn set_sp_sw_version(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 0_u16 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 259 });
        }
        self.raw.view_bits_mut::<Msb0>()[32..48].store_be(value);
        Ok(())
    }

    /// SP_CRC_4
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_crc_4(&self) -> u16 {
        self.sp_crc_4_raw()
    }

    /// Get raw value of SP_CRC_4
    ///
    /// - Start bit: 55
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_crc_4_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Msb0>()[48..64].load_be::<u16>();

        signal
    }

    /// Set value of SP_CRC_4
    #[inline(always)]
    pub fn set_sp_crc_4(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 0_u16 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 259 });
        }
        self.raw.view_bits_mut::<Msb0>()[48..64].store_be(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery4 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery4 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery4")
                .field("sp_mos_tube_status", &self.sp_mos_tube_status())
                .field("sp_production_date", &self.sp_production_date())
                .field("sp_sw_version", &self.sp_sw_version())
                .field("sp_crc_4", &self.sp_crc_4())
                .finish()
        } else {
            f.debug_tuple("SpBattery4").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery4 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let sp_mos_tube_status = u.int_in_range(0..=0)?;
        let sp_production_date = u.int_in_range(0..=0)?;
        let sp_sw_version = u.int_in_range(0..=0)?;
        let sp_crc_4 = u.int_in_range(0..=0)?;
        SpBattery4::new(
            sp_mos_tube_status,
            sp_production_date,
            sp_sw_version,
            sp_crc_4,
        )
        .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_7
///
/// - ID: 262 (0x106)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery7 {
    raw: [u8; 8],
}

impl SpBattery7 {
    pub const MESSAGE_ID: u32 = 262;

    pub const SP_NTC_4_MIN: f32 = 0_f32;
    pub const SP_NTC_4_MAX: f32 = 0_f32;
    pub const SP_NTC_5_MIN: f32 = 0_f32;
    pub const SP_NTC_5_MAX: f32 = 0_f32;
    pub const SP_NTC_6_MIN: f32 = 0_f32;
    pub const SP_NTC_6_MAX: f32 = 0_f32;
    pub const SP_CRC_7_MIN: u16 = 0_u16;
    pub const SP_CRC_7_MAX: u16 = 0_u16;

    /// Construct new SP_BATTERY_7 from values
    pub fn new(
        sp_ntc_4: f32,
        sp_ntc_5: f32,
        sp_ntc_6: f32,
        sp_crc_7: u16,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_sp_ntc_4(sp_ntc_4)?;
        res.set_sp_ntc_5(sp_ntc_5)?;
        res.set_sp_ntc_6(sp_ntc_6)?;
        res.set_sp_crc_7(sp_crc_7)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// SP_NTC_4
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_ntc_4(&self) -> f32 {
        self.sp_ntc_4_raw()
    }

    /// Get raw value of SP_NTC_4
    ///
    /// - Start bit: 7
    /// - Signal size: 16 bits
    /// - Factor: 0.1
    /// - Offset: -273.1
    /// - Byte order: BigEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn sp_ntc_4_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[0..16].load_be::<u16>();

        let signal = i16::from_ne_bytes(signal.to_ne_bytes());
        let factor = 0.1_f32;
        let offset = -273.1_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_NTC_4
    #[inline(always)]
    pub fn set_sp_ntc_4(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 262 });
        }
        let factor = 0.1_f32;
        let offset = -273.1_f32;
        let value = ((value - offset) / factor) as i16;

        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw.view_bits_mut::<Msb0>()[0..16].store_be(value);
        Ok(())
    }

    /// SP_NTC_5
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_ntc_5(&self) -> f32 {
        self.sp_ntc_5_raw()
    }

    /// Get raw value of SP_NTC_5
    ///
    /// - Start bit: 23
    /// - Signal size: 16 bits
    /// - Factor: 0.1
    /// - Offset: -273.1
    /// - Byte order: BigEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn sp_ntc_5_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[16..32].load_be::<u16>();

        let signal = i16::from_ne_bytes(signal.to_ne_bytes());
        let factor = 0.1_f32;
        let offset = -273.1_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_NTC_5
    #[inline(always)]
    pub fn set_sp_ntc_5(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 262 });
        }
        let factor = 0.1_f32;
        let offset = -273.1_f32;
        let value = ((value - offset) / factor) as i16;

        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw.view_bits_mut::<Msb0>()[16..32].store_be(value);
        Ok(())
    }

    /// SP_NTC_6
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_ntc_6(&self) -> f32 {
        self.sp_ntc_6_raw()
    }

    /// Get raw value of SP_NTC_6
    ///
    /// - Start bit: 39
    /// - Signal size: 16 bits
    /// - Factor: 0.1
    /// - Offset: -273.1
    /// - Byte order: BigEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn sp_ntc_6_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[32..48].load_be::<u16>();

        let signal = i16::from_ne_bytes(signal.to_ne_bytes());
        let factor = 0.1_f32;
        let offset = -273.1_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_NTC_6
    #[inline(always)]
    pub fn set_sp_ntc_6(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 262 });
        }
        let factor = 0.1_f32;
        let offset = -273.1_f32;
        let value = ((value - offset) / factor) as i16;

        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw.view_bits_mut::<Msb0>()[32..48].store_be(value);
        Ok(())
    }

    /// SP_CRC_7
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_crc_7(&self) -> u16 {
        self.sp_crc_7_raw()
    }

    /// Get raw value of SP_CRC_7
    ///
    /// - Start bit: 48
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_crc_7_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Lsb0>()[48..64].load_le::<u16>();

        signal
    }

    /// Set value of SP_CRC_7
    #[inline(always)]
    pub fn set_sp_crc_7(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 0_u16 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 262 });
        }
        self.raw.view_bits_mut::<Lsb0>()[48..64].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery7 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery7 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery7")
                .field("sp_ntc_4", &self.sp_ntc_4())
                .field("sp_ntc_5", &self.sp_ntc_5())
                .field("sp_ntc_6", &self.sp_ntc_6())
                .field("sp_crc_7", &self.sp_crc_7())
                .finish()
        } else {
            f.debug_tuple("SpBattery7").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery7 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let sp_ntc_4 = u.float_in_range(0_f32..=0_f32)?;
        let sp_ntc_5 = u.float_in_range(0_f32..=0_f32)?;
        let sp_ntc_6 = u.float_in_range(0_f32..=0_f32)?;
        let sp_crc_7 = u.int_in_range(0..=0)?;
        SpBattery7::new(sp_ntc_4, sp_ntc_5, sp_ntc_6, sp_crc_7)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_8
///
/// - ID: 263 (0x107)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery8 {
    raw: [u8; 8],
}

impl SpBattery8 {
    pub const MESSAGE_ID: u32 = 263;

    pub const SP_CELL1_V_MIN: f32 = 0_f32;
    pub const SP_CELL1_V_MAX: f32 = 0_f32;
    pub const SP_CELL2_V_MIN: f32 = 0_f32;
    pub const SP_CELL2_V_MAX: f32 = 0_f32;
    pub const SP_CELL3_V_MIN: f32 = 0_f32;
    pub const SP_CELL3_V_MAX: f32 = 0_f32;
    pub const SP_CRC_8_MIN: u16 = 0_u16;
    pub const SP_CRC_8_MAX: u16 = 0_u16;

    /// Construct new SP_BATTERY_8 from values
    pub fn new(
        sp_cell1_v: f32,
        sp_cell2_v: f32,
        sp_cell3_v: f32,
        sp_crc_8: u16,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_sp_cell1_v(sp_cell1_v)?;
        res.set_sp_cell2_v(sp_cell2_v)?;
        res.set_sp_cell3_v(sp_cell3_v)?;
        res.set_sp_crc_8(sp_crc_8)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// SP_CELL1_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell1_v(&self) -> f32 {
        self.sp_cell1_v_raw()
    }

    /// Get raw value of SP_CELL1_V
    ///
    /// - Start bit: 7
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell1_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[0..16].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL1_V
    #[inline(always)]
    pub fn set_sp_cell1_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 263 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[0..16].store_be(value);
        Ok(())
    }

    /// SP_CELL2_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell2_v(&self) -> f32 {
        self.sp_cell2_v_raw()
    }

    /// Get raw value of SP_CELL2_V
    ///
    /// - Start bit: 23
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell2_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[16..32].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL2_V
    #[inline(always)]
    pub fn set_sp_cell2_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 263 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[16..32].store_be(value);
        Ok(())
    }

    /// SP_CELL3_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell3_v(&self) -> f32 {
        self.sp_cell3_v_raw()
    }

    /// Get raw value of SP_CELL3_V
    ///
    /// - Start bit: 39
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell3_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[32..48].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL3_V
    #[inline(always)]
    pub fn set_sp_cell3_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 263 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[32..48].store_be(value);
        Ok(())
    }

    /// SP_CRC_8
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_crc_8(&self) -> u16 {
        self.sp_crc_8_raw()
    }

    /// Get raw value of SP_CRC_8
    ///
    /// - Start bit: 48
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_crc_8_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Lsb0>()[48..64].load_le::<u16>();

        signal
    }

    /// Set value of SP_CRC_8
    #[inline(always)]
    pub fn set_sp_crc_8(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 0_u16 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 263 });
        }
        self.raw.view_bits_mut::<Lsb0>()[48..64].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery8 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery8 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery8")
                .field("sp_cell1_v", &self.sp_cell1_v())
                .field("sp_cell2_v", &self.sp_cell2_v())
                .field("sp_cell3_v", &self.sp_cell3_v())
                .field("sp_crc_8", &self.sp_crc_8())
                .finish()
        } else {
            f.debug_tuple("SpBattery8").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery8 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let sp_cell1_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_cell2_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_cell3_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_crc_8 = u.int_in_range(0..=0)?;
        SpBattery8::new(sp_cell1_v, sp_cell2_v, sp_cell3_v, sp_crc_8)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_9
///
/// - ID: 264 (0x108)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery9 {
    raw: [u8; 8],
}

impl SpBattery9 {
    pub const MESSAGE_ID: u32 = 264;

    pub const SP_CELL4_V_MIN: f32 = 0_f32;
    pub const SP_CELL4_V_MAX: f32 = 0_f32;
    pub const SP_CELL5_V_MIN: f32 = 0_f32;
    pub const SP_CELL5_V_MAX: f32 = 0_f32;
    pub const SP_CELL6_V_MIN: f32 = 0_f32;
    pub const SP_CELL6_V_MAX: f32 = 0_f32;
    pub const SP_CRC_9_MIN: u16 = 0_u16;
    pub const SP_CRC_9_MAX: u16 = 0_u16;

    /// Construct new SP_BATTERY_9 from values
    pub fn new(
        sp_cell4_v: f32,
        sp_cell5_v: f32,
        sp_cell6_v: f32,
        sp_crc_9: u16,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_sp_cell4_v(sp_cell4_v)?;
        res.set_sp_cell5_v(sp_cell5_v)?;
        res.set_sp_cell6_v(sp_cell6_v)?;
        res.set_sp_crc_9(sp_crc_9)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// SP_CELL4_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell4_v(&self) -> f32 {
        self.sp_cell4_v_raw()
    }

    /// Get raw value of SP_CELL4_V
    ///
    /// - Start bit: 7
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell4_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[0..16].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL4_V
    #[inline(always)]
    pub fn set_sp_cell4_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 264 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[0..16].store_be(value);
        Ok(())
    }

    /// SP_CELL5_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell5_v(&self) -> f32 {
        self.sp_cell5_v_raw()
    }

    /// Get raw value of SP_CELL5_V
    ///
    /// - Start bit: 23
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell5_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[16..32].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL5_V
    #[inline(always)]
    pub fn set_sp_cell5_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 264 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[16..32].store_be(value);
        Ok(())
    }

    /// SP_CELL6_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell6_v(&self) -> f32 {
        self.sp_cell6_v_raw()
    }

    /// Get raw value of SP_CELL6_V
    ///
    /// - Start bit: 39
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell6_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[32..48].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL6_V
    #[inline(always)]
    pub fn set_sp_cell6_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 264 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[32..48].store_be(value);
        Ok(())
    }

    /// SP_CRC_9
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_crc_9(&self) -> u16 {
        self.sp_crc_9_raw()
    }

    /// Get raw value of SP_CRC_9
    ///
    /// - Start bit: 48
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_crc_9_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Lsb0>()[48..64].load_le::<u16>();

        signal
    }

    /// Set value of SP_CRC_9
    #[inline(always)]
    pub fn set_sp_crc_9(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 0_u16 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 264 });
        }
        self.raw.view_bits_mut::<Lsb0>()[48..64].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery9 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery9 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery9")
                .field("sp_cell4_v", &self.sp_cell4_v())
                .field("sp_cell5_v", &self.sp_cell5_v())
                .field("sp_cell6_v", &self.sp_cell6_v())
                .field("sp_crc_9", &self.sp_crc_9())
                .finish()
        } else {
            f.debug_tuple("SpBattery9").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery9 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let sp_cell4_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_cell5_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_cell6_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_crc_9 = u.int_in_range(0..=0)?;
        SpBattery9::new(sp_cell4_v, sp_cell5_v, sp_cell6_v, sp_crc_9)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_10
///
/// - ID: 265 (0x109)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery10 {
    raw: [u8; 8],
}

impl SpBattery10 {
    pub const MESSAGE_ID: u32 = 265;

    pub const SP_CELL_7_V_MIN: f32 = 0_f32;
    pub const SP_CELL_7_V_MAX: f32 = 0_f32;
    pub const SP_CELL_8_V_MIN: f32 = 0_f32;
    pub const SP_CELL_8_V_MAX: f32 = 0_f32;
    pub const SP_CELL_9_V_MIN: f32 = 0_f32;
    pub const SP_CELL_9_V_MAX: f32 = 0_f32;
    pub const SP_CRC_10_MIN: u16 = 0_u16;
    pub const SP_CRC_10_MAX: u16 = 0_u16;

    /// Construct new SP_BATTERY_10 from values
    pub fn new(
        sp_cell_7_v: f32,
        sp_cell_8_v: f32,
        sp_cell_9_v: f32,
        sp_crc_10: u16,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_sp_cell_7_v(sp_cell_7_v)?;
        res.set_sp_cell_8_v(sp_cell_8_v)?;
        res.set_sp_cell_9_v(sp_cell_9_v)?;
        res.set_sp_crc_10(sp_crc_10)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// SP_CELL_7_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell_7_v(&self) -> f32 {
        self.sp_cell_7_v_raw()
    }

    /// Get raw value of SP_CELL_7_V
    ///
    /// - Start bit: 7
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell_7_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[0..16].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL_7_V
    #[inline(always)]
    pub fn set_sp_cell_7_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 265 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[0..16].store_be(value);
        Ok(())
    }

    /// SP_CELL_8_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell_8_v(&self) -> f32 {
        self.sp_cell_8_v_raw()
    }

    /// Get raw value of SP_CELL_8_V
    ///
    /// - Start bit: 23
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell_8_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[16..32].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL_8_V
    #[inline(always)]
    pub fn set_sp_cell_8_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 265 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[16..32].store_be(value);
        Ok(())
    }

    /// SP_CELL_9_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell_9_v(&self) -> f32 {
        self.sp_cell_9_v_raw()
    }

    /// Get raw value of SP_CELL_9_V
    ///
    /// - Start bit: 39
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell_9_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[32..48].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL_9_V
    #[inline(always)]
    pub fn set_sp_cell_9_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 265 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[32..48].store_be(value);
        Ok(())
    }

    /// SP_CRC_10
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_crc_10(&self) -> u16 {
        self.sp_crc_10_raw()
    }

    /// Get raw value of SP_CRC_10
    ///
    /// - Start bit: 48
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_crc_10_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Lsb0>()[48..64].load_le::<u16>();

        signal
    }

    /// Set value of SP_CRC_10
    #[inline(always)]
    pub fn set_sp_crc_10(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 0_u16 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 265 });
        }
        self.raw.view_bits_mut::<Lsb0>()[48..64].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery10 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery10 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery10")
                .field("sp_cell_7_v", &self.sp_cell_7_v())
                .field("sp_cell_8_v", &self.sp_cell_8_v())
                .field("sp_cell_9_v", &self.sp_cell_9_v())
                .field("sp_crc_10", &self.sp_crc_10())
                .finish()
        } else {
            f.debug_tuple("SpBattery10").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery10 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let sp_cell_7_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_cell_8_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_cell_9_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_crc_10 = u.int_in_range(0..=0)?;
        SpBattery10::new(sp_cell_7_v, sp_cell_8_v, sp_cell_9_v, sp_crc_10)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_11
///
/// - ID: 266 (0x10a)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery11 {
    raw: [u8; 8],
}

impl SpBattery11 {
    pub const MESSAGE_ID: u32 = 266;

    pub const SP_CELL_10_V_MIN: f32 = 0_f32;
    pub const SP_CELL_10_V_MAX: f32 = 0_f32;
    pub const SP_CELL_11_V_MIN: f32 = 0_f32;
    pub const SP_CELL_11_V_MAX: f32 = 0_f32;
    pub const SP_CELL_12_V_MIN: f32 = 0_f32;
    pub const SP_CELL_12_V_MAX: f32 = 0_f32;
    pub const SP_CRC_11_MIN: u16 = 0_u16;
    pub const SP_CRC_11_MAX: u16 = 0_u16;

    /// Construct new SP_BATTERY_11 from values
    pub fn new(
        sp_cell_10_v: f32,
        sp_cell_11_v: f32,
        sp_cell_12_v: f32,
        sp_crc_11: u16,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_sp_cell_10_v(sp_cell_10_v)?;
        res.set_sp_cell_11_v(sp_cell_11_v)?;
        res.set_sp_cell_12_v(sp_cell_12_v)?;
        res.set_sp_crc_11(sp_crc_11)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// SP_CELL_10_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell_10_v(&self) -> f32 {
        self.sp_cell_10_v_raw()
    }

    /// Get raw value of SP_CELL_10_V
    ///
    /// - Start bit: 7
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell_10_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[0..16].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL_10_V
    #[inline(always)]
    pub fn set_sp_cell_10_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 266 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[0..16].store_be(value);
        Ok(())
    }

    /// SP_CELL_11_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell_11_v(&self) -> f32 {
        self.sp_cell_11_v_raw()
    }

    /// Get raw value of SP_CELL_11_V
    ///
    /// - Start bit: 23
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell_11_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[16..32].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL_11_V
    #[inline(always)]
    pub fn set_sp_cell_11_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 266 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[16..32].store_be(value);
        Ok(())
    }

    /// SP_CELL_12_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell_12_v(&self) -> f32 {
        self.sp_cell_12_v_raw()
    }

    /// Get raw value of SP_CELL_12_V
    ///
    /// - Start bit: 39
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell_12_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[32..48].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL_12_V
    #[inline(always)]
    pub fn set_sp_cell_12_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 266 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[32..48].store_be(value);
        Ok(())
    }

    /// SP_CRC_11
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_crc_11(&self) -> u16 {
        self.sp_crc_11_raw()
    }

    /// Get raw value of SP_CRC_11
    ///
    /// - Start bit: 48
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_crc_11_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Lsb0>()[48..64].load_le::<u16>();

        signal
    }

    /// Set value of SP_CRC_11
    #[inline(always)]
    pub fn set_sp_crc_11(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 0_u16 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 266 });
        }
        self.raw.view_bits_mut::<Lsb0>()[48..64].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery11 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery11 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery11")
                .field("sp_cell_10_v", &self.sp_cell_10_v())
                .field("sp_cell_11_v", &self.sp_cell_11_v())
                .field("sp_cell_12_v", &self.sp_cell_12_v())
                .field("sp_crc_11", &self.sp_crc_11())
                .finish()
        } else {
            f.debug_tuple("SpBattery11").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery11 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let sp_cell_10_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_cell_11_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_cell_12_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_crc_11 = u.int_in_range(0..=0)?;
        SpBattery11::new(sp_cell_10_v, sp_cell_11_v, sp_cell_12_v, sp_crc_11)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_12
///
/// - ID: 267 (0x10b)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery12 {
    raw: [u8; 8],
}

impl SpBattery12 {
    pub const MESSAGE_ID: u32 = 267;

    pub const SP_CELL13_V_MIN: f32 = 0_f32;
    pub const SP_CELL13_V_MAX: f32 = 0_f32;
    pub const SP_CELL14_V_MIN: f32 = 0_f32;
    pub const SP_CELL14_V_MAX: f32 = 0_f32;
    pub const SP_CELL15_V_MIN: f32 = 0_f32;
    pub const SP_CELL15_V_MAX: f32 = 0_f32;
    pub const SP_CRC_12_MIN: u16 = 0_u16;
    pub const SP_CRC_12_MAX: u16 = 0_u16;

    /// Construct new SP_BATTERY_12 from values
    pub fn new(
        sp_cell13_v: f32,
        sp_cell14_v: f32,
        sp_cell15_v: f32,
        sp_crc_12: u16,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_sp_cell13_v(sp_cell13_v)?;
        res.set_sp_cell14_v(sp_cell14_v)?;
        res.set_sp_cell15_v(sp_cell15_v)?;
        res.set_sp_crc_12(sp_crc_12)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// SP_CELL13_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell13_v(&self) -> f32 {
        self.sp_cell13_v_raw()
    }

    /// Get raw value of SP_CELL13_V
    ///
    /// - Start bit: 7
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell13_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[0..16].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL13_V
    #[inline(always)]
    pub fn set_sp_cell13_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 267 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[0..16].store_be(value);
        Ok(())
    }

    /// SP_CELL14_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell14_v(&self) -> f32 {
        self.sp_cell14_v_raw()
    }

    /// Get raw value of SP_CELL14_V
    ///
    /// - Start bit: 23
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell14_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[16..32].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL14_V
    #[inline(always)]
    pub fn set_sp_cell14_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 267 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[16..32].store_be(value);
        Ok(())
    }

    /// SP_CELL15_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell15_v(&self) -> f32 {
        self.sp_cell15_v_raw()
    }

    /// Get raw value of SP_CELL15_V
    ///
    /// - Start bit: 39
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell15_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[32..48].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL15_V
    #[inline(always)]
    pub fn set_sp_cell15_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 267 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[32..48].store_be(value);
        Ok(())
    }

    /// SP_CRC_12
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_crc_12(&self) -> u16 {
        self.sp_crc_12_raw()
    }

    /// Get raw value of SP_CRC_12
    ///
    /// - Start bit: 48
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_crc_12_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Lsb0>()[48..64].load_le::<u16>();

        signal
    }

    /// Set value of SP_CRC_12
    #[inline(always)]
    pub fn set_sp_crc_12(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 0_u16 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 267 });
        }
        self.raw.view_bits_mut::<Lsb0>()[48..64].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery12 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery12 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery12")
                .field("sp_cell13_v", &self.sp_cell13_v())
                .field("sp_cell14_v", &self.sp_cell14_v())
                .field("sp_cell15_v", &self.sp_cell15_v())
                .field("sp_crc_12", &self.sp_crc_12())
                .finish()
        } else {
            f.debug_tuple("SpBattery12").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery12 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let sp_cell13_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_cell14_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_cell15_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_crc_12 = u.int_in_range(0..=0)?;
        SpBattery12::new(sp_cell13_v, sp_cell14_v, sp_cell15_v, sp_crc_12)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_13
///
/// - ID: 268 (0x10c)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery13 {
    raw: [u8; 8],
}

impl SpBattery13 {
    pub const MESSAGE_ID: u32 = 268;

    pub const SP_CELL16_V_MIN: f32 = 0_f32;
    pub const SP_CELL16_V_MAX: f32 = 0_f32;
    pub const SP_CELL17_V_MIN: f32 = 0_f32;
    pub const SP_CELL17_V_MAX: f32 = 0_f32;
    pub const SP_CELL18_V_MIN: f32 = 0_f32;
    pub const SP_CELL18_V_MAX: f32 = 0_f32;
    pub const SP_CRC_13_MIN: u16 = 0_u16;
    pub const SP_CRC_13_MAX: u16 = 0_u16;

    /// Construct new SP_BATTERY_13 from values
    pub fn new(
        sp_cell16_v: f32,
        sp_cell17_v: f32,
        sp_cell18_v: f32,
        sp_crc_13: u16,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_sp_cell16_v(sp_cell16_v)?;
        res.set_sp_cell17_v(sp_cell17_v)?;
        res.set_sp_cell18_v(sp_cell18_v)?;
        res.set_sp_crc_13(sp_crc_13)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// SP_CELL16_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell16_v(&self) -> f32 {
        self.sp_cell16_v_raw()
    }

    /// Get raw value of SP_CELL16_V
    ///
    /// - Start bit: 7
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell16_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[0..16].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL16_V
    #[inline(always)]
    pub fn set_sp_cell16_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 268 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[0..16].store_be(value);
        Ok(())
    }

    /// SP_CELL17_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell17_v(&self) -> f32 {
        self.sp_cell17_v_raw()
    }

    /// Get raw value of SP_CELL17_V
    ///
    /// - Start bit: 23
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell17_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[16..32].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL17_V
    #[inline(always)]
    pub fn set_sp_cell17_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 268 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[16..32].store_be(value);
        Ok(())
    }

    /// SP_CELL18_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell18_v(&self) -> f32 {
        self.sp_cell18_v_raw()
    }

    /// Get raw value of SP_CELL18_V
    ///
    /// - Start bit: 39
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell18_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[32..48].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL18_V
    #[inline(always)]
    pub fn set_sp_cell18_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 268 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[32..48].store_be(value);
        Ok(())
    }

    /// SP_CRC_13
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_crc_13(&self) -> u16 {
        self.sp_crc_13_raw()
    }

    /// Get raw value of SP_CRC_13
    ///
    /// - Start bit: 48
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_crc_13_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Lsb0>()[48..64].load_le::<u16>();

        signal
    }

    /// Set value of SP_CRC_13
    #[inline(always)]
    pub fn set_sp_crc_13(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 0_u16 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 268 });
        }
        self.raw.view_bits_mut::<Lsb0>()[48..64].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery13 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery13 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery13")
                .field("sp_cell16_v", &self.sp_cell16_v())
                .field("sp_cell17_v", &self.sp_cell17_v())
                .field("sp_cell18_v", &self.sp_cell18_v())
                .field("sp_crc_13", &self.sp_crc_13())
                .finish()
        } else {
            f.debug_tuple("SpBattery13").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery13 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let sp_cell16_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_cell17_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_cell18_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_crc_13 = u.int_in_range(0..=0)?;
        SpBattery13::new(sp_cell16_v, sp_cell17_v, sp_cell18_v, sp_crc_13)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_14
///
/// - ID: 269 (0x10d)
/// - Size: 6 bytes
#[derive(Clone, Copy)]
pub struct SpBattery14 {
    raw: [u8; 6],
}

impl SpBattery14 {
    pub const MESSAGE_ID: u32 = 269;

    pub const SP_CELL19_V_MIN: f32 = 0_f32;
    pub const SP_CELL19_V_MAX: f32 = 0_f32;
    pub const SP_CELL20_V_MIN: f32 = 0_f32;
    pub const SP_CELL20_V_MAX: f32 = 0_f32;
    pub const SP_CELL21_V_MIN: f32 = 0_f32;
    pub const SP_CELL21_V_MAX: f32 = 0_f32;

    /// Construct new SP_BATTERY_14 from values
    pub fn new(sp_cell19_v: f32, sp_cell20_v: f32, sp_cell21_v: f32) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 6] };
        res.set_sp_cell19_v(sp_cell19_v)?;
        res.set_sp_cell20_v(sp_cell20_v)?;
        res.set_sp_cell21_v(sp_cell21_v)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// SP_CELL19_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell19_v(&self) -> f32 {
        self.sp_cell19_v_raw()
    }

    /// Get raw value of SP_CELL19_V
    ///
    /// - Start bit: 7
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell19_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[0..16].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL19_V
    #[inline(always)]
    pub fn set_sp_cell19_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 269 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[0..16].store_be(value);
        Ok(())
    }

    /// SP_CELL20_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell20_v(&self) -> f32 {
        self.sp_cell20_v_raw()
    }

    /// Get raw value of SP_CELL20_V
    ///
    /// - Start bit: 23
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell20_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[16..32].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL20_V
    #[inline(always)]
    pub fn set_sp_cell20_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 269 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[16..32].store_be(value);
        Ok(())
    }

    /// SP_CELL21_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell21_v(&self) -> f32 {
        self.sp_cell21_v_raw()
    }

    /// Get raw value of SP_CELL21_V
    ///
    /// - Start bit: 39
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell21_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[32..48].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL21_V
    #[inline(always)]
    pub fn set_sp_cell21_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 269 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[32..48].store_be(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery14 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 6 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 6];
        raw.copy_from_slice(&payload[..6]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery14 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery14")
                .field("sp_cell19_v", &self.sp_cell19_v())
                .field("sp_cell20_v", &self.sp_cell20_v())
                .field("sp_cell21_v", &self.sp_cell21_v())
                .finish()
        } else {
            f.debug_tuple("SpBattery14").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery14 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let sp_cell19_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_cell20_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_cell21_v = u.float_in_range(0_f32..=0_f32)?;
        SpBattery14::new(sp_cell19_v, sp_cell20_v, sp_cell21_v)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_15
///
/// - ID: 270 (0x10e)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery15 {
    raw: [u8; 8],
}

impl SpBattery15 {
    pub const MESSAGE_ID: u32 = 270;

    pub const SP_CELL22_V_MIN: f32 = 0_f32;
    pub const SP_CELL22_V_MAX: f32 = 0_f32;
    pub const SP_CELL23_V_MIN: f32 = 0_f32;
    pub const SP_CELL23_V_MAX: f32 = 0_f32;
    pub const SP_CELL24_V_MIN: f32 = 0_f32;
    pub const SP_CELL24_V_MAX: f32 = 0_f32;
    pub const SP_CRC_15_MIN: u16 = 0_u16;
    pub const SP_CRC_15_MAX: u16 = 0_u16;

    /// Construct new SP_BATTERY_15 from values
    pub fn new(
        sp_cell22_v: f32,
        sp_cell23_v: f32,
        sp_cell24_v: f32,
        sp_crc_15: u16,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_sp_cell22_v(sp_cell22_v)?;
        res.set_sp_cell23_v(sp_cell23_v)?;
        res.set_sp_cell24_v(sp_cell24_v)?;
        res.set_sp_crc_15(sp_crc_15)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// SP_CELL22_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell22_v(&self) -> f32 {
        self.sp_cell22_v_raw()
    }

    /// Get raw value of SP_CELL22_V
    ///
    /// - Start bit: 7
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell22_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[0..16].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL22_V
    #[inline(always)]
    pub fn set_sp_cell22_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 270 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[0..16].store_be(value);
        Ok(())
    }

    /// SP_CELL23_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell23_v(&self) -> f32 {
        self.sp_cell23_v_raw()
    }

    /// Get raw value of SP_CELL23_V
    ///
    /// - Start bit: 23
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell23_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[16..32].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL23_V
    #[inline(always)]
    pub fn set_sp_cell23_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 270 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[16..32].store_be(value);
        Ok(())
    }

    /// SP_CELL24_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell24_v(&self) -> f32 {
        self.sp_cell24_v_raw()
    }

    /// Get raw value of SP_CELL24_V
    ///
    /// - Start bit: 39
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell24_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[32..48].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL24_V
    #[inline(always)]
    pub fn set_sp_cell24_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 270 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[32..48].store_be(value);
        Ok(())
    }

    /// SP_CRC_15
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_crc_15(&self) -> u16 {
        self.sp_crc_15_raw()
    }

    /// Get raw value of SP_CRC_15
    ///
    /// - Start bit: 48
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_crc_15_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Lsb0>()[48..64].load_le::<u16>();

        signal
    }

    /// Set value of SP_CRC_15
    #[inline(always)]
    pub fn set_sp_crc_15(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 0_u16 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 270 });
        }
        self.raw.view_bits_mut::<Lsb0>()[48..64].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery15 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery15 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery15")
                .field("sp_cell22_v", &self.sp_cell22_v())
                .field("sp_cell23_v", &self.sp_cell23_v())
                .field("sp_cell24_v", &self.sp_cell24_v())
                .field("sp_crc_15", &self.sp_crc_15())
                .finish()
        } else {
            f.debug_tuple("SpBattery15").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery15 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let sp_cell22_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_cell23_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_cell24_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_crc_15 = u.int_in_range(0..=0)?;
        SpBattery15::new(sp_cell22_v, sp_cell23_v, sp_cell24_v, sp_crc_15)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_16
///
/// - ID: 271 (0x10f)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery16 {
    raw: [u8; 8],
}

impl SpBattery16 {
    pub const MESSAGE_ID: u32 = 271;

    pub const SP_CELL25_V_MIN: f32 = 0_f32;
    pub const SP_CELL25_V_MAX: f32 = 0_f32;
    pub const SP_CELL26_V_MIN: f32 = 0_f32;
    pub const SP_CELL26_V_MAX: f32 = 0_f32;
    pub const SP_CELL27_V_MIN: f32 = 0_f32;
    pub const SP_CELL27_V_MAX: f32 = 0_f32;
    pub const SP_CRC16_MIN: u16 = 0_u16;
    pub const SP_CRC16_MAX: u16 = 0_u16;

    /// Construct new SP_BATTERY_16 from values
    pub fn new(
        sp_cell25_v: f32,
        sp_cell26_v: f32,
        sp_cell27_v: f32,
        sp_crc16: u16,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_sp_cell25_v(sp_cell25_v)?;
        res.set_sp_cell26_v(sp_cell26_v)?;
        res.set_sp_cell27_v(sp_cell27_v)?;
        res.set_sp_crc16(sp_crc16)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// SP_CELL25_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell25_v(&self) -> f32 {
        self.sp_cell25_v_raw()
    }

    /// Get raw value of SP_CELL25_V
    ///
    /// - Start bit: 7
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell25_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[0..16].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL25_V
    #[inline(always)]
    pub fn set_sp_cell25_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 271 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[0..16].store_be(value);
        Ok(())
    }

    /// SP_CELL26_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell26_v(&self) -> f32 {
        self.sp_cell26_v_raw()
    }

    /// Get raw value of SP_CELL26_V
    ///
    /// - Start bit: 23
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell26_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[16..32].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL26_V
    #[inline(always)]
    pub fn set_sp_cell26_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 271 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[16..32].store_be(value);
        Ok(())
    }

    /// SP_CELL27_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell27_v(&self) -> f32 {
        self.sp_cell27_v_raw()
    }

    /// Get raw value of SP_CELL27_V
    ///
    /// - Start bit: 39
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell27_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[32..48].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL27_V
    #[inline(always)]
    pub fn set_sp_cell27_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 271 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[32..48].store_be(value);
        Ok(())
    }

    /// SP_CRC16
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_crc16(&self) -> u16 {
        self.sp_crc16_raw()
    }

    /// Get raw value of SP_CRC16
    ///
    /// - Start bit: 48
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_crc16_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Lsb0>()[48..64].load_le::<u16>();

        signal
    }

    /// Set value of SP_CRC16
    #[inline(always)]
    pub fn set_sp_crc16(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 0_u16 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 271 });
        }
        self.raw.view_bits_mut::<Lsb0>()[48..64].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery16 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery16 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery16")
                .field("sp_cell25_v", &self.sp_cell25_v())
                .field("sp_cell26_v", &self.sp_cell26_v())
                .field("sp_cell27_v", &self.sp_cell27_v())
                .field("sp_crc16", &self.sp_crc16())
                .finish()
        } else {
            f.debug_tuple("SpBattery16").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery16 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let sp_cell25_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_cell26_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_cell27_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_crc16 = u.int_in_range(0..=0)?;
        SpBattery16::new(sp_cell25_v, sp_cell26_v, sp_cell27_v, sp_crc16)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_17
///
/// - ID: 272 (0x110)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery17 {
    raw: [u8; 8],
}

impl SpBattery17 {
    pub const MESSAGE_ID: u32 = 272;

    pub const SP_CELL28_V_MIN: f32 = 0_f32;
    pub const SP_CELL28_V_MAX: f32 = 0_f32;
    pub const SP_CELL29_V_MIN: f32 = 0_f32;
    pub const SP_CELL29_V_MAX: f32 = 0_f32;
    pub const SP_CELL30_V_MIN: f32 = 0_f32;
    pub const SP_CELL30_V_MAX: f32 = 0_f32;
    pub const SP_CRC17_MIN: u16 = 0_u16;
    pub const SP_CRC17_MAX: u16 = 0_u16;

    /// Construct new SP_BATTERY_17 from values
    pub fn new(
        sp_cell28_v: f32,
        sp_cell29_v: f32,
        sp_cell30_v: f32,
        sp_crc17: u16,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_sp_cell28_v(sp_cell28_v)?;
        res.set_sp_cell29_v(sp_cell29_v)?;
        res.set_sp_cell30_v(sp_cell30_v)?;
        res.set_sp_crc17(sp_crc17)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// SP_CELL28_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell28_v(&self) -> f32 {
        self.sp_cell28_v_raw()
    }

    /// Get raw value of SP_CELL28_V
    ///
    /// - Start bit: 7
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell28_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[0..16].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL28_V
    #[inline(always)]
    pub fn set_sp_cell28_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 272 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[0..16].store_be(value);
        Ok(())
    }

    /// SP_CELL29_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell29_v(&self) -> f32 {
        self.sp_cell29_v_raw()
    }

    /// Get raw value of SP_CELL29_V
    ///
    /// - Start bit: 23
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell29_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[16..32].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL29_V
    #[inline(always)]
    pub fn set_sp_cell29_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 272 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[16..32].store_be(value);
        Ok(())
    }

    /// SP_CELL30_V
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_cell30_v(&self) -> f32 {
        self.sp_cell30_v_raw()
    }

    /// Get raw value of SP_CELL30_V
    ///
    /// - Start bit: 39
    /// - Signal size: 16 bits
    /// - Factor: 0.001
    /// - Offset: 0
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_cell30_v_raw(&self) -> f32 {
        let signal = self.raw.view_bits::<Msb0>()[32..48].load_be::<u16>();

        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }

    /// Set value of SP_CELL30_V
    #[inline(always)]
    pub fn set_sp_cell30_v(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_f32 || 0_f32 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 272 });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u16;

        self.raw.view_bits_mut::<Msb0>()[32..48].store_be(value);
        Ok(())
    }

    /// SP_CRC17
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sp_crc17(&self) -> u16 {
        self.sp_crc17_raw()
    }

    /// Get raw value of SP_CRC17
    ///
    /// - Start bit: 48
    /// - Signal size: 16 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sp_crc17_raw(&self) -> u16 {
        let signal = self.raw.view_bits::<Lsb0>()[48..64].load_le::<u16>();

        signal
    }

    /// Set value of SP_CRC17
    #[inline(always)]
    pub fn set_sp_crc17(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u16 || 0_u16 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 272 });
        }
        self.raw.view_bits_mut::<Lsb0>()[48..64].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery17 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery17 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery17")
                .field("sp_cell28_v", &self.sp_cell28_v())
                .field("sp_cell29_v", &self.sp_cell29_v())
                .field("sp_cell30_v", &self.sp_cell30_v())
                .field("sp_crc17", &self.sp_crc17())
                .finish()
        } else {
            f.debug_tuple("SpBattery17").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery17 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let sp_cell28_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_cell29_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_cell30_v = u.float_in_range(0_f32..=0_f32)?;
        let sp_crc17 = u.int_in_range(0..=0)?;
        SpBattery17::new(sp_cell28_v, sp_cell29_v, sp_cell30_v, sp_crc17)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_20
///
/// - ID: 273 (0x111)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery20 {
    raw: [u8; 8],
}

impl SpBattery20 {
    pub const MESSAGE_ID: u32 = 273;

    pub const BATTERY_SN_CHAR_1_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_1_MAX: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_2_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_2_MAX: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_3_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_3_MAX: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_4_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_4_MAX: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_5_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_5_MAX: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_6_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_6_MAX: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_7_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_7_MAX: u8 = 0_u8;

    /// Construct new SP_BATTERY_20 from values
    pub fn new(
        battery_sn_char_1: u8,
        battery_sn_char_2: u8,
        battery_sn_char_3: u8,
        battery_sn_char_4: u8,
        battery_sn_char_5: u8,
        battery_sn_char_6: u8,
        battery_sn_char_7: u8,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_battery_sn_char_1(battery_sn_char_1)?;
        res.set_battery_sn_char_2(battery_sn_char_2)?;
        res.set_battery_sn_char_3(battery_sn_char_3)?;
        res.set_battery_sn_char_4(battery_sn_char_4)?;
        res.set_battery_sn_char_5(battery_sn_char_5)?;
        res.set_battery_sn_char_6(battery_sn_char_6)?;
        res.set_battery_sn_char_7(battery_sn_char_7)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// Battery_SN_char_1
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_1(&self) -> u8 {
        self.battery_sn_char_1_raw()
    }

    /// Get raw value of Battery_SN_char_1
    ///
    /// - Start bit: 7
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_1_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[7..15].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_1
    #[inline(always)]
    pub fn set_battery_sn_char_1(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 273 });
        }
        self.raw.view_bits_mut::<Lsb0>()[7..15].store_le(value);
        Ok(())
    }

    /// Battery_SN_char_2
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_2(&self) -> u8 {
        self.battery_sn_char_2_raw()
    }

    /// Get raw value of Battery_SN_char_2
    ///
    /// - Start bit: 15
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_2_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[15..23].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_2
    #[inline(always)]
    pub fn set_battery_sn_char_2(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 273 });
        }
        self.raw.view_bits_mut::<Lsb0>()[15..23].store_le(value);
        Ok(())
    }

    /// Battery_SN_char_3
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_3(&self) -> u8 {
        self.battery_sn_char_3_raw()
    }

    /// Get raw value of Battery_SN_char_3
    ///
    /// - Start bit: 23
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_3_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[23..31].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_3
    #[inline(always)]
    pub fn set_battery_sn_char_3(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 273 });
        }
        self.raw.view_bits_mut::<Lsb0>()[23..31].store_le(value);
        Ok(())
    }

    /// Battery_SN_char_4
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_4(&self) -> u8 {
        self.battery_sn_char_4_raw()
    }

    /// Get raw value of Battery_SN_char_4
    ///
    /// - Start bit: 31
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_4_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[31..39].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_4
    #[inline(always)]
    pub fn set_battery_sn_char_4(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 273 });
        }
        self.raw.view_bits_mut::<Lsb0>()[31..39].store_le(value);
        Ok(())
    }

    /// Battery_SN_char_5
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_5(&self) -> u8 {
        self.battery_sn_char_5_raw()
    }

    /// Get raw value of Battery_SN_char_5
    ///
    /// - Start bit: 39
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_5_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[39..47].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_5
    #[inline(always)]
    pub fn set_battery_sn_char_5(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 273 });
        }
        self.raw.view_bits_mut::<Lsb0>()[39..47].store_le(value);
        Ok(())
    }

    /// Battery_SN_char_6
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_6(&self) -> u8 {
        self.battery_sn_char_6_raw()
    }

    /// Get raw value of Battery_SN_char_6
    ///
    /// - Start bit: 47
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_6_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[47..55].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_6
    #[inline(always)]
    pub fn set_battery_sn_char_6(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 273 });
        }
        self.raw.view_bits_mut::<Lsb0>()[47..55].store_le(value);
        Ok(())
    }

    /// Battery_SN_char_7
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_7(&self) -> u8 {
        self.battery_sn_char_7_raw()
    }

    /// Get raw value of Battery_SN_char_7
    ///
    /// - Start bit: 55
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_7_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[55..63].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_7
    #[inline(always)]
    pub fn set_battery_sn_char_7(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 273 });
        }
        self.raw.view_bits_mut::<Lsb0>()[55..63].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery20 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery20 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery20")
                .field("battery_sn_char_1", &self.battery_sn_char_1())
                .field("battery_sn_char_2", &self.battery_sn_char_2())
                .field("battery_sn_char_3", &self.battery_sn_char_3())
                .field("battery_sn_char_4", &self.battery_sn_char_4())
                .field("battery_sn_char_5", &self.battery_sn_char_5())
                .field("battery_sn_char_6", &self.battery_sn_char_6())
                .field("battery_sn_char_7", &self.battery_sn_char_7())
                .finish()
        } else {
            f.debug_tuple("SpBattery20").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery20 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let battery_sn_char_1 = u.int_in_range(0..=0)?;
        let battery_sn_char_2 = u.int_in_range(0..=0)?;
        let battery_sn_char_3 = u.int_in_range(0..=0)?;
        let battery_sn_char_4 = u.int_in_range(0..=0)?;
        let battery_sn_char_5 = u.int_in_range(0..=0)?;
        let battery_sn_char_6 = u.int_in_range(0..=0)?;
        let battery_sn_char_7 = u.int_in_range(0..=0)?;
        SpBattery20::new(
            battery_sn_char_1,
            battery_sn_char_2,
            battery_sn_char_3,
            battery_sn_char_4,
            battery_sn_char_5,
            battery_sn_char_6,
            battery_sn_char_7,
        )
        .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_21
///
/// - ID: 274 (0x112)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery21 {
    raw: [u8; 8],
}

impl SpBattery21 {
    pub const MESSAGE_ID: u32 = 274;

    pub const BATTERY_SN_CHAR_8_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_8_MAX: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_9_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_9_MAX: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_10_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_10_MAX: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_11_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_11_MAX: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_12_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_12_MAX: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_13_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_13_MAX: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_14_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_14_MAX: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_15_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_15_MAX: u8 = 0_u8;

    /// Construct new SP_BATTERY_21 from values
    pub fn new(
        battery_sn_char_8: u8,
        battery_sn_char_9: u8,
        battery_sn_char_10: u8,
        battery_sn_char_11: u8,
        battery_sn_char_12: u8,
        battery_sn_char_13: u8,
        battery_sn_char_14: u8,
        battery_sn_char_15: u8,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_battery_sn_char_8(battery_sn_char_8)?;
        res.set_battery_sn_char_9(battery_sn_char_9)?;
        res.set_battery_sn_char_10(battery_sn_char_10)?;
        res.set_battery_sn_char_11(battery_sn_char_11)?;
        res.set_battery_sn_char_12(battery_sn_char_12)?;
        res.set_battery_sn_char_13(battery_sn_char_13)?;
        res.set_battery_sn_char_14(battery_sn_char_14)?;
        res.set_battery_sn_char_15(battery_sn_char_15)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// Battery_SN_char_8
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_8(&self) -> u8 {
        self.battery_sn_char_8_raw()
    }

    /// Get raw value of Battery_SN_char_8
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_8_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[0..8].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_8
    #[inline(always)]
    pub fn set_battery_sn_char_8(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 274 });
        }
        self.raw.view_bits_mut::<Lsb0>()[0..8].store_le(value);
        Ok(())
    }

    /// Battery_SN_char_9
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_9(&self) -> u8 {
        self.battery_sn_char_9_raw()
    }

    /// Get raw value of Battery_SN_char_9
    ///
    /// - Start bit: 7
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_9_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[7..15].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_9
    #[inline(always)]
    pub fn set_battery_sn_char_9(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 274 });
        }
        self.raw.view_bits_mut::<Lsb0>()[7..15].store_le(value);
        Ok(())
    }

    /// Battery_SN_char_10
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_10(&self) -> u8 {
        self.battery_sn_char_10_raw()
    }

    /// Get raw value of Battery_SN_char_10
    ///
    /// - Start bit: 15
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_10_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[15..23].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_10
    #[inline(always)]
    pub fn set_battery_sn_char_10(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 274 });
        }
        self.raw.view_bits_mut::<Lsb0>()[15..23].store_le(value);
        Ok(())
    }

    /// Battery_SN_char_11
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_11(&self) -> u8 {
        self.battery_sn_char_11_raw()
    }

    /// Get raw value of Battery_SN_char_11
    ///
    /// - Start bit: 23
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_11_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[23..31].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_11
    #[inline(always)]
    pub fn set_battery_sn_char_11(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 274 });
        }
        self.raw.view_bits_mut::<Lsb0>()[23..31].store_le(value);
        Ok(())
    }

    /// Battery_SN_char_12
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_12(&self) -> u8 {
        self.battery_sn_char_12_raw()
    }

    /// Get raw value of Battery_SN_char_12
    ///
    /// - Start bit: 31
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_12_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[31..39].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_12
    #[inline(always)]
    pub fn set_battery_sn_char_12(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 274 });
        }
        self.raw.view_bits_mut::<Lsb0>()[31..39].store_le(value);
        Ok(())
    }

    /// Battery_SN_char_13
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_13(&self) -> u8 {
        self.battery_sn_char_13_raw()
    }

    /// Get raw value of Battery_SN_char_13
    ///
    /// - Start bit: 39
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_13_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[39..47].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_13
    #[inline(always)]
    pub fn set_battery_sn_char_13(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 274 });
        }
        self.raw.view_bits_mut::<Lsb0>()[39..47].store_le(value);
        Ok(())
    }

    /// Battery_SN_char_14
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_14(&self) -> u8 {
        self.battery_sn_char_14_raw()
    }

    /// Get raw value of Battery_SN_char_14
    ///
    /// - Start bit: 47
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_14_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[47..55].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_14
    #[inline(always)]
    pub fn set_battery_sn_char_14(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 274 });
        }
        self.raw.view_bits_mut::<Lsb0>()[47..55].store_le(value);
        Ok(())
    }

    /// Battery_SN_char_15
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_15(&self) -> u8 {
        self.battery_sn_char_15_raw()
    }

    /// Get raw value of Battery_SN_char_15
    ///
    /// - Start bit: 55
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_15_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[55..63].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_15
    #[inline(always)]
    pub fn set_battery_sn_char_15(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 274 });
        }
        self.raw.view_bits_mut::<Lsb0>()[55..63].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery21 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery21 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery21")
                .field("battery_sn_char_8", &self.battery_sn_char_8())
                .field("battery_sn_char_9", &self.battery_sn_char_9())
                .field("battery_sn_char_10", &self.battery_sn_char_10())
                .field("battery_sn_char_11", &self.battery_sn_char_11())
                .field("battery_sn_char_12", &self.battery_sn_char_12())
                .field("battery_sn_char_13", &self.battery_sn_char_13())
                .field("battery_sn_char_14", &self.battery_sn_char_14())
                .field("battery_sn_char_15", &self.battery_sn_char_15())
                .finish()
        } else {
            f.debug_tuple("SpBattery21").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery21 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let battery_sn_char_8 = u.int_in_range(0..=0)?;
        let battery_sn_char_9 = u.int_in_range(0..=0)?;
        let battery_sn_char_10 = u.int_in_range(0..=0)?;
        let battery_sn_char_11 = u.int_in_range(0..=0)?;
        let battery_sn_char_12 = u.int_in_range(0..=0)?;
        let battery_sn_char_13 = u.int_in_range(0..=0)?;
        let battery_sn_char_14 = u.int_in_range(0..=0)?;
        let battery_sn_char_15 = u.int_in_range(0..=0)?;
        SpBattery21::new(
            battery_sn_char_8,
            battery_sn_char_9,
            battery_sn_char_10,
            battery_sn_char_11,
            battery_sn_char_12,
            battery_sn_char_13,
            battery_sn_char_14,
            battery_sn_char_15,
        )
        .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// SP_BATTERY_22
///
/// - ID: 275 (0x113)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct SpBattery22 {
    raw: [u8; 8],
}

impl SpBattery22 {
    pub const MESSAGE_ID: u32 = 275;

    pub const BATTERY_SN_CHAR_16_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_16_MAX: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_17_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_17_MAX: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_18_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_18_MAX: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_19_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_19_MAX: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_20_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_20_MAX: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_21_MIN: u8 = 0_u8;
    pub const BATTERY_SN_CHAR_21_MAX: u8 = 0_u8;

    /// Construct new SP_BATTERY_22 from values
    pub fn new(
        battery_sn_char_16: u8,
        battery_sn_char_17: u8,
        battery_sn_char_18: u8,
        battery_sn_char_19: u8,
        battery_sn_char_20: u8,
        battery_sn_char_21: u8,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0u8; 8] };
        res.set_battery_sn_char_16(battery_sn_char_16)?;
        res.set_battery_sn_char_17(battery_sn_char_17)?;
        res.set_battery_sn_char_18(battery_sn_char_18)?;
        res.set_battery_sn_char_19(battery_sn_char_19)?;
        res.set_battery_sn_char_20(battery_sn_char_20)?;
        res.set_battery_sn_char_21(battery_sn_char_21)?;
        Ok(res)
    }

    /// Access message payload raw value
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// Battery_SN_char_16
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_16(&self) -> u8 {
        self.battery_sn_char_16_raw()
    }

    /// Get raw value of Battery_SN_char_16
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_16_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[0..8].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_16
    #[inline(always)]
    pub fn set_battery_sn_char_16(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 275 });
        }
        self.raw.view_bits_mut::<Lsb0>()[0..8].store_le(value);
        Ok(())
    }

    /// Battery_SN_char_17
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_17(&self) -> u8 {
        self.battery_sn_char_17_raw()
    }

    /// Get raw value of Battery_SN_char_17
    ///
    /// - Start bit: 7
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_17_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[7..15].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_17
    #[inline(always)]
    pub fn set_battery_sn_char_17(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 275 });
        }
        self.raw.view_bits_mut::<Lsb0>()[7..15].store_le(value);
        Ok(())
    }

    /// Battery_SN_char_18
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_18(&self) -> u8 {
        self.battery_sn_char_18_raw()
    }

    /// Get raw value of Battery_SN_char_18
    ///
    /// - Start bit: 15
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_18_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[15..23].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_18
    #[inline(always)]
    pub fn set_battery_sn_char_18(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 275 });
        }
        self.raw.view_bits_mut::<Lsb0>()[15..23].store_le(value);
        Ok(())
    }

    /// Battery_SN_char_19
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_19(&self) -> u8 {
        self.battery_sn_char_19_raw()
    }

    /// Get raw value of Battery_SN_char_19
    ///
    /// - Start bit: 23
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_19_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[23..31].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_19
    #[inline(always)]
    pub fn set_battery_sn_char_19(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 275 });
        }
        self.raw.view_bits_mut::<Lsb0>()[23..31].store_le(value);
        Ok(())
    }

    /// Battery_SN_char_20
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_20(&self) -> u8 {
        self.battery_sn_char_20_raw()
    }

    /// Get raw value of Battery_SN_char_20
    ///
    /// - Start bit: 31
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_20_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[31..39].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_20
    #[inline(always)]
    pub fn set_battery_sn_char_20(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 275 });
        }
        self.raw.view_bits_mut::<Lsb0>()[31..39].store_le(value);
        Ok(())
    }

    /// Battery_SN_char_21
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: ""
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn battery_sn_char_21(&self) -> u8 {
        self.battery_sn_char_21_raw()
    }

    /// Get raw value of Battery_SN_char_21
    ///
    /// - Start bit: 39
    /// - Signal size: 8 bits
    /// - Factor: 1
    /// - Offset: 0
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_sn_char_21_raw(&self) -> u8 {
        let signal = self.raw.view_bits::<Lsb0>()[39..47].load_le::<u8>();

        signal
    }

    /// Set value of Battery_SN_char_21
    #[inline(always)]
    pub fn set_battery_sn_char_21(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checked")]
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange { message_id: 275 });
        }
        self.raw.view_bits_mut::<Lsb0>()[39..47].store_le(value);
        Ok(())
    }
}

impl core::convert::TryFrom<&[u8]> for SpBattery22 {
    type Error = CanError;

    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}

#[cfg(feature = "debug")]
impl core::fmt::Debug for SpBattery22 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SpBattery22")
                .field("battery_sn_char_16", &self.battery_sn_char_16())
                .field("battery_sn_char_17", &self.battery_sn_char_17())
                .field("battery_sn_char_18", &self.battery_sn_char_18())
                .field("battery_sn_char_19", &self.battery_sn_char_19())
                .field("battery_sn_char_20", &self.battery_sn_char_20())
                .field("battery_sn_char_21", &self.battery_sn_char_21())
                .finish()
        } else {
            f.debug_tuple("SpBattery22").field(&self.raw).finish()
        }
    }
}

#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SpBattery22 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        let battery_sn_char_16 = u.int_in_range(0..=0)?;
        let battery_sn_char_17 = u.int_in_range(0..=0)?;
        let battery_sn_char_18 = u.int_in_range(0..=0)?;
        let battery_sn_char_19 = u.int_in_range(0..=0)?;
        let battery_sn_char_20 = u.int_in_range(0..=0)?;
        let battery_sn_char_21 = u.int_in_range(0..=0)?;
        SpBattery22::new(
            battery_sn_char_16,
            battery_sn_char_17,
            battery_sn_char_18,
            battery_sn_char_19,
            battery_sn_char_20,
            battery_sn_char_21,
        )
        .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

/// This is just to make testing easier
#[allow(dead_code)]
fn main() {}

#[derive(Clone, Copy, PartialEq)]
#[cfg_attr(any(feature = "debug", feature = "std"), derive(Debug))]
pub enum CanError {
    UnknownMessageId(u32),
    /// Signal parameter is not within the range
    /// defined in the dbc
    ParameterOutOfRange {
        /// dbc message id
        message_id: u32,
    },
    InvalidPayloadSize,
    /// Multiplexor value not defined in the dbc
    InvalidMultiplexor {
        /// dbc message id
        message_id: u32,
        /// Multiplexor value not defined in the dbc
        multiplexor: u16,
    },
}

#[cfg(feature = "std")]
use std::error::Error;
#[cfg(feature = "std")]
use std::fmt;

#[cfg(feature = "std")]
impl fmt::Display for CanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[cfg(feature = "std")]
impl Error for CanError {}
#[cfg(feature = "arb")]
trait UnstructuredFloatExt {
    fn float_in_range(&mut self, range: core::ops::RangeInclusive<f32>) -> arbitrary::Result<f32>;
}

#[cfg(feature = "arb")]
impl UnstructuredFloatExt for arbitrary::Unstructured<'_> {
    fn float_in_range(&mut self, range: core::ops::RangeInclusive<f32>) -> arbitrary::Result<f32> {
        let min = range.start();
        let max = range.end();
        let steps = u32::MAX;
        let factor = (max - min) / (steps as f32);
        let random_int: u32 = self.int_in_range(0..=steps)?;
        let random = min + factor * (random_int as f32);
        Ok(random)
    }
}
