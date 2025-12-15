use enigo::Key;
use clap::Parser;

#[derive(Debug, Clone)]
pub struct KeyWithModifier {
    pub key: Key,
    pub needs_shift: bool,
}

#[derive(Debug)]
pub enum ButtonType {
    Single(KeyWithModifier),
    Multiple(Vec<KeyWithModifier>),
    Pause(u64),
}
pub struct Song {
    pub data: Vec<ButtonType>,
    pub temp: u64,
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Arguments {
    #[arg(short, long)]
    pub fpath: String,

    #[arg(short, long, default_value_t = 120)]
    pub temp: u64,
}