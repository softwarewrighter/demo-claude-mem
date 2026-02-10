use gloo_timers::callback::Interval;
use yew::prelude::*;

use crate::api::client::{HealthData, fetch_health};

fn status_class(status: &str) -> &'static str {
    if status == "healthy" {
        "status-healthy"
    } else if status.starts_with("error") {
        "status-error"
    } else {
        "status-loading"
    }
}

fn spawn_health_fetch(health: UseStateHandle<HealthData>) {
    wasm_bindgen_futures::spawn_local(async move {
        match fetch_health().await {
            Ok(data) => health.set(data),
            Err(e) => health.set(HealthData::error(&e)),
        }
    });
}

fn start_polling_interval(health: UseStateHandle<HealthData>) -> Interval {
    Interval::new(5000, move || spawn_health_fetch(health.clone()))
}

#[function_component(HealthDisplay)]
pub fn health_display() -> Html {
    let health = use_state(HealthData::loading);

    {
        let health = health.clone();
        use_effect_with((), move |_| {
            spawn_health_fetch(health.clone());
            let interval = start_polling_interval(health);
            move || drop(interval)
        });
    }

    render_health_panel(&health)
}

fn render_health_panel(health: &HealthData) -> Html {
    html! {
        <div class="health-panel">
            <h2>{ "Server Health" }</h2>
            <div class={classes!("status", status_class(&health.status))}>
                <span class="label">{ "Status: " }</span>
                <span class="value">{ &health.status }</span>
            </div>
            <div class="uptime">
                <span class="label">{ "Uptime: " }</span>
                <span class="value">{ &health.uptime_human }</span>
                <span class="seconds">{ format!(" ({} seconds)", health.uptime_seconds) }</span>
            </div>
            <div class="start-time">
                <span class="label">{ "Started: " }</span>
                <span class="value">{ &health.server_start }</span>
            </div>
        </div>
    }
}
