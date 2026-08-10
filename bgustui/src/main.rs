mod api;
mod app;

use app::App;

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    dioxus_logger::init(tracing::Level::INFO).expect("failed to init logger");

    dioxus::launch(App);
}
