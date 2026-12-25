use dioxus::prelude::*;

use crate::frontend::css::Css;

#[component]
pub fn HeaderExtraIcons(
    #[props(optional, default = 1)] position: usize,
    children: Element,
) -> Element {
    rsx! {
        div {
            class: format!(
                "{} {}-{}",
                Css::HEADER_ANCHOR_POSITION,
                Css::HEADER_ANCHOR_POSITION,
                position,
            ),
            {children}
        }
    }
}
