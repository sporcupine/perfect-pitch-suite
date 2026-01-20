mod player;
mod train;
mod test;

use train::*;
use test::*;

use std::{sync::Arc, thread};
use dioxus::prelude::*;
use rodio::OutputStream;
use rand::Rng;

#[derive(PartialEq)]
#[derive(Copy, Clone)]
enum Mode {
    CTriad,
    CScale,
    TwelveTone,
    Progressive
}

#[derive(PartialEq)]
#[derive(Copy, Clone)]
enum AudioSource {
    PureTone,
    Vocal
}

#[derive(Clone, PartialEq)]
pub struct State {
    mode: Mode, // Training/testing mode
    audio_source: AudioSource, // Type of audio cue used
    total_num: u32, // Amount of questions
    curr_num: u32,
}

impl Default for State {
    fn default() -> Self {
        Self { 
            mode: Mode::CTriad, 
            audio_source: AudioSource::PureTone,
            total_num: 10,
            curr_num: 0,
        }
    }
}

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[route("/train")]
    Train {},
    #[route("/test")]
    Test {},
    #[route("/testresults")]
    TestResults {},
    #[route("/")]
    Welcome {},
    #[route("/testconf")]
    TestConfig {},
    #[route("/trainconf")]
    TrainConfig {},
}

pub fn num_to_note(num: u8) -> char {
    return ((b'a' + (num - 1)) as char).to_uppercase().next().unwrap();
}

fn gen_questions(mode: Mode, len: usize) -> Vec<String> {
    let mut rng = rand::rng();
    let mut questions = Vec::<String>::with_capacity(len);

    for _ in 0..len {
        let letter = match mode {
            Mode::CTriad => {
                let mut n = rng.random_range(0..=2);
                n *= 2;
                n += 3;
                let octave = rng.random_range(3..=4);
                num_to_note(n as u8).to_string() + &octave.to_string()
            }
            Mode::CScale => {
                let n = rng.random_range(1..=7);
                let octave = rng.random_range(3..=4);
                num_to_note(n as u8).to_string() + &octave.to_string()
            }
            Mode::TwelveTone => {
                let note = rng.random_range(1..=12);
                let letter = match note {
                    1  => "A", 2  => "A#", 3  => "B", 4  => "C",
                    5  => "C#", 6  => "D", 7  => "D#", 8  => "E",
                    9  => "F", 10 => "F#", 11 => "G", 12 => "G#",
                    _ => unreachable!(),
                }.to_string();
                let octave = rng.random_range(3..=4);
                letter + &octave.to_string()
            }
            Mode::Progressive => todo!(),
        };
        questions.push(letter);
    }

    return questions;
}


/// Welcome page
#[component]
fn Welcome() -> Element {
    rsx! {
        h1 { "Perfect Pitch Training Suite" }
        Nav {}
    }
}

// Navigation
#[component]
fn Nav() -> Element {
    rsx! {
        div {
            id: "nav",
            Link {
                to: Route::TrainConfig {},
                "Train"
            }
            Link {
                to: Route::TestConfig {},
                "Test"
            }
        }

        Outlet::<Route> {}
    }
}

/// Testing question container, also plays the sound
#[component]
pub fn Question(num: usize, display: bool) -> Element {
    let mut qa = use_context::<Signal<(Vec<String>, Vec<String>)>>();
    let state = use_context::<Signal<State>>();
    let stream_handle = use_context::<Arc<OutputStream>>();

    let full = qa.read().0[num].clone();

    let octave = full.chars().last().unwrap().to_digit(10).unwrap() as u8;
    let note = full.trim_end_matches(&['1','2','3','4','5','6','7','8','9'])
                .to_string();
    let note_clone = note.clone();
    dbg!(display);

    let stream_handle = Arc::clone(&stream_handle);

    use_effect(move || {
        let _ = state.read();
        player::play_pure_tone(&note, octave, &stream_handle);
    });

    rsx! {
        div {
            id: "question",
            if display { h1 { "{note_clone}" } }
            else { h3 { "What do you hear?" } }
            input {
                type: "text",
                value: "{qa.read().1[num]}",
                oninput: move |answer| qa.write().1[num] = answer.value(),
            }
        }
    }
}

#[component]
pub fn ModeSelect() -> Element {
    let mut state = use_context::<Signal<State>>();
    rsx! {
        div {
            id: "modeselect",
            button { onclick: move |_| state.write().mode = Mode::CTriad, "C Triad" }
            button { onclick: move |_| state.write().mode = Mode::CScale, "C Scale" }
            button { onclick: move |_| state.write().mode = Mode::TwelveTone, "Full (12 note) scale" }
        }
    }
}

#[component]
pub fn SourceSelect() -> Element {
    let mut state = use_context::<Signal<State>>();
    rsx! {
        div {
            id: "sourceselect",
            button { onclick: move |_| state.write().audio_source = AudioSource::PureTone, "Pure tones" }
            button { onclick: move |_| state.write().audio_source = AudioSource::Vocal, "Vocals" }
        }
    }
}

#[component]
pub fn NextButton() -> Element {
    let mut state = use_context::<Signal<State>>();
    rsx! {
        button { 
            onclick: move |_| {
                state.write().curr_num += 1;
            }, "Next" 
        }
    }
}