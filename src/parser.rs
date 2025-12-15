use crate::types::{Arguments, Song, KeyWithModifier};
use std::{fs::File, io::Read};
use crate::types::{ButtonType};
use anyhow::Result;
use enigo::Key;

fn char_to_key_with_modifier(ch: char) -> KeyWithModifier {
    let (base_char, needs_shift) = match ch {
        '!' => ('1', true),
        '@' => ('2', true),
        '#' => ('3', true),
        '$' => ('4', true),
        '%' => ('5', true),
        '^' => ('6', true),
        '&' => ('7', true),
        '*' => ('8', true),
        '(' => ('9', true),
        ')' => ('0', true),
        'A'..='Z' => (ch.to_ascii_lowercase(), true),
        '0'..='9' | 'a'..='z' => (ch, false),
        _ => (ch, false),
    };
    KeyWithModifier {
        key: Key::Unicode(base_char),
        needs_shift,
    }
}
pub fn parse_song(arguments: Arguments) -> Result<Song> {
    let mut file = File::open(arguments.fpath)?;
    let mut content = String::new();
    file.read_to_string(&mut content)?;
    let clear_string: String = content.chars().filter(|c| !c.is_whitespace()).collect();
    let mut vec = Vec::new();
    let mut state: u8 = 0;
    let mut temp_buffer: Vec<KeyWithModifier> = Vec::new();
    let mut chars_iter = clear_string.chars().peekable();
    
    while let Some(char) = chars_iter.next() {
        if char == '[' {
            state = 1;
        } else if char == ']' {
            if !temp_buffer.is_empty() {
                vec.push(ButtonType::Multiple(std::mem::take(&mut temp_buffer)));
            }
            state = 0;
        } else if char == '-' {
            let mut pause_count: u64 = 1;
            while let Some(&'-') = chars_iter.peek() {
                pause_count += 1;
                chars_iter.next();
            }
            vec.push(ButtonType::Pause(pause_count));
        } else if state == 1 {
            temp_buffer.push(char_to_key_with_modifier(char));
        } else {
            vec.push(ButtonType::Single(char_to_key_with_modifier(char)));
        }
    }
    Ok(Song {
        data: vec,
        temp: arguments.temp,
    })
}