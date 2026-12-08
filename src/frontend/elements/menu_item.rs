use dioxus::prelude::*;

use crate::{
    either,
    frontend::{css::Css, icons::Icons, id::Id},
    static_concat,
};

#[derive(Props, PartialEq, Clone)]
pub struct MenuItemProps {
    #[props(optional)]
    text: String,

    #[props(optional)]
    icon: &'static str,

    #[props(optional)]
    icon_style: String,

    #[props(optional)]
    selected: bool,

    #[props(optional)]
    onclick: EventHandler<MouseEvent>,

    #[props]
    children: Element,
}

#[component]
pub fn MenuItem(props: MenuItemProps) -> Element {
    rsx! {
        label {
            class: [
                Css::ICON_LIST_ITEM,
                Css::FLEX_ROW,
                Css::FLEX_ALIGN_CENTRE,
                either!(props.selected, Css::SELECTED, ""),
            ]
                .concat(),
            onclick: props.onclick,
            if !props.icon.is_empty() {
                span {
                    style: props.icon_style,
                    class: [Css::ICON, Css::SM, props.icon].concat(),
                }
            }
            span { "{props.text}" }
            {props.children}
        }
    }
}

#[derive(Props, PartialEq, Clone)]
pub struct MenuItemLinkProps {
    #[props(optional)]
    text: &'static str,

    #[props(optional)]
    icon: &'static str,

    #[props(optional)]
    icon_style: String,

    #[props]
    link: String,

    #[props(optional, default = false)]
    new_tab: bool,

    #[props(optional)]
    onclick: EventHandler<MouseEvent>,
}

#[component]
pub fn MenuItemLink(props: MenuItemLinkProps) -> Element {
    rsx! {
        Link {
            "target": either!(props.new_tab, "_blank", "_self"),
            class: [Css::ICON_LIST_ITEM, Css::FLEX_ROW, Css::FLEX_ALIGN_CENTRE].concat(),
            to: props.link,
            onclick: props.onclick,
            span {
                style: props.icon_style,
                class: [Css::ICON, Css::SM, props.icon].concat(),
            }
            span { "{props.text}" }
        }
    }
}

#[derive(Props, PartialEq, Clone)]
pub struct MenuItemNestedProps {
    #[props]
    anchor_id: &'static Id,

    #[props(optional)]
    text: &'static str,

    #[props(optional)]
    icon: &'static str,

    #[props]
    children: Element,
}

#[component]
pub fn MenuItemNested(props: MenuItemNestedProps) -> Element {
    rsx! {
        button {
            class: [Css::ICON_LIST_ITEM, Css::FLEX_ROW, Css::FLEX_ALIGN_CENTRE].concat(),
            id: props.anchor_id.as_str(),
            "popovertarget": props.anchor_id.as_str_postfix(),
            span { class: [Css::ICON, Css::SM, props.icon].concat() }
            span { "{props.text}" }
            span { class: static_concat!(Css::ICON, Css::SM, Icons::CHEVRON_RIGHT, Css::FLOAT_RIGHT) }
        }
        div {
            id: props.anchor_id.as_str_postfix(),
            "anchor": props.anchor_id.as_str(),
            class: [Css::HEADER_DROPDOWN_CONTENT, Css::HEADER_DROPDOWN_NESTED, Css::RIGHT].concat(),
            popover: "auto",
            {props.children}
        }
    }
}
