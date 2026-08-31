use dioxus::prelude::*;
use crate::components::icon::Icon;
use crate::state::AppState;

#[component]
pub fn DataPanel() -> Element {
    let mut state = use_context::<Signal<AppState>>();
    
    // Derived states
    let dataset = state.read().get_active_dataset().cloned();
    let records = dataset.as_ref().map(|d| d.records.clone()).unwrap_or_default();
    let columns = dataset.as_ref().map(|d| d.columns.clone()).unwrap_or_default();
    
    let search_term = state.read().search_term.clone().to_lowercase();
    let filtered_records: Vec<_> = records.into_iter().filter(|r| {
        if search_term.is_empty() { true } else {
            r.location.to_lowercase().contains(&search_term) || 
            r.sku.to_lowercase().contains(&search_term) ||
            r.batch.to_lowercase().contains(&search_term)
        }
    }).collect();

    let ds_name = dataset.as_ref().map(|d| d.name.clone()).unwrap_or_default();
    let records_count = filtered_records.len();
    let total_records = dataset.as_ref().map(|d| d.records.len()).unwrap_or(0);
    
    rsx! {
        section { class: "panel data-panel", id: "data-panel",
            div { class: "panel-header",
                div { class: "panel-title",
                    Icon { name: "database" }
                    span { "DATA" }
                }
                div { class: "header-dataset-group",
                    div { class: "dataset-combobox",
                        button {
                            class: "dataset-combobox-trigger btn-tactile",
                            r#type: "button",
                            div { class: "dataset-trigger-info",
                                span { class: "meta-label", "Datasets" }
                                span { class: "dataset-name", "{ds_name}" }
                            }
                            Icon {
                                name: "chevron-down",
                                class: "combobox-chevron",
                            }
                        }
                    }
                    button { class: "soft-btn btn-tactile", title: "Import Data",
                        Icon { name: "file-down" }
                    }
                }
            }

            div { class: "search-wrap",
                div { class: "search-box",
                    Icon { name: "search", class: "search-icon" }
                    input {
                        r#type: "search",
                        placeholder: "Search location, SKU or batch...",
                        value: "{state.read().search_term}",
                        oninput: move |e| state.write().search_term = e.value(),
                    }
                    button { class: "filter-btn", "aria-label": "Filter records",
                        Icon { name: "sliders" }
                    }
                }
            }

            div { class: "record-list-wrap",
                div { class: "table-main",
                    div { class: "record-list-header",
                        for col in &columns {
                            span { key: "{col.key}", "{col.name}" }
                        }
                    }
                    div { class: "record-list",
                        for record in filtered_records {
                            button {
                                key: "{record.id}",
                                class: "record-row",
                                class: if Some(record.id) == state.read().selected_record_id { "active" },
                                onclick: move |_| state.write().selected_record_id = Some(record.id),
                                span { class: "record-cell record-location", "{record.location}" }
                                span { class: "record-cell record-sku", "{record.sku}" }
                            }
                        }
                    }
                    div { class: "add-row-rail", title: "Add new row", "+" }
                }
                div { class: "add-col-rail", title: "Add new column", "+" }
            }

            div { class: "footer-meta-wrap",
                div { class: "footer-meta",
                    span { "{records_count} of {total_records} records" }
                    span { class: "selection-pill",
                        if state.read().selected_record_id.is_some() {
                            "1 selected"
                        } else {
                            "0 selected"
                        }
                    }
                }
            }
        }
    }
}
