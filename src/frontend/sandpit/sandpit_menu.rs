use dioxus::prelude::*;

use crate::{
    frontend::{
        components::expanding_menu::{
            component::ExpandingMenu,
            menu_config::{ExpandingMenuConfig, ExpandingMenuItemConfig, MenuGroup},
        },
        icons::Icons,
    },
    route::Route,
};

#[component]
pub fn SandpitMenu() -> Element {
    let config = use_signal(|| ExpandingMenuConfig {
        enable_search: true,
        groups: vec![
            MenuGroup {
                icon: Icons::ERROR.into(),
                label: "label 1".to_string(),
                open: false,
                items: vec![ExpandingMenuItemConfig {
                    icon: "".to_string(),
                    label: "inner 1.1".to_string(),
                    link: Route::Dashboard {}.to_string(),
                }],
            },
            MenuGroup {
                icon: Icons::SANDPIT.into(),
                label: "label 2".to_string(),
                open: false,
                items: vec![
                    ExpandingMenuItemConfig {
                        icon: "".to_string(),
                        label: "inner 2.1".to_string(),
                        link: Route::Dashboard {}.to_string(),
                    },
                    ExpandingMenuItemConfig {
                        icon: "".to_string(),
                        label: "inner 2.2".to_string(),
                        link: Route::Dashboard {}.to_string(),
                    },
                ],
            },
        ],
    });

    rsx! {
        div { style: "width: 15rem",
            ExpandingMenu { config, current_route: "".to_string() }
        }
    }
}
