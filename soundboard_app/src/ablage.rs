fn display_clear(serial: &mut Box<dyn SerialPort>) -> std::io::Result<()> {
    serial.write_all(&[0x01])
}

fn display_set_cursor(serial: &mut Box<dyn SerialPort>, col: u8, row: u8) -> std::io::Result<()> {
    serial.write_all(&[0x02, col, row])
}

fn display_write_text(serial: &mut Box<dyn SerialPort>, text: &str) -> std::io::Result<()> {
    let bytes = text.as_bytes();
    let len = bytes.len().min(255) as u8;
    serial.write_all(&[0x03, len])?;
    serial.write_all(&bytes[..len as usize])
}

fn main() {
    display_clear(&mut serial).ok();
    display_set_cursor(&mut serial, 0, 0).ok();
    display_write_text(&mut serial, "Hallo Flo!").ok();
}