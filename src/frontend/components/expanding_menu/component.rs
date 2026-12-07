use dioxus::prelude::*;

use crate::{
    either,
    frontend::{
        assets::LOGO_ASSET,
        components::expanding_menu::expanding_menu_item::ExpandingMenuItem,
        css::Css,
        elements::input::{Input, InputType},
        icons::Icons,
        js::js_system_canvas,
        utils::function::fn_link_follow,
    },
    static_concat,
};

use super::menu_config::ExpandingMenuConfig;

#[component]
pub fn ExpandingMenu(config: Signal<ExpandingMenuConfig>, current_route: String) -> Element {
    let mut filter: Signal<String> = use_signal(|| "".to_string());

    rsx! {
        div { class: static_concat!(Css::FLEX_COL, Css::NO_GAP, Css::MENU_CONTAINER),
            if let c = config() {
                if c.enable_search {
                    Input {
                        style: "margin-bottom: var(--padding-x)",
                        icon: Icons::SEARCH,
                        type_: InputType::Text,
                        oninput: move |evt: Event<FormData>| {
                            filter.set(evt.value().to_lowercase());
                        },
                        clear_button: filter,
                        value: filter(),
                        placeholder: "search",
                    }
                }
                if filter().is_empty() {
                    for (g_index , group) in c.groups.iter().enumerate() {
                        if let single_item = group.items.len() == 1 {
                            if !single_item {
                                ExpandingMenuItem {
                                    onclick: move |_evt: MouseEvent| {
                                        config.write().toggle_group(g_index);
                                    },
                                    icon: group.icon.clone(),
                                    text: group.label.clone(),
                                    open: group.open,
                                    vertical: true,
                                    children: rsx! {},
                                }
                            }
                            div {
                                class: either!(single_item, "", Css::MENU_GROUP),
                                // TODO Could use calc-size but not supported in FireFox, height of each element is known
                                style: format!(
                                    "max-height:{}px",
                                    either!(group.open || single_item, 36 * group.items.len(), 0),
                                ),
                                for item in group.items.iter() {
                                    if let link = item.link.clone() {
                                        ExpandingMenuItem {
                                            onclick: move |evt: MouseEvent| {
                                                evt.stop_propagation();
                                                fn_link_follow(link.clone());
                                            },
                                            icon: item.icon.to_owned(),
                                            text: item.label.to_owned(),
                                            selected: item.link == current_route,
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
                    if let mut count = 0 {
                        for group in c.groups.iter() {
                            for item in group.items.iter() {
                                if let link = item.link.clone() && item.label.to_lowercase().contains(&filter()) {
                                    ExpandingMenuItem {
                                        onclick: move |evt: MouseEvent| {
                                            evt.stop_propagation();
                                            fn_link_follow(link.clone());
                                        },
                                        text: item.label.to_owned(),
                                        selected: item.link == current_route,
                                    }
                                    {
                                        count += 1;
                                    }
                                }
                            }
                        }
                        if count == 0 {
                            div { class: static_concat!(Css::FLEX_CENTRE, Css::FLEX_COL),
                                p { "No results" }
                                div {
                                    class: static_concat!(Css::FLEX_CENTRE, Css::ICON, Css::MD),
                                    style: "background-color:unset",
                                    img {
                                        id: Css::ID_SNA,
                                        src: format!("{}#sna", LOGO_ASSET),
                                        onclick: move |_: MouseEvent| {
                                            js_system_canvas();
                                        },
                                    }
                                    i { "{MSG}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

const MSG: &str = {
    const fn _f(i: &[u8]) -> &str {
        let Ok(s) = std::str::from_utf8(i) else {
            unreachable!();
        };
        s
    }
    _f
}(&[
    0x53u8, 0x6eu8, 0x61u8, 0x6bu8, 0x65u8, 0x2eu8, 0x2eu8, 0x2eu8,
]);
