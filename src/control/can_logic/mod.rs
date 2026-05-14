pub mod conversions;
pub mod messages;

use self::messages::Messages;
use crate::application_data::SharedVehicleState;
use bsp::can::CanFrame;
use core::str::from_utf8;
use elevate_characteristics_roam::BatterySerial;

pub fn handle_frame(frame: &CanFrame, state: &mut SharedVehicleState) -> Option<CanFrame> {
    let Ok(message) = Messages::from_can_message(frame.id, &frame.data[..frame.dlc]) else {
        return None;
    };

    let mut response_frame = None;

    match message {
        Messages::ScreenStats(m) => {
            state.screen_stats = Some(m.into());
        }
        Messages::CtrlDisp(m) => {
            state.ctrl_disp = Some(m.into());
        }
        Messages::ControllerStatus(m) => {
            state.controller_status = Some(m.into());
        }
        Messages::SpBattery1(m) => {
            state.battery_charge = Some(m.into());
        }
        Messages::SpBattery2(m) => {
            // from the raw message, pick byte 4 and byte 5 (0 indexed) and convert to u16 (big endian), cast to u8 and encode to frame ID extended 0x10261051 with payload [0,0,0,0,u8soc,0,0,0]
            let bytes = m.raw();
            if bytes.len() > 5 {
                let soc_u16 = u16::from_be_bytes([bytes[4], bytes[5]]);
                let soc_u8 = soc_u16 as u8;
                let payload = [0, 0, 0, 0, soc_u8, 0, 0, 0];
                response_frame = Some(CanFrame {
                    id: 0x10261051,
                    is_extended: true,
                    is_remote: false,
                    data: payload,
                    dlc: 8,
                });
            }
            state.battery_health = Some(m.into());
        }
        Messages::SpBattery3(m) => {
            state.battery_details = Some(m.into());
        }
        Messages::SpBattery4(m) => {
            state.battery_meta = Some(m.into());
        }
        Messages::SpBattery5(_) => {}
        Messages::SpBattery6(m) => {
            insert_ntcs(state, 1, m.sp_ntc_1());
            insert_ntcs(state, 2, m.sp_ntc_2());
            insert_ntcs(state, 3, m.sp_ntc_3());
        }
        Messages::SpBattery7(m) => {
            insert_ntcs(state, 4, m.sp_ntc_4());
            insert_ntcs(state, 5, m.sp_ntc_5());
            insert_ntcs(state, 6, m.sp_ntc_6());
        }
        Messages::SpBattery8(m) => {
            insert_cell_volts(state, 1, m.sp_cell1_v());
            insert_cell_volts(state, 2, m.sp_cell2_v());
            insert_cell_volts(state, 3, m.sp_cell3_v());
        }
        Messages::SpBattery9(m) => {
            insert_cell_volts(state, 4, m.sp_cell4_v());
            insert_cell_volts(state, 5, m.sp_cell5_v());
            insert_cell_volts(state, 6, m.sp_cell6_v());
        }
        Messages::SpBattery10(m) => {
            insert_cell_volts(state, 7, m.sp_cell_7_v());
            insert_cell_volts(state, 8, m.sp_cell_8_v());
            insert_cell_volts(state, 9, m.sp_cell_9_v());
        }
        Messages::SpBattery11(m) => {
            insert_cell_volts(state, 10, m.sp_cell_10_v());
            insert_cell_volts(state, 11, m.sp_cell_11_v());
            insert_cell_volts(state, 12, m.sp_cell_12_v());
        }
        Messages::SpBattery12(m) => {
            insert_cell_volts(state, 13, m.sp_cell13_v());
            insert_cell_volts(state, 14, m.sp_cell14_v());
            insert_cell_volts(state, 15, m.sp_cell15_v());
        }
        Messages::SpBattery13(m) => {
            insert_cell_volts(state, 16, m.sp_cell16_v());
            insert_cell_volts(state, 17, m.sp_cell17_v());
            insert_cell_volts(state, 18, m.sp_cell18_v());
        }
        Messages::SpBattery14(m) => {
            insert_cell_volts(state, 19, m.sp_cell19_v());
            insert_cell_volts(state, 20, m.sp_cell20_v());
            insert_cell_volts(state, 21, m.sp_cell21_v());
        }
        Messages::SpBattery15(m) => {
            insert_cell_volts(state, 22, m.sp_cell22_v());
            insert_cell_volts(state, 23, m.sp_cell23_v());
            insert_cell_volts(state, 24, m.sp_cell24_v());
        }
        Messages::SpBattery16(m) => {
            insert_cell_volts(state, 25, m.sp_cell25_v());
            insert_cell_volts(state, 26, m.sp_cell26_v());
            insert_cell_volts(state, 27, m.sp_cell27_v());
        }
        Messages::SpBattery17(m) => {
            insert_cell_volts(state, 28, m.sp_cell28_v());
            insert_cell_volts(state, 29, m.sp_cell29_v());
            insert_cell_volts(state, 30, m.sp_cell30_v());
        }
        Messages::VectorIndependentSigMsg(_) => {}
        Messages::QsControllerScreen(_) => {}
        Messages::SpBattery18(m) => {
            state.battery_soc_temp = Some(m.into());
        }
        Messages::SpBattery19(_) => {}
        Messages::SpBattery20(m) => {
            let bytes = m.raw();
            if bytes.len() > 1 {
                let len = core::cmp::min(bytes.len() - 1, 7);
                state.battery_serial_buf[0..len].copy_from_slice(&bytes[1..1 + len]);
            }
        }
        Messages::SpBattery21(m) => {
            let bytes = m.raw();
            let len = core::cmp::min(bytes.len(), 8);
            state.battery_serial_buf[7..7 + len].copy_from_slice(&bytes[..len]);
        }
        Messages::SpBattery22(m) => {
            let bytes = m.raw();
            let len = core::cmp::min(bytes.len(), 6);
            state.battery_serial_buf[15..15 + len].copy_from_slice(&bytes[..len]);
            if let Ok(string) = from_utf8(&state.battery_serial_buf) {
                state.battery_serial = Some(BatterySerial {
                    serial: string.into(),
                });
            }
        }
    }

    response_frame
}

fn insert_ntcs(state: &mut SharedVehicleState, id: u16, ntc: f32) {
    if state.battery_ntc.is_none() {
        state.battery_ntc = Some(elevate_characteristics_roam::BatteryNtc {
            ntcs: Default::default(),
        });
    }
    if let Some(ref mut n) = state.battery_ntc {
        let _ = n.ntcs.insert(id, ntc);
    }
}

fn insert_cell_volts(state: &mut SharedVehicleState, id: u16, voltage: f32) {
    if state.battery_cell_volts.is_none() {
        state.battery_cell_volts = Some(elevate_characteristics_roam::BatteryCellVolts {
            cells: Default::default(),
        });
    }
    if let Some(ref mut c) = state.battery_cell_volts {
        let _ = c.cells.insert(id, voltage);
    }
}
