use dioxus::prelude::*;

use crate::{
    either,
    frontend::{components::dropdown::dropdown_config::DropDownConfig, css::Css},
};

#[component]
pub fn DropDown(props: DropDownConfig) -> Element {
    rsx! {
        button {
            id: props.anchor_id.as_str(),
            class: Css::BTN_RESET,
            "popovertarget": props.anchor_id.as_str_postfix(),
            {props.anchor}
        }
        div {
            id: props.anchor_id.as_str_postfix(),
            class: [Css::HEADER_DROPDOWN_CONTENT, either!(props.top, Css::TOP, "")].concat(),
            "anchor": props.anchor_id.as_str(),
            popover: "auto",
            {props.children}
        }
    }
}
