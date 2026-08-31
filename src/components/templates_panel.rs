use dioxus::prelude::*;
use crate::components::icon::Icon;
use crate::state::AppState;

#[component]
pub fn TemplatesPanel() -> Element {
    let mut state = use_context::<Signal<AppState>>();
    
    let templates = state.read().templates.clone();
    let selected_id = state.read().selected_template_id;
    let template_count = templates.len();
    
    rsx! {
        section { class: "panel templates-panel", id: "templates-panel",
            div { class: "panel-header",
                div { class: "panel-title",
                    Icon { name: "qr-code" }
                    span { "Templates" }
                }
                button { class: "soft-btn btn-tactile",
                    Icon { name: "upload" }
                }
            }

            div { class: "template-list",
                for template in templates {
                    div {
                        key: "{template.id}",
                        class: "template-card",
                        class: if template.id == selected_id { "selected" },
                        role: "button",
                        tabindex: "0",
                        onclick: move |_| {
                            let mut state = state.write();
                            state.selected_template_id = template.id;
                            state.zpl = template.zpl.clone();
                        },
                        div { class: "preview-shell",
                            button { class: "delete-template",
                                Icon { name: "x" }
                            }
                            // Simplified preview for now
                            div { class: "preview-paper {template.kind}",
                                div { class: "paper-graphic",
                                    span { class: "prod-badge", "{template.kind}" }
                                }
                            }
                        }
                        div { class: "template-meta",
                            span { class: "template-name", "{template.name}" }
                            span { class: "template-size", "{template.size}" }
                        }
                    }
                }
            }

            div { class: "template-footer",
                button { class: "primary-btn btn-tactile",
                    Icon { name: "plus" }
                    " New template"
                }
                div { class: "template-info",
                    span { "{template_count} templates found." }
                }
            }
        }
    }
}
