use dioxus::prelude::*;

use crate::{
    backend::api::api_init::app_about,
    frontend::{components::card::Card, css::Css},
    shared::r#const::Const,
};

#[component]
pub fn About() -> Element {
    let about = use_loader(app_about)?;

    rsx! {
        Card {
            h2 { "{Const::APP_NAME}" }
            p { "Branch: {about().branch}" }
            p { "Commit Hash: {about().commit_hash_short}" }
            p { "Dirty: {about().dirty}" }
            p { "Build Type: {about().build_type}" }
            p { "Build Date: {about().build_date}" }
            p { "Tag: {about().tag}" }
        }
        br {}
        hr {}
        br {}
        div { class: Css::FLEX_COL,
            Card {
                h2 { "Dependencies" }
            }
            for dep in about().dependencies {
                Card {
                    b { "{dep.name}" }
                    p { "Version: {dep.version}" }
                    a {
                        class: Css::LINK,
                        href: "{dep.url}",
                        target: "_blank",
                        "{dep.url}"
                    }
                }
            }
        }
    }
}
