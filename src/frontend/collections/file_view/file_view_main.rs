use dioxus::{fullstack::Loader, prelude::*};
use gloo_timers::callback::Timeout;

use std::path;

use crate::{
    backend::api::{
        api_file_view::{
            fv_physical_files_in_dir, fv_virtual_delete, fv_virtual_files_in_dir, fv_virtual_icon,
            fv_virtual_new_dir, fv_virtual_rename, fv_working_dir,
        },
        api_settings_user::{api_add_fv_favourites, api_del_fv_favourites, api_get_fv_favourites},
        api_user::update_user,
    },
    either,
    frontend::{
        collections::file_view::file_view_breadcrumb::Breadcrumb,
        components::{context_menu::component::ContextMenu, dropdown::component::DropDown},
        css::Css,
        elements::{
            button::{Button, FakeButton},
            input::{Input, InputType},
            loading::Loading,
            menu_item::{MenuItem, MenuItemNested},
        },
        forms::components::dialog_field::DialogField,
        icons::Icons,
        id::Id,
        js::{js_hide_popover, js_show_context_menu, js_show_modal},
    },
    shared::{
        r#const::Const,
        models::{
            database::user::model_user::{FileTheme, RecordUserConfig},
            file_view::FileView,
        },
        validator::validators::Validators,
    },
    static_concat,
};

#[derive(Clone, PartialEq)]
enum DialogOperation {
    None,
    NewDir,
    Rename,
    //Delete,
}

#[derive(Props, PartialEq, Clone)]
pub struct FileViewerProps {
    #[props]
    is_virtual: bool,

    #[props(extends = button, extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
}

#[component]
pub fn FileViewer(props: FileViewerProps) -> Element {
    let mut current_path = use_signal(|| {
        either!(
            props.is_virtual,
            path::MAIN_SEPARATOR.to_string(),
            "".to_string()
        )
    });
    let mut dialog_input_value = use_signal(|| "".to_string());
    let mut dialog_operation = use_signal(|| DialogOperation::None);

    let mut current_user = use_context::<Loader<Option<RecordUserConfig>>>();

    let mut breadcrumbs = use_signal(move || Breadcrumb {
        current_index: (current_path()
            .chars()
            .filter(|c| *c == path::MAIN_SEPARATOR)
            .count()) as isize
            - 1,
        items_path: current_path(),
        items: Breadcrumb::create_tail(current_path(), path::MAIN_SEPARATOR),
    });

    let change_theme: Callback<FileTheme> = use_callback(move |theme: FileTheme| {
        if let Some(mut user) = current_user() {
            spawn(async move {
                user.file_theme = theme;
                if update_user(user.clone()).await.is_ok() {
                    current_user.set(Some(user));
                }
            });
        }
    });

    let update_current_path = use_callback(move |mut new_path: String| {
        if !new_path.ends_with(path::MAIN_SEPARATOR) {
            new_path.push(path::MAIN_SEPARATOR);
        }
        current_path.set(new_path.clone());
        breadcrumbs.write().update(new_path, path::MAIN_SEPARATOR);
    });

    let mut fetch_dir: Resource<FileView> = use_resource(move || async move {
        if props.is_virtual {
            fv_virtual_files_in_dir(current_path())
                .await
                .unwrap_or_default()
        } else {
            if current_path().is_empty() {
                update_current_path(fv_working_dir().await.unwrap_or_default());
            }
            fv_physical_files_in_dir(current_path()) // TODO this is called twice on first load
                .await
                .unwrap_or_default()
        }
    });

    let refresh: Callback = use_callback(move |()| {
        fetch_dir.clear();
        Timeout::new(
            333, // Prevent too fast refresh
            move || {
                fetch_dir.restart();
            },
        )
        .forget();
    });

    let new_dir = move |name: String| async move {
        match fv_virtual_new_dir(name, current_path()).await {
            Ok(added) => {
                if added {
                    fetch_dir.restart();
                } else {
                    error!("Failed to add");
                }
            }
            Err(e) => {
                error!("Failed to add {}", e);
            }
        }
    };

    let rename = move |name: String| async move {
        if let Some(dir) = fetch_dir()
            && let Some(change) = dir.children.iter().find(|d| d.is_selected)
        {
            match fv_virtual_rename(name, change.id).await {
                Ok(added) => {
                    if added {
                        fetch_dir.restart();
                    } else {
                        error!("Failed to rename");
                    }
                }
                Err(e) => {
                    error!("Failed to rename {}", e);
                }
            }
        }
    };

    let delete = move |id: i64| async move {
        match fv_virtual_delete(id).await {
            Ok(added) => {
                if added {
                    fetch_dir.restart();
                } else {
                    error!("Failed to delete");
                }
            }
            Err(e) => {
                error!("Failed to delete {}", e);
            }
        }
    };

    let change_icon = move |icon: &'static str, id: i64| async move {
        match fv_virtual_icon(icon.to_string(), id).await {
            Ok(added) => {
                if added {
                    fetch_dir.with_mut(|opt_f| {
                        if let Some(fv) = opt_f
                            && let Some(selected) = fv.selected_mut()
                        {
                            selected.icon = icon.to_string(); // No need to refetch
                        }
                    });
                } else {
                    error!("Failed to rename");
                }
            }
            Err(e) => {
                error!("Failed to rename {}", e);
            }
        }
    };

    let mut select_item = move |index: usize, force: bool| {
        fetch_dir.with_mut(|opt_f| {
            if let Some(fv) = opt_f {
                fv.select_single_item(index, force);
            }
        });
    };

    let context_menu_id = either!(
        props.is_virtual,
        Id::FileViewerContextMenuVirtual,
        Id::FileViewerContextMenuPhysical
    );

    let auxiliary = rsx! {
        MenuItem {
            text: "New Folder",
            icon: Icons::DIR_PLUS,
            onclick: move |_evt: Event<MouseData>| async move {
                dialog_operation.set(DialogOperation::NewDir);
                dialog_input_value.write().clear();
                js_show_modal(Id::FileViewerDialog.as_str());
            },
        }
    };

    rsx! {
        if let file_theme = current_user().unwrap_or_default().file_theme {
            div { class: Css::FILE_VIEWER,
                TopTools {
                    is_virtual: props.is_virtual,
                    file_theme,
                    current_path,
                    update_current_path,
                    change_theme,
                    breadcrumbs,
                    refresh,
                    auxiliary: auxiliary.clone(),
                }
                match &*fetch_dir.read_unchecked() {
                    Some(dir) => {
                        rsx! {
                            if let Some(_found_dir) = &dir.current_dir {
                                div {
                                    class: Css::FILE_VIEWER_TABLE_CONTAINER,
                                    oncontextmenu: move |evt: MouseEvent| {
                                        evt.prevent_default();
                                        js_show_context_menu(context_menu_id.as_str(), &evt);
                                    },
                                    if props.is_virtual {
                                        ContextMenu { anchor_id: &Id::FileViewerContextMenuVirtual,
                                            {auxiliary}
                                            MenuItem {
                                                text: "Rename",
                                                icon: Icons::EDIT,
                                                onclick: move |_evt: Event<MouseData>| async move {
                                                    dialog_operation.set(DialogOperation::Rename);
                                                    if let Some(dir) = fetch_dir.value()() &&
                                                       let Some(selected)  = dir.selected() {
                                                        js_show_modal(Id::FileViewerDialog.as_str());
                                                        dialog_input_value.set(selected.file_name.clone());
                                                    }
                                                },
                                            }
                                            MenuItem {
                                                text: "Delete",
                                                icon: Icons::X_MARK,
                                                onclick: move |_evt: Event<MouseData>| async move {
                                                    js_hide_popover(Id::FileViewerContextMenuVirtual.as_str_postfix());
                                                    if let Some(dir) = fetch_dir.value()()
                                                    && let Some(selected) = dir.selected()
                                                    {
                                                        delete(selected.id).await;
                                                    }
                                                },
                                            }
                                            if let Some(selected) = dir.selected() && selected.is_dir && let id = selected.id {
                                                hr {}
                                                MenuItemNested {
                                                    anchor_id: &Id::FileViewerContextMenuVirtualIcons,
                                                    text: "Icon",
                                                    icon: Icons::SANDPIT,
                                                    div { class: Css::FOLDER_ICONS,
                                                        for folder_ico in Const::FOLDER_ICONS {
                                                            img {
                                                                class: [Css::HEADER_DROPDOWN, either!(folder_ico == selected.icon, Css::SELECTED, "")]
                                                                    .concat(),
                                                                src: format!("{}#{}", file_theme.as_file_theme(), folder_ico),
                                                                title: folder_ico,
                                                                onclick: move |_| async move { change_icon(folder_ico, id).await },
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        DialogField {
                                            id: &Id::FileViewerDialog,
                                            label: match dialog_operation() {
                                                DialogOperation::NewDir => "New Folder Name",
                                                DialogOperation::Rename => "Rename Folder",
                                                _ => "",
                                            },
                                            value: dialog_input_value,
                                            validator: Validators::virtual_dir_name(
                                                dir
                                                    .children
                                                    .iter()
                                                    .filter(|d| d.is_dir)
                                                    .map(|d| d.file_name.clone())
                                                    .collect(),
                                            ),
                                            on_save: use_callback(move |value: String| {
                                                spawn(async move {
                                                    match dialog_operation() {
                                                        DialogOperation::NewDir => new_dir(value).await,
                                                        DialogOperation::Rename => rename(value).await,
                                                        _ => {}
                                                    }
                                                });
                                            }),
                                        }
                                    } else {
                                        ContextMenu { anchor_id: &Id::FileViewerContextMenuPhysical,
                                            p { "{props.is_virtual}" }
                                            p { "item" }
                                            p { "item" }
                                            p { "item" }
                                            p { "item" }
                                            p { "item" }
                                            p { "item" }
                                            p { "item" }
                                        }
                                    }

                                    table {
                                        tr {
                                            th { "File" }
                                            th { "Size" }
                                            th { "Modified" }
                                        }
                                        for (index , child) in dir.children.clone().iter().enumerate() {
                                            if let is_dir = child.is_dir && let move_path = child.file_name.clone() {
                                                tr {
                                                    class: either!(child.is_selected, Css::SELECTED, ""),
                                                    ondoubleclick: move |_| {
                                                        if is_dir {
                                                            update_current_path(format!("{}{}", current_path(), move_path));
                                                        }
                                                    },
                                                    onclick: move |_| {
                                                        select_item(index, false);
                                                    },
                                                    oncontextmenu: move |_| {
                                                        select_item(index, true);
                                                    },
                                                    td {
                                                        div { class: [Css::FLEX_ROW, Css::FLEX_ALIGN_CENTRE, Css::GAP_S].concat(),
                                                            img {
                                                                class: Css::MD,
                                                                src: format!("{}#{}", file_theme.as_file_theme(), child.icon),
                                                            }
                                                            span { "{child.file_name}" }
                                                        }
                                                    }
                                                    td { "{child.file_size_pretty}" }
                                                    td { "{child.modified}" }
                                                }
                                            }
                                        }
                                    }
                                }
                                if dir.children.is_empty() {
                                    h2 { "Directory is empty" }
                                }
                            } else {
                                h2 { "Failed find dir" }
                            }
                        }
                    }
                    None => rsx! {
                        Loading {}
                    },
                }
            }
        }
        Debug { current_path: current_path(), breadcrumb: breadcrumbs() }
    }
}

#[component]
fn TopTools(
    is_virtual: bool,
    file_theme: FileTheme,
    current_path: Signal<String>,
    update_current_path: Callback<String>,
    change_theme: Callback<FileTheme>,
    breadcrumbs: Signal<Breadcrumb>,
    refresh: Callback,
    auxiliary: Element,
) -> Element {
    let mut path_favs = use_loader(move || api_get_fv_favourites(is_virtual))?;

    let mut show_edit = use_signal(|| false);
    let mut edit_path = use_signal(|| current_path());

    let str_cat = |path: &mut String, add: &String| -> String {
        path.push_str(add);
        if *add != path::MAIN_SEPARATOR.to_string() {
            path.push(path::MAIN_SEPARATOR);
        }
        path.to_string()
    };

    let add_fav = move || async move {
        let new_path = current_path();
        if path_favs().iter().find(|p| p.path == new_path).is_none() {
            match api_add_fv_favourites(new_path, is_virtual).await {
                Ok(added) => {
                    if added {
                        path_favs.restart();
                    } else {
                        error!("Failed to add fav");
                    }
                }
                Err(e) => {
                    error!("Failed to add fav {}", e);
                }
            }
        }
    };

    let del_fav = move |id: i64| async move {
        match api_del_fv_favourites(id, is_virtual).await {
            Ok(added) => {
                if added {
                    path_favs.restart();
                } else {
                    error!("Failed to delete fav");
                }
            }
            Err(e) => {
                error!("Failed to delete fav {}", e);
            }
        }
    };

    rsx! {
        if let index = breadcrumbs().current_index && let mut trail_paths = "".to_string() {
            div { class: [Css::FILE_VIEWER_BREADCRUMB, Css::GAP_S].concat(),
                Button {
                    icon: Icons::DIR_UP,
                    onclick: move |_| {
                        update_current_path(breadcrumbs().get_parent_dir(path::MAIN_SEPARATOR));
                    },
                }
                div {
                    if show_edit() {
                        Input {
                            type_: InputType::Text,
                            oninput: move |evt: Event<FormData>| {
                                edit_path.set(evt.value());
                            },
                            onkeydown: move |evt: Event<KeyboardData>| {
                                if evt.code() == Code::Enter {
                                    update_current_path(edit_path());
                                    show_edit.set(false);
                                } else if evt.code() == Code::Escape {
                                    show_edit.set(false);
                                }
                            },
                            onmounted: move |element: Event<MountedData>| async move {
                                let _ = element.set_focus(true).await;
                            },
                            value: edit_path(),
                        }
                    } else {
                        for (i , item) in breadcrumbs().items.iter().enumerate() {
                            if let p = str_cat(&mut trail_paths, item) {
                                Button {
                                    text: item,
                                    primary: i as isize == index,
                                    onclick: move |_evt: MouseEvent| {
                                        update_current_path(p.clone());
                                    },
                                }
                            }
                        }
                    }
                }
                Button {
                    icon: either!(show_edit(), Icons::CHECK, Icons::EDIT),
                    primary: show_edit(),
                    onclick: move |_| async move {
                        if show_edit() {
                            show_edit.set(false);
                            update_current_path(edit_path()); // When check fetch dir
                        } else {
                            show_edit.set(true);
                            edit_path.set(current_path());
                        }
                    },
                }
                span {
                    DropDown {
                        anchor_id: either!(
                            is_virtual, & Id::FileViewerSettingsAnchorVirtual, &
                            Id::FileViewerSettingsAnchorPhysical
                        ),
                        anchor: rsx! {
                            FakeButton { icon: Icons::COG }
                        },
                        MenuItemNested {
                            anchor_id: either!(
                                is_virtual, & Id::FileViewerFavouritesVirtual, & Id::FileViewerFavouritesPhysical
                            ),
                            text: "Favourites",
                            icon: Icons::STAR,
                            MenuItem {
                                text: "Add current".to_string(),
                                icon: Icons::SAVE,
                                onclick: move |_evt: Event<MouseData>| async move {
                                    add_fav().await;
                                },
                            }
                            if let fav_paths = path_favs() {
                                if !fav_paths.is_empty() {
                                    hr {}
                                }
                                for fav_path in fav_paths {
                                    MenuItem {
                                        text: fav_path.path.clone(),
                                        onclick: move |_evt: Event<MouseData>| {
                                            update_current_path(fav_path.path.clone());
                                        },
                                        if let fav_id = fav_path.id {
                                            span {
                                                class: static_concat!(
                                                    Css::ICON, Css::SM, Icons::X_MARK, Css::FLOAT_RIGHT, Css::ICON_LIST_BTN
                                                ),
                                                title: "Delete",
                                                onclick: move |evt: Event<MouseData>| async move {
                                                    evt.stop_propagation(); // Stop call parent onclick above
                                                    del_fav(fav_id).await;
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if is_virtual {
                            {auxiliary}
                            hr {}
                        }
                        MenuItemNested {
                            anchor_id: either!(is_virtual, & Id::FileViewerThemeVirtual, & Id::FileViewerThemePhysical),
                            text: "Theme",
                            icon: Icons::CONTRAST,
                            if let themes = [
                                (FileTheme::Breeze, "Breeze"),
                                (FileTheme::Papirus, "Papirus"),
                                (FileTheme::Kora, "Kora"),
                            ]
                            {
                                for (theme , text) in themes {
                                    MenuItem {
                                        text,
                                        selected: file_theme == theme,
                                        icon: Icons::PALETTE,
                                        onclick: move |_evt: Event<MouseData>| async move {
                                            change_theme(theme);
                                        },
                                    }
                                }
                            }
                        }
                    }
                }
                Button {
                    icon: Icons::REFRESH,
                    onclick: move |_| {
                        refresh(());
                    },
                }
            }
        }
    }
}

#[cfg(debug_assertions)]
#[component]
fn Debug(current_path: ReadSignal<String>, breadcrumb: ReadSignal<Breadcrumb>) -> Element {
    use crate::frontend::components::header::{
        header_extra::HeaderExtraIcons, header_icon::HeaderIcon,
    };

    rsx! {
        HeaderExtraIcons {
            HeaderIcon { button_id: "dbg_btn", menu_id: "dbg_menu", icon: Icons::BUG,
                div { class: Css::DEBUG_MENU, style: "width:20rem",
                    h2 { margin: false, "Debug" }
                    p { "current_path: {current_path}" }
                    hr {}
                    p { "breadcrumb: {breadcrumb:?}" }
                }
            }
        }
    }
}

#[cfg(not(debug_assertions))]
#[component]
fn Debug(current_path: ReadSignal<String>, breadcrumb: ReadSignal<Breadcrumb>) -> Element {
    rsx! {} // Nothing for release build
}
