use dioxus::prelude::*;

use crate::{
    frontend::{
        collections::file_view::file_view_main::FileViewer,
        components::card::Card,
        css::Css,
        elements::{
            button::Button,
            heading::H2,
            input::{Input, InputType},
            text_area::{TextArea, TextAreaResize},
        },
        icons::Icons,
        modules::tab::{Tab, TabLabel},
    },
    shared::{
        r#const::Const,
        models::database::job::model_job::{JobType, RecordJob},
        validator::{
            validator_base::{TValidator, Validator},
            validator_field::ValidatorField,
        },
    },
    static_concat,
};

#[component]
pub fn AddJob() -> Element {
    let mut job = use_signal(|| RecordJob::blank(JobType::Backup));
    let mut form_invalid: Signal<bool> = use_signal(|| true);

    let mut job_name_validator = ValidatorField::new(
        Validator::<String>::create()
            .with_max_length(Const::TEXT_FIELD_MAX_LEN)
            .with_not_empty(),
    );
    let mut job_comment_validator = ValidatorField::new(
        Validator::<String>::create().with_max_length(Const::TEXT_AREA_MAX_LEN),
    );

    let (job_name_validator_result, job_comment_validator_result) = use_memo(move || {
        let tmp = job();
        let mut invalid = false;

        invalid |= job_name_validator.validate(&tmp.name);
        invalid |= job_comment_validator.validate(&tmp.comment);

        form_invalid.set(invalid);

        (job_name_validator.result, job_comment_validator.result)
    })();

    let submit = move |_event: Event<MouseData>| async move {
        //api_new_backup()
    };

    let options_tab = rsx! {
        div { class: static_concat!(Css::FLEX_COL, Css::FLEX_ALIGN_LEFT),
            Card {
                form { class: Css::FORM_GRID,
                    Input {
                        type_: InputType::Text,
                        label: "Name".to_string(),
                        oninput: move |evt: Event<FormData>| {
                            job.write().name = evt.value();
                        },
                        validation: job_name_validator_result,
                        value: job().name,
                    }
                    TextArea {
                        label: "Comment".to_string(),
                        rows: 5,
                        oninput: move |evt: Event<FormData>| {
                            job.write().comment = evt.value();
                        },
                        resize: &TextAreaResize::Vertical,
                        validation: job_comment_validator_result,
                        value: job().comment,
                    }
                    Button {
                        r#type: "button",
                        primary: true,
                        disabled: form_invalid(),
                        onclick: submit,
                        text: "Add",
                    }
                }
            }
            Card {
                H2 { margin: true, "Selected files" }
                table {
                    tr {
                        th { "Source file" }
                        th { "Designation file" }
                    }
                }
            }
        }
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
