use std::fs::File;
use std::io::{BufReader, stdin};
use rodio::{Decoder, Player};

fn play_sound(stream_handle: &rodio::stream::MixerDeviceSink, path: &str) {
    let file = BufReader::new(File::open(path).unwrap());
    let source = Decoder::new(file).unwrap();
    let player = Player::connect_new(&stream_handle.mixer());
    player.append(source);
    player.detach(); // läuft im Hintergrund, blockiert nichts
}

fn main() {
    // Stream wird EINMAL geöffnet und lebt, solange main() läuft
    let stream_handle = rodio::DeviceSinkBuilder::open_default_sink()
        .expect("open default audio stream");

    println!("Drück Enter um den Laugh Track abzuspielen, 'q' um zu beenden.");

    loop {
        let mut input = String::new();
        stdin().read_line(&mut input).unwrap();

        match input.trim() {
            "q" => break,
            "l" => play_sound(&stream_handle, "laugh.wav"),
            "f" => play_sound(&stream_handle, "beep.wav"),
            _ => println!("\n")
        }
    }
}