use rodio::{Decoder, Player, MixerDeviceSink};
use std::fs::File;
use std::io::BufReader;

pub struct MyPlayer {
    stream_handle: MixerDeviceSink,
    pub files: Vec<String>,
}

impl MyPlayer {
    pub fn new() -> Self {
        let stream = rodio::DeviceSinkBuilder::open_default_sink()
            .expect("open default audio stream");
        Self { stream_handle: stream, files: Vec::new() }
    }

    pub fn add_file(&mut self, path: &str) {
        self.files.push(path.to_string());
    }

    pub fn get_file(&mut self, index: usize) -> Option<&str> {
        if index > self.files.len() {
            return None;
        }
        Some(self.files[index].as_str())
    }

    pub fn play_sound(&self, index: usize) {
        let file = BufReader::new(File::open(&self.files[index]).unwrap());
        let source = Decoder::new(file).unwrap();
        let player = Player::connect_new(&self.stream_handle.mixer());
        player.append(source);
        player.detach();
    }
}