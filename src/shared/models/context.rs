use dioxus::prelude::*;

#[derive(Clone)]
pub struct GlobalContextError(pub Signal<String>);
