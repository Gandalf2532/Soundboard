use eframe::egui::{self};
use std::thread;
mod serial;
use serial::{SerialCommunicator, SharedState};
mod audio;
use audio::MyPlayer;
use std::fs;
use std::sync::{Arc, Mutex};

#[allow(unused)]
struct MyApp {
    state: Arc<Mutex<SharedState>>,
    player: Arc<Mutex<MyPlayer>>,
}

fn main() {
    let native_options = eframe::NativeOptions::default();
    (eframe::run_native(
        "My egui App", 
        native_options, 
        Box::new(
            |cc| Ok(Box::new(MyApp::new(cc)
        ))))
    ).expect("Problem!");
}

impl MyApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut player = MyPlayer::new();
        let paths = fs::read_dir("./src/sounds").unwrap();
        for path in paths {
            player.add_file(path.unwrap().path().to_str().unwrap());
        }
        let player = Arc::new(Mutex::new(player));

        let ctx = cc.egui_ctx.clone();
        
        let state = Arc::new(Mutex::new(SharedState {
            buttons: 0,
            encoders: [50, 50],
        }));
        
        let state_thread = Arc::clone(&state); // Klon für den Thread
        let player_thread = Arc::clone(&player);

        thread::spawn(move || {
            let mut last_buttons = 0u8;
            let mut arduino = SerialCommunicator::new();
            loop {
                if let Some(s) = arduino.read_packet() {
                    for i in 0..4 {
                        if (s.buttons & (1 << i) != 0) && (last_buttons & (1 << i) == 0) {
                            println!("Button {}", i);
                            let pl = player_thread.lock().unwrap();
                            buttoncalls(i, &*pl);
                        }
                    }
                    let mut shared = state_thread.lock().unwrap();
                    shared.encoders[0] -= s.enc1_delta as i32;
                    shared.encoders[1] -= s.enc2_delta as i32;
                    shared.buttons = s.buttons;
                    last_buttons = s.buttons;

                    ctx.request_repaint();
                }
            }
        });

        Self { state, player }
    }
}

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let (mut encoders, _buttons) = {
            let state = self.state.lock().unwrap();
            (state.encoders, state.buttons)
        };

        egui::CentralPanel::default().show_inside(ui, |ui| {
            show_encoders(ui, &mut encoders);
            show_buttons(ui, 3, &*self.player.lock().unwrap());
        });

        self.state.lock().unwrap().encoders = encoders;
    }
}



fn show_encoders(ui: &mut egui::Ui, values: &mut [i32;2]) {
    egui::Frame::new()
        .fill(egui::Color32::from_rgb(30, 30, 30))
        .inner_margin(8.0)
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.add(egui::Slider::new(&mut values[0], 0..=100));
                ui.add(egui::Slider::new(&mut values[1], 0..=100));
            });
        });
}

fn show_buttons(ui: &mut egui::Ui, count: usize, player: &MyPlayer) {
    let file_names = player.files.clone();
    egui::Frame::new()
        .fill(egui::Color32::from_rgb(30, 30, 30))
        .show(ui, |ui| {
            let total_width = ui.available_width();
            let gap = total_width / ((count+1) * 2 + 1) as f32;

            ui.spacing_mut().item_spacing.x = 0.0;

            ui.horizontal_centered(|ui| {
                ui.add_space(gap);
                for i in 0..count {
                    ui.vertical(|ui| {
                        ui.set_width(gap); // jede Column gleich breit
                        ui.label(format!("{}", file_names[i]));
                        if ui.button(format!("Button {}", i + 1)).clicked() {
                            buttoncalls((i) as u8, player);
                        }
                    });
                    ui.add_space(gap);
                }
                ui.vertical(|ui | {
                    if ui.button("Stopp").clicked() {
                        player.player.stop();
                    }
                })
            });
        });
}

fn buttoncalls(button: u8, player: &MyPlayer) {
    match button {
        0 => { let _ = player.play_sound(0); },
        1 => { let _ = player.play_sound(1); },
        2 => { let _ = player.play_sound(2); },
        3 => { player.player.stop(); },
        _ => {},
    }
}