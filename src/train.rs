use dioxus::prelude::*;
use rand::Rng;
use crate::*;

/// Configure testing page
#[component]
pub fn TrainConfig() -> Element {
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
            SourceSelect {}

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

            Link { to: Route::Train {}, "Start training" }
        }
    }
}

/// Start training
#[component]
pub fn Train() -> Element {
    let state = use_context::<Signal<State>>();
    rsx! {
        div {
            id: "trainwindow",

            if state.read().curr_num != state.read().total_num {
                p { id: "progress", "{state.read().curr_num}/{state.read().total_num}" }
                Question { num: state.read().curr_num as usize, display: true }
                NextButton {}
            }

            div {
                id: "footer",
                Link { to: Route::Welcome { }, "Finish" }
            }
        }
    }
}
