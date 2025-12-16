use enigo::Key;
use clap::Parser;

#[derive(Debug, Clone)]
pub struct KeyWithModifier {
    pub key: Key,
    pub needs_shift: bool,
    pub needs_ctrl: bool,
}

#[derive(Debug, Clone)]
pub struct NoteEvent {
    pub key: KeyWithModifier,
    pub start_time_ms: u64,
    pub duration_ms: u64,
    pub midi_note: u8,
}

pub struct Song {
    pub events: Vec<NoteEvent>,
    pub tempo_bpm: u64,
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Arguments {
    #[arg(short, long)]
    pub fpath: String,
}