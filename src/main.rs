mod parser;
mod types;

use clap::Parser;

use crate::{
    parser::parse_song,
    types::{Arguments, ButtonType}
};

use std::time::Duration;
use enigo::{Enigo, Keyboard, Settings, Key};

fn release_all_keys(enigo: &mut Enigo) {
    let _ = enigo.key(Key::Shift, enigo::Direction::Release);
    let _ = enigo.key(Key::Alt, enigo::Direction::Release);
    let _ = enigo.key(Key::Control, enigo::Direction::Release);
}

fn main() -> anyhow::Result<()> {
    let mut enigo = Enigo::new(&Settings::default())?;
    let args = Arguments::parse();
    let song = parse_song(args)?;
    std::thread::sleep(Duration::from_secs(2));
    
    for button in song.data {
        println!("{:?}", button);
        match button {
            ButtonType::Single(btn) => {
                if btn.needs_shift {
                    if enigo.key(Key::Shift, enigo::Direction::Press).is_err() {
                        release_all_keys(&mut enigo);
                        continue;
                    }
                    if enigo.key(btn.key, enigo::Direction::Click).is_err() {
                        release_all_keys(&mut enigo);
                        continue;
                    }
                    std::thread::sleep(Duration::from_millis(30));
                    if enigo.key(Key::Shift, enigo::Direction::Release).is_err() {
                        release_all_keys(&mut enigo);
                        continue;
                    }
                } else {
                    if enigo.key(btn.key, enigo::Direction::Press).is_err() {
                        release_all_keys(&mut enigo);
                        continue;
                    }
                    std::thread::sleep(Duration::from_millis(30));
                    if enigo.key(btn.key, enigo::Direction::Release).is_err() {
                        release_all_keys(&mut enigo);
                        continue;
                    }
                }
                let note_duration = 60000 / song.temp / 4;
                std::thread::sleep(Duration::from_millis(note_duration));
            }
            ButtonType::Multiple(btns) => {
                let needs_shift = btns.iter().any(|k| k.needs_shift);
                let mut shift_pressed = false;
                
                if needs_shift {
                    if enigo.key(Key::Shift, enigo::Direction::Press).is_err() {
                        release_all_keys(&mut enigo);
                        continue;
                    }
                    shift_pressed = true;
                }
                
                let mut all_pressed = true;
                for btn in &btns {
                    if enigo.key(btn.key, enigo::Direction::Press).is_err() {
                        all_pressed = false;
                        break;
                    }
                }
                
                if !all_pressed {
                    for btn in &btns {
                        let _ = enigo.key(btn.key, enigo::Direction::Release);
                    }
                    if shift_pressed {
                        let _ = enigo.key(Key::Shift, enigo::Direction::Release);
                    }
                    release_all_keys(&mut enigo);
                    continue;
                }
                
                std::thread::sleep(Duration::from_millis(30));
                
                for btn in &btns {
                    let _ = enigo.key(btn.key, enigo::Direction::Release);
                }
                
                if shift_pressed {
                    let _ = enigo.key(Key::Shift, enigo::Direction::Release);
                }
                
                let note_duration = 60000 / song.temp / 4;
                std::thread::sleep(Duration::from_millis(note_duration));
            }
            ButtonType::Pause(count) => {
                let pause_duration = (60000 / song.temp / 4) * count;
                std::thread::sleep(Duration::from_millis(pause_duration));
            }
        }
    }
    
    release_all_keys(&mut enigo);
    Ok(())
}
