#![allow(non_snake_case)]

use dioxus::prelude::*;

mod components;
mod state;

use components::topbar::TopBar;
use state::AppState;

const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    let icon_rgba = image::load_from_memory(include_bytes!("../assets/resources/icons/128x128.png"))
        .unwrap()
        .into_rgba8();
    let icon_width = icon_rgba.width();
    let icon_height = icon_rgba.height();
    let icon = dioxus::desktop::tao::window::Icon::from_rgba(icon_rgba.into_raw(), icon_width, icon_height).unwrap();

    dioxus::LaunchBuilder::new()
        .with_cfg(desktop! {
            dioxus::desktop::Config::new().with_window(
                dioxus::desktop::WindowBuilder::new()
                    .with_title("Priqi")
                    .with_decorations(false)
                    .with_window_icon(Some(icon))
            )
        })
        .launch(|| rsx! {
            App {}
        });
}

#[component]
fn App() -> Element {
    // Provide our global AppState
    use_context_provider(|| Signal::new(AppState::new()));

    rsx! {
        style { dangerous_inner_html: include_str!("../assets/main.css") }
        style { dangerous_inner_html: "@import url('https://fonts.googleapis.com/css2?family=DM+Mono:ital,wght@0,400;0,500;1,400&family=Manrope:wght@400;500;600;700;800&family=Space+Grotesk:wght@500;600;700&display=swap');" }
        div { class: "app-shell",
            TopBar {}
            main { class: "page",
                div { class: "workspace-grid",
                    components::data_panel::DataPanel {}
                    components::editor_panel::EditorPanel {}
                    components::templates_panel::TemplatesPanel {}
                }
                components::action_deck::ActionDeck {}
            }
        }
        components::modals::Modals {}
    }
}