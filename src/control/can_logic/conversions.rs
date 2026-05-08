//! Conversions between generated CAN types and characteristics.

use elevate_characteristics_roam::{
    BatteryCharge, BatteryDetails, BatteryHealth, BatteryMeta, BatterySocTemp, ControllerStatus,
    ControllerToDisplay, ScreenStats,
};

use super::messages;

impl From<messages::ScreenStats> for ScreenStats {
    fn from(m: messages::ScreenStats) -> Self {
        ScreenStats {
            odometer: m.odometer(),
            tripmeter: m.tripmeter(),
            speed_display: m.speed_display(),
        }
    }
}

impl From<messages::CtrlDisp> for ControllerToDisplay {
    fn from(m: messages::CtrlDisp) -> Self {
        ControllerToDisplay {
            moto_error: m.moto_error(),
            hall_error: m.hall_error(),
            throttle_error: m.throttle_error(),
            controller_error: m.controller_error(),
            brake_error: m.brake_error(),
            lamehome: m.lamehome(),
            lockmoto_mark: m.lock_moto_mark(),
            brake_mark: m.brake_mark(),
            cruise_mark: m.cruise_mark(),
            side_brake_mark: m.side_brake_mark(),
            prnd: m.prnd(),
            gears: m.gears() as u8,
            rpm: m.rpm(),
            battery_voltage: m.battery_voltage(),
            battery_current: m.battery_current(),
        }
    }
}

impl From<messages::ControllerStatus> for ControllerStatus {
    fn from(m: messages::ControllerStatus) -> Self {
        ControllerStatus {
            controller_temperature: m.controller_temperature(),
            motor_temperature: m.motor_temperature(),
            analog_switch_status: m.analog_switch_status(),
            throttle_signal: m.throttle_signal(),
            over_current: m.over_current(),
            over_voltage: m.over_voltage(),
            under_voltage: m.under_voltage(),
            controller_overtemp: m.controller_overtemp(),
            motor_overtemp: m.motor_overtemp(),
        }
    }
}

impl From<messages::SpBattery1> for BatteryCharge {
    fn from(m: messages::SpBattery1) -> Self {
        BatteryCharge {
            voltage: m.sp_pack_voltage(),
            current: m.sp_pack_current(),
            remaining_capacity: m.sp_remaining_capacity(),
        }
    }
}

impl From<messages::SpBattery2> for BatteryHealth {
    fn from(m: messages::SpBattery2) -> Self {
        BatteryHealth {
            full_capacity: m.sp_full_capacity(),
            cycle_count: m.sp_cycle_count(),
            rsoc: m.sp_rsoc(),
        }
    }
}

impl From<messages::SpBattery3> for BatteryDetails {
    fn from(m: messages::SpBattery3) -> Self {
        let balances = [
            m.sp_cell1_balance(),
            m.sp_cell2_balance(),
            m.sp_cell3_balance(),
            m.sp_cell4_balance(),
            m.sp_cell5_balance(),
            m.sp_cell6_balance(),
            m.sp_cell7_balance(),
            m.sp_cell8_balance(),
            m.sp_cell9_balance(),
            m.sp_cell10_balance(),
            m.sp_cell11_balance(),
            m.sp_cell12_balance(),
            m.sp_cell13_balance(),
            m.sp_cell14_balance(),
            m.sp_cell15_balance(),
            m.sp_cell16_balance(),
            m.sp_cell17_balance(),
            m.sp_cell18_balance(),
            m.sp_cell19_balance(),
            m.sp_cell20_balance(),
            m.sp_cell21_balance(),
            m.sp_cell22_balance(),
            m.sp_cell23_balance(),
            m.sp_cell24_balance(),
            m.sp_cell25_balance(),
            m.sp_cell26_balance(),
            m.sp_cell27_balance(),
            m.sp_cell28_balance(),
            m.sp_cell29_balance(),
            m.sp_cell30_balance(),
            m.sp_cell31_balance(),
            m.sp_cell32_balance(),
        ];

        BatteryDetails {
            cell_balances: balances.into_iter().collect(),
            single_ovp: m.sp_single_ovp(),
            single_uvp: m.sp_single_uvp(),
            group_ovp: m.sp_group_ovp(),
            group_uvp: m.sp_group_uvp(),
            charge_otp: m.sp_charge_otp(),
            charge_utp: m.sp_charge_utp(),
            discharge_otp: m.sp_discharge_otp(),
            discharge_utp: m.sp_discharge_utp(),
            charge_ocp: m.sp_charge_ocp(),
            discharge_ocp: m.sp_discharge_ocp(),
            short_p: m.sp_short_p(),
            prot_ic_error: m.sp_prot_ic_error(),
            software_lock_mos: m.sp_software_lock_mos(),
        }
    }
}

impl From<messages::SpBattery4> for BatteryMeta {
    fn from(m: messages::SpBattery4) -> Self {
        BatteryMeta {
            mos_tube_status: m.sp_mos_tube_status(),
            production_date: m.sp_production_date(),
            sw_version: m.sp_sw_version(),
        }
    }
}

impl From<messages::SpBattery18> for BatterySocTemp {
    fn from(m: messages::SpBattery18) -> Self {
        BatterySocTemp {
            low_cell_voltage: m.sp_low_cell_voltage(),
            high_cell_voltage: m.sp_high_cell_voltage(),
            soc: m.sp_pack_soc(),
            high_temp: m.sp_pack_high_temp(),
            low_temp: m.sp_pack_low_temp(),
        }
    }
}
