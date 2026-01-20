use std::sync::Arc;

use dioxus::prelude::*;
use perfect_pitch_dx::*;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const HEADER_SVG: Asset = asset!("/assets/header.svg");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_context_provider(|| Signal::new(State::default()));
    use_context_provider(|| Arc::new(rodio::OutputStreamBuilder::open_default_stream().unwrap()));
    let qa = use_signal(|| (Vec::<String>::new(), Vec::<String>::new()));
    use_context_provider(|| qa);
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        Router::<Route> {}
    }
}