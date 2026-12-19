use dioxus::prelude::*;

use crate::{
    either,
    frontend::{css::Css, icons::Icons},
    static_concat,
};

#[allow(unused)]
#[derive(PartialEq)]
pub enum TextAreaResize {
    None,
    Both,
    Vertical,
    Horizontal,
}

impl TextAreaResize {
    pub const fn to_style(&self) -> &str {
        match self {
            TextAreaResize::None => "resize:none",
            TextAreaResize::Both => "resize:both",
            TextAreaResize::Vertical => "resize:vertical",
            TextAreaResize::Horizontal => "resize:horizontal",
        }
    }
}

#[derive(Props, PartialEq, Clone)]
pub struct TextAreaProps {
    #[props(default = "".into())]
    value: String,

    #[props(optional)]
    label: String,

    #[props(optional, default=&TextAreaResize::Both)]
    resize: &'static TextAreaResize,

    #[props(optional)]
    oninput: EventHandler<FormEvent>,

    #[props(optional)]
    validation: ReadSignal<Option<String>>,

    #[props(extends = textarea, extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
}

#[component]
pub fn TextArea(props: TextAreaProps) -> Element {
    rsx! {
        if let err = props.validation.as_ref().is_some() {
            div { class: Css::INPUT_CONTAINER,
                if !props.label.is_empty() {
                    label { "{props.label}:" }
                }
                label { class: Css::INPUT_WRAPPER,
                    textarea {
                        style: props.resize.to_style(),
                        class: [Css::INPUT, either!(err, Icons::ERROR, "")].concat(),
                        oninput: props.oninput,
                        value: props.value,
                        ..props.attributes,
                    }
                    div { class: Css::INPUT_MESSAGE,
                        "{props.validation.read().clone().unwrap_or_default()}"
                    }
                    div { class: static_concat!(Css::INPUT_ERROR_ICON, Css::ICON, Icons::WARNING) }
                }
            }
        }
    }
}
