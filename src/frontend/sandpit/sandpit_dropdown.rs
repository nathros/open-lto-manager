use dioxus::prelude::*;

use crate::frontend::{
    components::dropdown::component::DropDown, elements::button::FakeButton, id::Id,
};

#[component]
pub fn SandpitDropDown() -> Element {
    rsx! {
        DropDown {
            anchor_id: &Id::DropDownSandpitSingleAnchor,
            anchor: rsx! {
                FakeButton { primary: true, text: "Click Single".to_string() }
            },
            p { "Content" }
        }
    }
}
