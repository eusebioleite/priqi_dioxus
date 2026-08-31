use dioxus::prelude::*;
use crate::components::icon::Icon;
use crate::state::AppState;

#[component]
pub fn EditorPanel() -> Element {
    let mut state = use_context::<Signal<AppState>>();
    
    let zpl_content = state.read().zpl.clone();
    let line_count = zpl_content.lines().count().max(1);
    
    let active_record = state.read().get_active_record().cloned();
    
    rsx! {
        section { class: "panel editor-panel", id: "editor-panel",
            div { class: "panel-header",
                div { class: "panel-title",
                    Icon { name: "code-xml" }
                    span { "Editor" }
                }
                div { class: "header-actions",
                    button {
                        class: "soft-btn btn-tactile",
                        title: "Duplicate current template",
                        Icon { name: "copy" }
                    }
                    button {
                        class: "soft-btn btn-tactile",
                        title: "Save current template",
                        Icon { name: "save" }
                    }
                }
            }

            div { class: "editor-body",
                div { class: "editor-surface",
                    div { class: "line-numbers",
                        for i in 1..=line_count {
                            div { class: "line-num", "{i}" }
                        }
                    }
                    div { class: "editor-code-wrap",
                        // Simple highlighting fallback
                        pre { class: "zpl-highlight", "aria-hidden": "true",
                            code { "{zpl_content}" }
                        }
                        textarea {
                            id: "zpl-editor",
                            spellcheck: "false",
                            value: "{zpl_content}",
                            oninput: move |e| {
                                state.write().zpl = e.value();
                            },
                        }
                    }
                }
            }

            div { class: "binding-bar",
                div { class: "binding-head",
                    div { class: "binding-title",
                        Icon { name: "variable" }
                        span { "Live Variable Binding" }
                    }
                }
                div { class: "binding-tokens",
                    if let Some(record) = active_record {
                        span { class: "token-chip", title: "Location token",
                            span { class: "token-name", "[LOC_NAME]" }
                            Icon {
                                name: "arrow-right",
                                class: "token-arrow",
                            }
                            span { class: "token-val", "{record.location}" }
                        }
                        span { class: "token-chip", title: "SKU token",
                            span { class: "token-name", "[SKU_CODE]" }
                            Icon {
                                name: "arrow-right",
                                class: "token-arrow",
                            }
                            span { class: "token-val", "{record.sku}" }
                        }
                        span { class: "token-chip", title: "Batch token",
                            span { class: "token-name", "[BATCH]" }
                            Icon {
                                name: "arrow-right",
                                class: "token-arrow",
                            }
                            span { class: "token-val", "{record.batch}" }
                        }
                    } else {
                        span { class: "token-val", "No record selected." }
                    }
                }
            }
        }
    }
}

