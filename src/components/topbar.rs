use dioxus::prelude::*;
use crate::components::icon::Icon;
use dioxus::desktop::window;

const LOGO_B64: &str = include_str!("../../logo_b64.txt");

#[component]
pub fn TopBar() -> Element {
    let minimize = move |_| {
        dioxus::desktop::window().set_minimized(true);
    };

    let maximize = move |_| {
        let window = dioxus::desktop::window();
        window.set_maximized(!window.is_maximized());
    };

    let close = move |_| {
        dioxus::desktop::window().close();
    };

    rsx! {
        header {
            class: "topbar",
            onmousedown: move |_| {
                dioxus::desktop::window().drag();
            },
            div { class: "brand-wrap",
                img {
                    src: "data:image/png;base64,{LOGO_B64}",
                    alt: "Priqi Logo",
                    class: "brand-logo-img",
                }
                div { class: "brand-info",
                    div { class: "brand-row",
                        span { class: "version-tag", "v1.0.0" }
                    }
                }
            }
            div { class: "window-actions", id: "window-actions",
                button {
                    class: "window-action-btn",
                    id: "win-min-btn",
                    title: "Minimize",
                    "aria-label": "Minimize Window",
                    r#type: "button",
                    onmousedown: move |e| e.stop_propagation(),
                    onclick: minimize,
                    Icon { name: "chevron-down" }
                }
                button {
                    class: "window-action-btn",
                    id: "win-max-btn",
                    title: "Maximize",
                    "aria-label": "Maximize Window",
                    r#type: "button",
                    onmousedown: move |e| e.stop_propagation(),
                    onclick: maximize,
                    Icon { name: "maximize" }
                }
                button {
                    class: "window-action-btn window-btn-close",
                    id: "win-close-btn",
                    title: "Close",
                    "aria-label": "Close Window",
                    r#type: "button",
                    onmousedown: move |e| e.stop_propagation(),
                    onclick: close,
                    Icon { name: "x" }
                }
            }
        }
    }
}

