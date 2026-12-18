use dioxus::prelude::*;

use crate::{
    frontend::{
        collections::file_view::file_view_main::FileViewer,
        css::Css,
        icons::Icons,
        modules::tab::{Tab, TabLabel},
    },
    static_concat,
};

#[component]
pub fn AddJob2() -> Element {
    let options_tab = rsx! {
        p { "form" }
    };
    let files_tab = rsx! {
        div { class: static_concat!(Css::FLEX_ROW, Css::FILE_VIEWER_PAIR),
            FileViewer { is_virtual: false }
            FileViewer { is_virtual: true }
        }
    };

    rsx! {
        div { class: Css::FILL_SCREEN_CONTAINER,
            Tab {
                labels: vec![
                    TabLabel::new("Configuration", Some(Icons::COG)),
                    TabLabel::new("Select files", Some(Icons::BOOK)),
                ],
                grow_tabs: true,
                contents: vec![options_tab, files_tab],
            }
        }
    }
}
