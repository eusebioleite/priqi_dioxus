use dioxus::prelude::*;
use lucide_icons::Icon as LucideIconEnum;

#[component]
pub fn Icon(name: String, class: Option<String>) -> Element {
    let icon_char = match std::convert::TryFrom::try_from(name.as_str()) {
        Ok(icon) => {
            let icon: LucideIconEnum = icon;
            char::from(icon).to_string()
        },
        Err(_) => "?".to_string(),
    };
    
    let cls = class.unwrap_or_default();
    
    rsx! {
        i { class: "lucide-icon {cls}", "{icon_char}" }
    }
}

