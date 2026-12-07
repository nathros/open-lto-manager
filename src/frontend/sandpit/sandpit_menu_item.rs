use dioxus::prelude::*;

use crate::{
    frontend::{
        components::expanding_menu::expanding_menu_item::ExpandingMenuItem, css::Css, icons::Icons,
        utils::function::fn_link,
    },
    route::Route,
    static_concat,
};

#[component]
pub fn SandpitMenuItem() -> Element {
    rsx! {
        div { class: Css::FLEX_ROW,
            section {
                class: static_concat!(Css::FLEX_COL, Css::NO_GAP),
                style: "width: 20rem",
                ExpandingMenuItem { text: "Menu item 1" }
                ExpandingMenuItem { text: "Menu item 2 (selected)", selected: true }
                ExpandingMenuItem {
                    text: "Menu item 3 (has child)",
                    children: rsx! {
                        b { "child" }
                    },
                }
                ExpandingMenuItem {
                    text: "Menu item 4 (link)",
                    onclick: fn_link(Route::Dashboard {}.to_string()),
                }
            }
            section {
                class: static_concat!(Css::FLEX_COL, Css::NO_GAP),
                style: "width: 20rem",
                ExpandingMenuItem { icon: Icons::USER, text: "Menu item 1" }
                ExpandingMenuItem {
                    icon: Icons::LOGOUT,
                    text: "Menu item 2 (selected)",
                    selected: true,
                }
                ExpandingMenuItem {
                    icon: Icons::PALETTE,
                    text: "Menu item 3 (has child)",
                    children: rsx! {
                        b { "child" }
                    },
                }
                ExpandingMenuItem {
                    icon: Icons::WARNING,
                    text: "Menu item 4 (link)",
                    onclick: fn_link(Route::Dashboard {}.to_string()),
                }
            }
        }
    }
}
