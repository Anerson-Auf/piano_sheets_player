use crate::types::{Arguments, Song, KeyWithModifier, NoteEvent};
use anyhow::Result;
use enigo::Key;
use midly::{Smf, TrackEventKind, Timing};
use std::fs;

fn midi_note_to_key(note: u8) -> Option<KeyWithModifier> {
    let low_notes: &[(char, bool)] = &[
        ('q', false),
        ('Q', true),
        ('w', false),
        ('W', true),
        ('e', false),
        ('E', true),
        ('r', false),
        ('t', false),
        ('T', true),
        ('y', false),
        ('Y', true),
        ('u', false),
        ('i', false),
        ('I', true),
        ('o', false),
        ('O', true),
        ('p', false),
        ('P', true),
        ('a', false),
    ];
    
    let note_to_char: &[(char, bool)] = &[
        ('1', false),
        ('!', true),
        ('2', false),
        ('@', true),
        ('3', false),
        ('4', false),
        ('$', true),
        ('5', false),
        ('%', true),
        ('6', false),
        ('^', true),
        ('7', false),
        ('8', false),
        ('*', true),
        ('9', false),
        ('(', true),
        ('0', false),
        ('q', false),
        ('Q', true),
        ('w', false),
        ('W', true),
        ('e', false),
        ('E', true),
        ('r', false),
        ('t', false),
        ('T', true),
        ('y', false),
        ('Y', true),
        ('u', false),
        ('i', false),
        ('I', true),
        ('o', false),
        ('O', true),
        ('p', false),
        ('P', true),
        ('a', false),
        ('s', false),
        ('S', true),
        ('d', false),
        ('D', true),
        ('f', false),
        ('g', false),
        ('G', true),
        ('h', false),
        ('H', true),
        ('j', false),
        ('J', true),
        ('k', false),
        ('l', false),
        ('L', true),
        ('z', false),
        ('Z', true),
        ('x', false),
        ('C', true),
        ('v', false),
        ('V', true),
        ('b', false),
        ('B', true),
        ('n', false),
        ('N', true),
        ('m', false),
        ('M', true),
        (',', false),
        ('<', true),
        ('.', false),
        ('>', true),
        ('/', false),
        ('?', true),
    ];
    
    if note >= 29 && note < 38 {
        let idx = (note - 29) as usize;
        if idx < low_notes.len() {
            let (ch, needs_shift) = low_notes[idx];
            let base_key = if needs_shift && ch.is_uppercase() {
                ch.to_ascii_lowercase()
            } else if needs_shift && matches!(ch, 'Z' | 'C' | 'V' | 'B' | 'N' | 'M' | '<' | '>' | '?' | '!') {
                match ch {
                    'Z' => 'z',
                    'C' => 'c',
                    'V' => 'v',
                    'B' => 'b',
                    'N' => 'n',
                    'M' => 'm',
                    '<' => ',',
                    '>' => '.',
                    '?' => '/',
                    '!' => '1',
                    _ => ch,
                }
            } else {
                ch
            };
            
            return Some(KeyWithModifier {
                key: Key::Unicode(base_key),
                needs_shift,
                needs_ctrl: false,
            });
        }
    }
    
    if note < 38 || note >= 38 + note_to_char.len() as u8 {
        return None;
    }
    
    let idx = (note - 38) as usize;
    let (ch, needs_shift) = note_to_char[idx];
    
    let base_key = if needs_shift && ch.is_uppercase() {
        ch.to_ascii_lowercase()
    } else if needs_shift && matches!(ch, '!' | '@' | '$' | '%' | '^' | '*' | '(' | 'Q' | 'W' | 'E' | 'T' | 'Y' | 'I' | 'O' | 'P' | 'S' | 'D' | 'G' | 'H' | 'J' | 'L' | 'Z' | 'C' | 'V' | 'B' | 'N' | 'M' | '<' | '>' | '?') {
        match ch {
            '!' => '1',
            '@' => '2',
            '$' => '4',
            '%' => '5',
            '^' => '6',
            '*' => '8',
            '(' => '9',
            'Q' => 'q',
            'W' => 'w',
            'E' => 'e',
            'T' => 't',
            'Y' => 'y',
            'I' => 'i',
            'O' => 'o',
            'P' => 'p',
            'S' => 's',
            'D' => 'd',
            'G' => 'g',
            'H' => 'h',
            'J' => 'j',
            'L' => 'l',
            'Z' => 'z',
            'C' => 'c',
            'V' => 'v',
            'B' => 'b',
            'N' => 'n',
            'M' => 'm',
            '<' => ',',
            '>' => '.',
            '?' => '/',
            _ => ch,
        }
    } else {
        ch
    };
    
    Some(KeyWithModifier {
        key: Key::Unicode(base_key),
        needs_shift,
        needs_ctrl: false,
    })
}

fn ticks_to_ms_with_tempo_changes(ticks: u32, ticks_per_quarter: u16, tempo_changes: &[(u32, u32)]) -> u64 {
    let mut total_ms = 0u64;
    let mut last_tick = 0u32;
    let mut last_tempo = 500000u32;
    
    for &(change_tick, tempo) in tempo_changes {
        if change_tick > ticks {
            break;
        }
        
        if change_tick > last_tick {
            let tick_delta = change_tick - last_tick;
            let microseconds_per_quarter = last_tempo as u64;
            let microseconds_per_tick = microseconds_per_quarter / ticks_per_quarter as u64;
            total_ms += (tick_delta as u64 * microseconds_per_tick) / 1000;
        }
        
        last_tick = change_tick;
        last_tempo = tempo;
    }
    
    if ticks > last_tick {
        let tick_delta = ticks - last_tick;
        let microseconds_per_quarter = last_tempo as u64;
        let microseconds_per_tick = microseconds_per_quarter / ticks_per_quarter as u64;
        total_ms += (tick_delta as u64 * microseconds_per_tick) / 1000;
    }
    
    total_ms
}

pub fn parse_song(arguments: Arguments) -> Result<Song> {
    let data = fs::read(&arguments.fpath)?;
    let smf = Smf::parse(&data)?;
    
    let ticks_per_quarter = match smf.header.timing {
        Timing::Metrical(tpq) => tpq.as_int() as u16,
        Timing::Timecode(fps, tpf) => {
            return Err(anyhow::anyhow!("Timecode timing not supported: {:?} {:?}", fps, tpf));
        }
    };
    
    let mut tempo = 500000u32;
    let mut tempo_changes: Vec<(u32, u32)> = Vec::new();
    let mut events = Vec::new();
    let mut active_notes: Vec<(u8, u32)> = Vec::new();
    let mut skipped_notes: Vec<(u8, u64)> = Vec::new();
    let note_names = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    
    for track in smf.tracks.iter() {
        let mut current_time_ticks = 0u32;
        tempo_changes.clear();
        tempo_changes.push((0, 500000));
        
        for event in track.iter() {
            current_time_ticks += event.delta.as_int();
            
            match &event.kind {
                TrackEventKind::Meta(meta) => {
                    if let midly::MetaMessage::Tempo(new_tempo) = meta {
                        tempo = new_tempo.as_int();
                        tempo_changes.push((current_time_ticks, tempo));
                    }
                }
                TrackEventKind::Midi { channel: _, message } => {
                    match message {
                        midly::MidiMessage::NoteOn { key, vel } => {
                            if vel.as_int() > 0 {
                                active_notes.push((key.as_int(), current_time_ticks));
                            } else {
                                if let Some(idx) = active_notes.iter()
                                    .position(|(k, _)| *k == key.as_int())
                                {
                                    let (_, start_ticks) = active_notes[idx];
                                    let start_time_ms = ticks_to_ms_with_tempo_changes(start_ticks, ticks_per_quarter, &tempo_changes);
                                    let end_time_ms = ticks_to_ms_with_tempo_changes(current_time_ticks, ticks_per_quarter, &tempo_changes);
                                    let duration_ms = end_time_ms.saturating_sub(start_time_ms);
                                    
                                    let midi_note = key.as_int();
                                    if let Some(key_mod) = midi_note_to_key(midi_note) {
                                        events.push(NoteEvent {
                                            key: key_mod,
                                            start_time_ms,
                                            duration_ms: duration_ms.max(50),
                                            midi_note,
                                        });
                                    } else {
                                        let octave = midi_note / 12;
                                        let note_name = note_names[(midi_note % 12) as usize];
                                        skipped_notes.push((midi_note, start_time_ms));
                                        eprintln!("SKIPPED: MIDI note {} ({}{}) at {}ms - no mapping found", 
                                            midi_note, note_name, octave, start_time_ms);
                                    }
                                    
                                    active_notes.remove(idx);
                                }
                            }
                        }
                        midly::MidiMessage::NoteOff { key, .. } => {
                            if let Some(idx) = active_notes.iter()
                                .position(|(k, _)| *k == key.as_int())
                            {
                                let (_, start_ticks) = active_notes[idx];
                                let start_time_ms = ticks_to_ms_with_tempo_changes(start_ticks, ticks_per_quarter, &tempo_changes);
                                let end_time_ms = ticks_to_ms_with_tempo_changes(current_time_ticks, ticks_per_quarter, &tempo_changes);
                                let duration_ms = end_time_ms.saturating_sub(start_time_ms);
                                
                                let midi_note = key.as_int();
                                if let Some(key_mod) = midi_note_to_key(midi_note) {
                                    events.push(NoteEvent {
                                        key: key_mod,
                                        start_time_ms,
                                        duration_ms: duration_ms.max(50),
                                        midi_note,
                                    });
                                } else {
                                    let octave = midi_note / 12;
                                    let note_name = note_names[(midi_note % 12) as usize];
                                    skipped_notes.push((midi_note, start_time_ms));
                                    eprintln!("SKIPPED: MIDI note {} ({}{}) at {}ms - no mapping found", 
                                        midi_note, note_name, octave, start_time_ms);
                                }
                                
                                active_notes.remove(idx);
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        
        for (key, start_ticks) in active_notes.drain(..) {
            let start_time_ms = ticks_to_ms_with_tempo_changes(start_ticks, ticks_per_quarter, &tempo_changes);
            let end_time_ms = ticks_to_ms_with_tempo_changes(current_time_ticks, ticks_per_quarter, &tempo_changes);
            let duration_ms = end_time_ms.saturating_sub(start_time_ms);
            
            let midi_note = key;
            if let Some(key_mod) = midi_note_to_key(midi_note) {
                events.push(NoteEvent {
                    key: key_mod,
                    start_time_ms,
                    duration_ms: duration_ms.max(50),
                    midi_note,
                });
            } else {
                let octave = midi_note / 12;
                let note_name = note_names[(midi_note % 12) as usize];
                skipped_notes.push((midi_note, start_time_ms));
                eprintln!("SKIPPED: MIDI note {} ({}{}) at {}ms - no mapping found", 
                    midi_note, note_name, octave, start_time_ms);
            }
        }
    }
    
    events.sort_by_key(|e| e.start_time_ms);
    
    let tempo_bpm = (60000000 / tempo) as u64;
    
    if !skipped_notes.is_empty() {
        eprintln!("\n=== SKIPPED NOTES SUMMARY ===");
        eprintln!("Total skipped: {} notes", skipped_notes.len());
        let mut note_counts: std::collections::HashMap<u8, u32> = std::collections::HashMap::new();
        for (note, _) in &skipped_notes {
            *note_counts.entry(*note).or_insert(0) += 1;
        }
        eprintln!("Unique skipped notes:");
        let mut sorted_notes: Vec<_> = note_counts.iter().collect();
        sorted_notes.sort_by_key(|(note, _)| **note);
        for (note, count) in sorted_notes {
            let octave = note / 12;
            let note_name = note_names[(note % 12) as usize];
            eprintln!("  {}{} (MIDI {}) - skipped {} times", note_name, octave, note, count);
        }
        eprintln!("=============================\n");
    }
    
    Ok(Song {
        events,
        tempo_bpm,
    })
}
