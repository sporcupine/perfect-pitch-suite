use std::{collections::HashMap, thread, time::Duration};
use lazy_static::lazy_static;
use rodio::{self, OutputStream, Source, source::{Function, SignalGenerator}};
use anyhow;

const SAMPLE_FOLDER: &str = "./data";
const SAMPLE_RATE: u32 = 48000;

// All octave 4
lazy_static! {
    static ref NOTE_FREQUENCY: HashMap<String, f32> = {
        let mut m = HashMap::new();
        m.insert("C".to_string(), 261.63);
        m.insert("C#".to_string(), 277.81);
        m.insert("D".to_string(), 293.66);
        m.insert("D#".to_string(), 311.13);
        m.insert("E".to_string(), 329.63);
        m.insert("F".to_string(), 349.23);
        m.insert("F#".to_string(), 369.99);
        m.insert("G".to_string(), 392.0);
        m.insert("G#".to_string(), 415.3);
        m.insert("A".to_string(), 440.0);
        m.insert("A#".to_string(), 466.16);
        m.insert("B".to_string(), 493.88);
        m
    };
}

pub fn note_to_freq(note: &str, octave: u8) -> f32 {
    let base = match NOTE_FREQUENCY.get(note) {
        Some(freq) => freq,
        None => panic!("Note not found in table: {}", note),
    };
    base * 2f32.powi(octave as i32 - 4)
}

pub fn play_voice(note: String, octave: u8, stream_handle: &OutputStream) -> anyhow::Result<()> {
    let sink = rodio::Sink::connect_new(stream_handle.mixer());

    dbg!(format!("{}/voice/{}{}.wav", SAMPLE_FOLDER, note, octave));
    let file = std::fs::File::open(format!("{}/voice/{}{}.wav", SAMPLE_FOLDER, note, octave))?;
    sink.append(rodio::Decoder::try_from(file)?);
    sink.try_seek(Duration::from_millis(1500)).unwrap();
    sink.sleep_until_end();

    Ok(())
}

pub fn play_pure_tone(note: &str, octave: u8, stream_handle: &OutputStream) {
    let signal_duration = Duration::from_millis(1500);
    let frequency = note_to_freq(&note, octave);

    println!("Playing {}Hz tone {}{}", frequency, note, octave);
    stream_handle.mixer().add(
        SignalGenerator::new(SAMPLE_RATE, frequency, Function::Sine)
            .amplify((1.0 + (700.0/frequency).powf(2.0)).sqrt()/10.0)
            .take_duration(signal_duration),
    );
}