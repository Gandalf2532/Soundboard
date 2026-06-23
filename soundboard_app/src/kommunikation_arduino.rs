use core::panic;
use std::io::{Read, Write};
use std::time::Duration;
use serialport::{available_ports, SerialPort};

const SYNC_BYTE: u8 = 0xAA;

struct SensorState {
    buttons: u8,
    enc1_delta: i8,
    enc2_delta: i8,
}

fn read_packet(serial: &mut Box<dyn SerialPort>) -> Option<SensorState> {
    let mut byte = [0u8; 1];

    // Auf Sync-Byte synchronisieren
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

fn main() {
    let port_name = available_ports().unwrap()[0].port_name.clone();
    let mut serial = serialport::new(&port_name, 9600)
        .timeout(Duration::from_millis(200))
        .open()
        .expect("Failed to open port");

    std::thread::sleep(Duration::from_secs(2)); // Arduino-Reset abwarten

    let mut last: SensorState = SensorState { buttons: (0), enc1_delta: (0), enc2_delta: (0) };
    let mut encoders: [i32;2] = [0, 0];
    loop {
        if let Some(state) = read_packet(&mut serial) {
            for i in 0..4 {
                if (state.buttons & (1 << i) != 0) && (!last.buttons & (1 << i) != 0){
                    println!("{}",i);
                }
            }
            if state.enc1_delta != 0 {
                encoders[0] += state.enc1_delta as i32;
                println!("Encoder 1: {}; {}", state.enc1_delta, encoders[0]);
            }
            if state.enc2_delta != 0 {
                encoders[1] += state.enc2_delta as i32;
                println!("Encoder 2: {}; {}", state.enc2_delta, encoders[1]);
            }
            last = state;
        }
    }
}