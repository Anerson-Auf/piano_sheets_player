mod parser;
mod types;

use clap::Parser;

use crate::{
    parser::parse_song,
    types::Arguments
};

use std::time::{Duration, Instant};
use enigo::{Enigo, Keyboard, Settings, Key};
use device_query::{DeviceQuery, DeviceState, Keycode};

fn release_all_keys(enigo: &mut Enigo) {
    let _ = enigo.key(Key::Shift, enigo::Direction::Release);
    let _ = enigo.key(Key::Alt, enigo::Direction::Release);
    let _ = enigo.key(Key::Control, enigo::Direction::Release);
}

fn main() -> anyhow::Result<()> {
    let mut enigo = Enigo::new(&Settings::default())?;
    let args = Arguments::parse();
    let song = parse_song(args)?;
    
    println!("Loaded {} events, tempo: {} BPM", song.events.len(), song.tempo_bpm);
    println!("Press ESC to stop playback");
    println!("\nFirst 20 events (for debugging):");
    println!("Format: Event# | MIDI Note | Note Name | Key | Shift | Time(ms)");
    println!("---------------------------------------------------------------");
    let note_names = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    for (i, event) in song.events.iter().take(20).enumerate() {
        let midi_note = event.midi_note;
        let octave = midi_note / 12;
        let note_name = note_names[(midi_note % 12) as usize];
        let note_full_name = format!("{}{}", note_name, octave);
        if let Key::Unicode(ch) = event.key.key {
            println!("  {:2} | {:3} ({:4}) | key='{}' shift={:5} | {:6}ms", 
                i, midi_note, note_full_name, ch, event.key.needs_shift, event.start_time_ms);
        }
    }
    
    std::thread::sleep(Duration::from_secs(2));
    
    let device_state = DeviceState::new();
    let start_time = Instant::now();
    let mut active_notes: Vec<(Key, u64, bool)> = Vec::new();
    let mut shift_pressed = false;
    let mut shift_release_time = 0u64;
    let mut event_idx = 0;
    let mut should_stop = false;
    
    loop {
        let keys = device_state.get_keys();
        if keys.contains(&Keycode::Escape) {
            println!("\nEmergency stop! Releasing all keys...");
            should_stop = true;
        }
        
        if should_stop {
            break;
        }
        
        let elapsed_ms = start_time.elapsed().as_millis() as u64;
        
        while event_idx < song.events.len() && song.events[event_idx].start_time_ms <= elapsed_ms {
            let event = &song.events[event_idx];
            let key = event.key.key;
            let needs_shift = event.key.needs_shift;
            let release_time = event.start_time_ms + event.duration_ms;
            
            if needs_shift && !shift_pressed {
                if enigo.key(Key::Shift, enigo::Direction::Press).is_ok() {
                    shift_pressed = true;
                    shift_release_time = release_time;
                    std::thread::sleep(Duration::from_millis(5));
                }
            } else if needs_shift && shift_release_time < release_time {
                shift_release_time = release_time;
            }
            
            let key_already_pressed = active_notes.iter().any(|(k, _, _)| *k == key);
            
            if key_already_pressed {
                let _ = enigo.key(key, enigo::Direction::Release);
                std::thread::sleep(Duration::from_millis(2));
                active_notes.retain(|(k, _, _)| *k != key);
            }
            
            if enigo.key(key, enigo::Direction::Press).is_ok() {
                active_notes.push((key, release_time, needs_shift));
            }
            
            event_idx += 1;
        }
        
        active_notes.retain(|(key, release_time, _)| {
            if elapsed_ms >= *release_time {
                let _ = enigo.key(*key, enigo::Direction::Release);
                false
            } else {
                true
            }
        });
        
        let max_shift_release = active_notes.iter()
            .filter(|(_, _, needs_shift)| *needs_shift)
            .map(|(_, release_time, _)| *release_time)
            .max();
        
        if let Some(max_time) = max_shift_release {
            shift_release_time = max_time;
        } else if shift_pressed {
            shift_release_time = elapsed_ms;
        }
        
        if shift_pressed && elapsed_ms >= shift_release_time {
            let _ = enigo.key(Key::Shift, enigo::Direction::Release);
            shift_pressed = false;
        }
        
        if event_idx >= song.events.len() && active_notes.is_empty() && !shift_pressed {
            break;
        }
        
        std::thread::sleep(Duration::from_millis(1));
    }
    
    release_all_keys(&mut enigo);
    Ok(())
}
