use std::{collections::HashMap, path};

use dioxus::prelude::*;

use crate::{
    backend::api::api_job::api_new_backup,
    frontend::{
        collections::{
            file_view::file_view_main::FileViewer,
            message::{Message, MessageDetails},
        },
        components::card::Card,
        css::Css,
        elements::{
            button::Button,
            heading::H2,
            input::{Input, InputType},
            text_area::{TextArea, TextAreaResize},
        },
        icons::Icons,
        level::Level,
        modules::tab::{Tab, TabLabel},
        utils::function::{fn_api_bool_response, fn_link_follow},
    },
    route::Route,
    shared::{
        r#const::Const,
        models::{
            context::GlobalContextError,
            database::job::{
                model_backup_job::{BackupFile, RecordBackupJob},
                model_job::{JobType, RecordJob},
            },
            file_view::{FileViewDetails, FileViewInfo},
        },
        validator::{
            validator_base::{TValidator, Validator},
            validator_field::ValidatorField,
        },
    },
    static_concat,
};

#[component]
pub fn AddJob() -> Element {
    let global_error = use_context::<GlobalContextError>();
    let mut job = use_signal(|| RecordJob::blank(JobType::Backup));

    let mut files_source: Signal<HashMap<String, Vec<FileViewInfo>>> =
        use_signal(|| HashMap::new());
    let mut files_dest: Signal<HashMap<String, Vec<FileViewInfo>>> = use_signal(|| HashMap::new());
    let mut files_selected: Signal<Vec<BackupFile>> = use_signal(|| vec![]);
    let mut total_selected_size = use_signal(|| 0_i64);

    let mut recreate_files_selected = move || {
        let mut selected: Vec<BackupFile> = vec![];
        let mut total_size = 0;
        for (path, dest_list) in files_dest() {
            for file in dest_list {
                if let Some(details) = file.details {
                    total_size += file.file_size;
                    selected.push(BackupFile {
                        id: 0,
                        job_id: 0,
                        source: [details.original_source, details.original_name].concat(),
                        dest_path: path.clone(),
                        dest_name: file.file_name,
                    });
                } else {
                    warn!("recreate_files_selected has missing details: {:?}", file);
                }
            }
        }
        total_selected_size.set(total_size);
        files_selected.set(selected);
    };

    let path_virtual = use_signal(|| path::MAIN_SEPARATOR.to_string());
    let path_physical = use_signal(|| "".to_string());

    let mut job_name_validator = ValidatorField::new(
        Validator::<String>::create()
            .with_max_length(Const::TEXT_FIELD_MAX_LEN)
            .with_not_empty(),
    );
    let mut job_comment_validator = ValidatorField::new(
        Validator::<String>::create().with_max_length(Const::TEXT_AREA_MAX_LEN),
    );

    let (form_invalid, job_name_validator_result, job_comment_validator_result) =
        use_memo(move || {
            let tmp = job();
            let mut form_invalid = false;

            form_invalid |= job_name_validator.validate(&tmp.name);
            form_invalid |= job_comment_validator.validate(&tmp.comment);
            form_invalid |= files_selected().is_empty();

            (
                form_invalid,
                job_name_validator.result,
                job_comment_validator.result,
            )
        })();

    let add_file_physical = use_callback(move |file: FileViewInfo| {
        if let Some(ref check_details) = file.details {
            files_source.with_mut(|file_map| {
                let path = path_physical();
                if let Some(children) = file_map.get_mut(&path) {
                    if children
                        .iter()
                        .find(|f| f.file_name == file.file_name)
                        .is_none()
                    {
                        let mut file_copy = file.clone();
                        file_copy.is_selected = false; // As had focus, now reset
                        children.push(file_copy);
                    }
                } else {
                    file_map.insert(path, vec![file.clone()]);
                }
            });

            files_dest.with_mut(|file_map| {
                let path = path_virtual();
                if file_map
                    .iter()
                    .find(|fm| {
                        fm.1.iter()
                            .find(|f| {
                                if let Some(ref detail) = f.details {
                                    detail.original_name == check_details.original_name
                                        && detail.original_source == check_details.original_source
                                } else {
                                    false
                                }
                            })
                            .is_some()
                    })
                    .is_none()
                {
                    if let Some(children) = file_map.get_mut(&path) {
                        children.push(file.clone());
                    } else {
                        file_map.insert(path, vec![file.clone()]);
                    }
                } else {
                    warn!(
                        "add_file_physical skipped as already exist in files_dest: {:?}",
                        file
                    );
                }
            });
            recreate_files_selected();
        } else {
            warn!(
                "add_file_physical skipped with no FileViewDetails: {:?}",
                file
            );
        }
    });

    let remove_file = use_callback(move |file: FileViewInfo| {
        if let Some(ref check_details) = file.details {
            files_dest.with_mut(|file_map| remove_file_from_map(file_map, check_details));
            files_source.with_mut(|file_map| remove_file_from_map(file_map, check_details));
            recreate_files_selected();
        }
    });

    let submit = move |_event: Event<MouseData>| async move {
        fn_api_bool_response(
            "Save new backup job",
            global_error.0,
            move || {
                api_new_backup(RecordBackupJob {
                    job: job(),
                    files: files_selected(),
                })
            },
            move || fn_link_follow(Route::ViewJob {}.to_string()),
        )
        .await;
    };

    let options_tab = rsx! {
        div { class: static_concat!(Css::FLEX_COL, Css::FLEX_ALIGN_LEFT),
            Card {
                form { class: [Css::FORM_GRID, Css::MD].concat(),
                    Input {
                        type_: InputType::Text,
                        label: "Name".to_string(),
                        oninput: move |evt: Event<FormData>| {
                            job.write().name = evt.value();
                        },
                        validation: job_name_validator_result,
                        value: job().name,
                    }
                    Input {
                        type_: InputType::Datetimelocal,
                        label: "Schedule".to_string(),
                        oninput: move |evt: Event<FormData>| {
                            // 2026-12-12T15:24
                            job.write().name = evt.value();
                        },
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
                    if files_selected().is_empty() {
                        Message {
                            details: MessageDetails {
                                level: Level::Error,
                                text: "No files selected".to_string(),
                            },
                            small: true,
                        }
                    } else {
                        Message {
                            details: MessageDetails {
                                level: Level::Info,
                                text: format!("Total size: {}", FileViewInfo::pretty_size(total_selected_size())),
                            },
                            small: true,
                        }
                    }
                    Button {
                        r#type: "button",
                        primary: true,
                        disabled: form_invalid,
                        onclick: submit,
                        text: "Add",
                    }
                }
            }
            Card { top_padding: false,
                H2 { margin: true, "Selected files" }
                if let files = files_selected() {
                    if files.is_empty() {
                        p { "Empty" }
                    } else {
                        table {
                            tr {
                                th { "Source file" }
                                th { "Designation file" }
                            }
                            for fs in files {
                                tr {
                                    td { "{fs.source}" }
                                    td { "{fs.dest_path}{fs.dest_name}" }
                                }
                            }
                        }
                    }
                }
            }
            if cfg!(debug_assertions) {
                Card { top_padding: false,
                    H2 { margin: true, "Debug source map" }
                    for (path , children) in files_source() {
                        b { "{path}" }
                        for child in children {
                            br {}
                            i { "{child:?}" }
                        }
                        hr {}
                    }
                }
                Card { top_padding: false,
                    H2 { margin: true, "Debug dest map" }
                    for (path , children) in files_dest() {
                        b { "{path}" }
                        for child in children {
                            br {}
                            i { "{child:?}" }
                        }
                        hr {}
                    }
                }
            }
        }
    };
    let files_tab = rsx! {
        div { class: static_concat!(Css::FLEX_ROW, Css::FILE_VIEWER_PAIR),
            FileViewer {
                is_virtual: false,
                path: path_physical,
                enable_selection: true,
                add_file: add_file_physical,
                remove_file,
                selected: files_source,
            }
            FileViewer {
                is_virtual: true,
                path: path_virtual,
                enable_selection: true,
                remove_file,
                selected: files_dest,
            }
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

fn remove_file_from_map(
    file_map: &mut HashMap<String, Vec<FileViewInfo>>,
    check_details: &FileViewDetails,
) {
    file_map.iter_mut().for_each(|(_, child)| {
        child.retain_mut(|c| {
            if let Some(ref child_details) = c.details {
                !(*child_details == *check_details)
            } else {
                true
            }
        });
    });
}
