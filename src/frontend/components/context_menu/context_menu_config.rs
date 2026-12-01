use dioxus::prelude::*;

use crate::frontend::id::Id;

#[derive(Props, PartialEq, Clone)]
pub struct ContextMenuConfig {
    #[props]
    pub anchor_id: &'static Id,

    #[props]
    pub children: Element,
}
