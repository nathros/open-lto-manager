use dioxus::prelude::*;

use crate::{
    frontend::{components::context_menu::context_menu_config::ContextMenuConfig, css::Css},
    static_concat,
};

#[component]
pub fn ContextMenu(props: ContextMenuConfig) -> Element {
    rsx! {
        button {
            id: props.anchor_id.as_str(),
            class: static_concat!(Css::CONTEXT_MENU_ANCHOR, Css::HIDDEN_BUTTON_ANCHOR),
            "popovertarget": props.anchor_id.as_str_postfix(),
        }
        div {
            id: props.anchor_id.as_str_postfix(),
            class: static_concat!(Css::CONTEXT_MENU, Css::HEADER_DROPDOWN_CONTENT),
            "anchor": props.anchor_id.as_str(),
            popover: "auto",
            {props.children}
        }
    }
}
