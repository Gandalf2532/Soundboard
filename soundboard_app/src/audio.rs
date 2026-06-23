use rodio::{Decoder, Player, MixerDeviceSink}; 
use std::fs::File; 
use std::io::BufReader;

pub struct MyPlayer {
    stream_handle: MixerDeviceSink,
    pub files: Vec<String>,
    pub player: Player,
}

impl MyPlayer {
    pub fn new() -> Self {
        let stream = rodio::DeviceSinkBuilder::open_default_sink()
            .expect("open default audio stream");

        let player = Player::connect_new(stream.mixer());

        Self {
            stream_handle: stream,
            files: Vec::new(),
            player,
        }
    }

    pub fn add_file(&mut self, path: impl Into<String>) {
        self.files.push(path.into());
    }

    pub fn get_file(&self, index: usize) -> Option<&str> {
        self.files.get(index).map(String::as_str)
    }

    pub fn play_sound(
        &self,
        index: usize,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let path = self.files.get(index).ok_or("Invalid index")?;

        let file = BufReader::new(File::open(path)?);
        let source = Decoder::new(file)?;

        self.player.append(source);

        Ok(())
    }
}