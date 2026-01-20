use std::ops::Add;

use dioxus::prelude::*;
use crate::*;
use rand::Rng;

/// Configure testing page
#[component]
pub fn TestConfig() -> Element {
    let mut state = use_context::<Signal<State>>();
    let mut qa = use_context::<Signal<(Vec<String>, Vec<String>)>>();

    use_effect({
        move || {
            let s = state.read();
            let mut new_qa = (gen_questions(s.mode, s.total_num as usize), Vec::<String>::with_capacity(s.total_num as usize));
            new_qa.1.resize(s.total_num as usize, "".to_string());
            *qa.write() = new_qa;
        }
    });

    rsx! {
        div {
            id: "testconfig",
            
            ModeSelect {}

            input {
                type: "number",
                value: "{state.read().total_num}",

                oninput: move |evt| {
                    if let Ok(value) = evt.value().parse() {
                        state.write().total_num = value;
                    } else {
                        debug!("Unable to parse input value from event {:#?}", evt);
                    }
                }
            }

            Link { to: Route::Test {}, "Start training" }
        }
    }
}

/// Actual testing
#[component]
pub fn Test() -> Element {
    let state = use_context::<Signal<State>>();
    rsx! {
        div {
            id: "testwindow",

            if state.read().curr_num != state.read().total_num {
                p { id: "progress", "{state.read().curr_num}/{state.read().total_num}" }
                Question { num: state.read().curr_num as usize, display: false }
                NextButton {}
            }

            div {
                id: "footer",
                Link { to: Route::TestResults { }, "View score" }
            }
        }
    }
}

// Show how you did
#[component]
pub fn TestResults() -> Element {
    let qa = use_context::<Signal<(Vec<String>, Vec<String>)>>();

    // Calculate accuracy
    let questions = qa().0.clone();
    let answers = qa().1.clone();
    let len = answers.len();
    
    let score = questions
        .iter()
        .zip(answers)
        .filter(|(q, a)| {
            let mut q2 = (**q).clone();
            q2.pop();
            q2 == *a
        })
        .count() as f32 * 100.0 / len as f32;

    rsx! {
        div {
            id: "resultswindow",

            h1 { "{score}%" } 
            Link { to: Route::Welcome {}, "Home" }
        }
    }
}