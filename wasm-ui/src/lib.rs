pub mod api;
pub mod components;

use wasm_bindgen::prelude::*;
use yew::prelude::*;

use components::health_display::HealthDisplay;

#[function_component(App)]
fn app() -> Html {
    html! {
        <div class="app">
            <h1>{ "Rust Server Health Monitor" }</h1>
            <HealthDisplay />
        </div>
    }
}

#[wasm_bindgen(start)]
pub fn run_app() {
    yew::Renderer::<App>::new().render();
}
