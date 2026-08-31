use dioxus::prelude::*;
use crate::components::icon::Icon;
use crate::state::AppState;

#[component]
pub fn ActionDeck() -> Element {
    let mut state = use_context::<Signal<AppState>>();
    
    let active_printer = state.read().get_active_printer().cloned();
    let printer_name = active_printer.as_ref().map(|p| p.name.clone()).unwrap_or_default();
    let printer_endpoint = active_printer.as_ref().map(|p| p.port_name.clone()).unwrap_or_default();
    
    let copies = state.read().copies;
    let copies_badge = copies;

    rsx! {
        section { class: "action-deck",
            div { class: "action-deck-inner",
                // Printer Zone
                div { class: "deck-section printer-zone",
                    div { class: "printer-icon-wrap",
                        Icon { name: "printer" }
                    }
                    div { class: "printer-telemetry-info",
                        span { class: "meta-label", "Target Printer" }
                        div { class: "printer-combobox",
                            button {
                                class: "printer-combobox-trigger btn-tactile",
                                r#type: "button",
                                span { class: "printer-name", "{printer_name}" }
                                span { class: "printer-endpoint", "{printer_endpoint}" }
                                Icon {
                                    name: "chevron-down",
                                    class: "combobox-chevron",
                                }
                            }
                        }
                        div { class: "printer-telemetry-row",
                            div { class: "printer-status-bar",
                                span { class: "status-dot {state.read().printer_connection_status}" }
                                span {
                                    if state.read().printer_connection_status == "online" {
                                        "Online"
                                    } else if state.read().printer_connection_status == "connecting" {
                                        "Connecting..."
                                    } else {
                                        "Unknown"
                                    }
                                }
                                span { class: "dot-sep", "·" }
                            }
                            button {
                                class: "test-printer-btn btn-tactile",
                                r#type: "button",
                                onclick: move |_| {
                                    // TODO: Implement actual printer test logic
                                    state.write().printer_connection_status = "online".into();
                                },
                                Icon { name: "plug-2" }
                                span { "Test Printer" }
                            }
                        }
                    }
                }

                div { class: "deck-divider" }

                // Copies Zone
                div { class: "deck-section copy-zone",
                    div { class: "copy-icon-wrap",
                        Icon { name: "copy" }
                    }
                    div { class: "copy-info",
                        div { class: "copy-header-row",
                            span { class: "meta-label", "Copies" }
                        }
                        div { class: "copies-slider-row",
                            div { class: "slider-container",
                                div {
                                    class: "slider-bubble",
                                    style: "left: {copies}%",
                                    "{copies}"
                                }
                                input {
                                    r#type: "range",
                                    min: "1",
                                    max: "99",
                                    value: "{copies}",
                                    class: "priqi-slider",
                                    style: "--percent: {copies}%;",
                                    oninput: move |e| {
                                        if let Ok(val) = e.value().parse::<i32>() {
                                            state.write().copies = val;
                                        }
                                    },
                                }
                            }
                        }
                    }
                }

                div { class: "deck-divider" }

                // Print Zone
                div { class: "deck-section print-zone",
                    button {
                        class: "print-btn btn-tactile",
                        r#type: "button",
                        onclick: move |_| {
                            state.write().is_printing = true;
                            // TODO: Implement print dispatch
                        },
                        Icon { name: "printer" }
                        span { "Print labels" }
                        span { class: "count-badge", "{copies_badge}" }
                    }
                }
            }
        }
    }
}
