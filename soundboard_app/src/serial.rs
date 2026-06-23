use std::time::Duration;
use serialport::{available_ports, SerialPort};
pub struct SharedState {
    pub buttons: u8,
    pub encoders: [i32; 2],
}


pub struct SensorState {
    pub buttons: u8,
    pub enc1_delta: i8,
    pub enc2_delta: i8,
}

const SYNC_BYTE: u8 = 0xAA;

pub struct SerialCommunicator {
    serial: Box<dyn SerialPort>,
}

impl SerialCommunicator {
    pub fn new() -> Self {
        let port_name = available_ports().unwrap()[0].port_name.clone();
        let serial = serialport::new(&port_name, 9600)
            .timeout(Duration::from_millis(200))
            .open()
            .expect("Failed to open port");

        SerialCommunicator { serial }
        
    }

    pub fn read_packet(self: &mut Self) -> Option<SensorState> {
        let mut byte = [0u8; 1];
        let serial = &mut self.serial;

        loop {
            serial.read_exact(&mut byte).ok()?;
            if byte[0] == SYNC_BYTE {
                break;
            }
        }

        let mut payload = [0u8; 3];
        serial.read_exact(&mut payload).ok()?;

        Some(SensorState {
            buttons: payload[0],
            enc1_delta: payload[1] as i8,
            enc2_delta: payload[2] as i8,
        })
    }
}
