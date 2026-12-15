use dioxus::prelude::*;

use crate::{
    frontend::{css::Css, elements::button::Button, id::Id, js::js_show_modal, level::Level},
    static_concat,
};

#[component]
pub fn Modal(id: &'static Id, level: Level, message: Signal<String>) -> Element {
    use_effect(move || {
        if !message().is_empty() {
            js_show_modal(id.as_str());
        }
    });

    rsx! {
        dialog { id: id.as_str(), class: level.to_class(),
            div { class: static_concat!(Css::FLEX_ROW, Css::FLEX_ALIGN_CENTRE),
                div { class: [Css::ICON, Css::BG, level.to_class()].concat() }
                p { "{message}" }
            }
            div { class: Css::FLEX_CENTRE,
                Button {
                    "commandfor": id.as_str(),
                    "command": "close",
                    onclick: move |_evt: MouseEvent| {
                        message.set("".to_string());
                    },
                    text: "OK",
                }
            }
        }
    }
}
