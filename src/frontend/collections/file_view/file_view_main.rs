use dioxus::{fullstack::Loader, prelude::*};
use gloo_timers::callback::Timeout;

use std::{collections::HashMap, path};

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
        utils::function::{fn_api_bool_response, fn_is_enter, fn_is_escape},
    },
    shared::{
        r#const::Const,
        models::{
            context::GlobalContextError,
            database::user::model_user::{FileTheme, RecordUserConfig},
            file_view::{FileView, FileViewDetails, FileViewInfo},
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

    #[props(optional)]
    enable_selection: bool,

    #[props(optional)]
    path: Option<Signal<String>>,

    #[props(optional, default = use_signal(|| HashMap::new()))]
    selected: ReadSignal<HashMap<String, Vec<FileViewInfo>>>,

    #[props(optional)]
    add_file: Callback<FileViewInfo>,

    #[props(optional)]
    remove_file: Callback<FileViewInfo>,

    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
}

#[component]
pub fn FileViewer(props: FileViewerProps) -> Element {
    let global_error = use_context::<GlobalContextError>();
    let mut current_path = match props.path {
        Some(p) => p,
        None => use_signal(|| {
            either!(
                props.is_virtual,
                path::MAIN_SEPARATOR.to_string(),
                "".to_string()
            )
        }),
    };
    let current_selected = props.selected;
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

    let combine_dir_and_selected_virtual = move |file_view: &mut FileView, fetch_path: String| {
        if let Some(this_dir) = current_selected.cloned().get(&fetch_path) {
            for selected_child in this_dir {
                file_view.children.push(selected_child.clone());
            }
        }
    };

    let combine_dir_and_selected_physical = move |file_view: &mut FileView, fetch_path: String| {
        file_view
            .children
            .iter_mut()
            .for_each(|child| child.details = None); // Reset

        let cs = current_selected.cloned();
        let empty_vec = vec![];
        let this_dir = cs.get(&fetch_path).unwrap_or(&empty_vec);

        this_dir.iter().for_each(|selected_child| {
            if let Some(update) = file_view
                .children
                .iter_mut()
                .find(|f| f.file_name == selected_child.file_name)
            {
                update.details = selected_child.details.clone();
            }
        });
    };

    let mut fetch_dir: Resource<FileView> = use_resource(move || async move {
        let mut fetch_path = current_path();
        if props.is_virtual {
            let mut result = fv_virtual_files_in_dir(fetch_path.clone())
                .await
                .unwrap_or_default();
            combine_dir_and_selected_virtual(&mut result, fetch_path);
            result
        } else {
            if fetch_path.is_empty() {
                fetch_path = fv_working_dir().await.unwrap_or_default();
                update_current_path(fetch_path.clone());
            }
            let mut result = fv_physical_files_in_dir(fetch_path.clone()) // TODO this is called twice on first load
                .await
                .unwrap_or_default();
            combine_dir_and_selected_physical(&mut result, fetch_path);
            result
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

    let new_dir_virtual = move |name: String| async move {
        fn_api_bool_response(
            "Create new directory",
            global_error.0,
            move || fv_virtual_new_dir(name.clone(), current_path()),
            move || fetch_dir.restart(),
        )
        .await;
    };

    let rename_virtual = move |name: String| async move {
        if let Some(dir) = fetch_dir()
            && let Some(change) = dir.children.iter().find(|d| d.is_selected)
        {
            let id = change.id;
            fn_api_bool_response(
                "Rename directory",
                global_error.0,
                move || fv_virtual_rename(name.clone(), id),
                move || fetch_dir.restart(),
            )
            .await;
        }
    };

    let delete_virtual = move |id: i64| async move {
        fn_api_bool_response(
            "Delete directory",
            global_error.0,
            move || fv_virtual_delete(id),
            move || fetch_dir.restart(),
        )
        .await;
    };

    let change_icon = move |icon: &'static str, id: i64| async move {
        fn_api_bool_response(
            "Change directory icon",
            global_error.0,
            move || fv_virtual_icon(icon.to_string(), id),
            move || {
                fetch_dir.with_mut(|opt_f| {
                    if let Some(fv) = opt_f
                        && let Some(selected) = fv.selected_mut()
                    {
                        selected.icon = icon.to_string(); // No need to refetch
                    }
                })
            },
        )
        .await;
    };

    let mut selected_file = use_signal(|| FileViewInfo::default());
    let mut selected_file_index = use_signal(|| 0);
    let mut select_item = move |index: usize, force: bool| {
        fetch_dir.with_mut(|opt_f| {
            if let Some(fv) = opt_f {
                if let Some(child) = fv.children.get(index) {
                    selected_file.set(child.clone());
                    selected_file_index.set(index);
                }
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
                            if let selected_list = props
                                .selected
                                .cloned()
                                .get(&current_path())
                                .unwrap_or(&vec![])
                            {
                                if dir.current_dir.is_none() && selected_list.is_empty() {
                                    h2 { "Failed to find directory" }
                                }
                                else if dir.children.is_empty() {
                                    h2 { "Directory is empty" }
                                } else {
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
                                                if let is_pending = selected_file().details.is_some() {
                                                    MenuItem {
                                                        text: either!(is_pending, "Remove", "Delete"),
                                                        icon: Icons::X_MARK,
                                                        onclick: move |_evt: Event<MouseData>| async move {
                                                            js_hide_popover(Id::FileViewerContextMenuVirtual.as_str_postfix());
                                                            if is_pending {
                                                                props.remove_file.call(selected_file());
                                                            } else {
                                                                if let Some(dir) = fetch_dir.value()()
                                                                && let Some(selected) = dir.selected()
                                                                {
                                                                    delete_virtual(selected.id).await;
                                                                }
                                                            }

                                                        },
                                                    }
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
                                                            DialogOperation::NewDir => new_dir_virtual(value).await,
                                                            DialogOperation::Rename => rename_virtual(value).await,
                                                            _ => {}
                                                        }
                                                    });
                                                }),
                                            }
                                        } else {
                                            ContextMenu { anchor_id: &Id::FileViewerContextMenuPhysical,
                                                MenuItem {
                                                    text: either!(selected_file().is_dir, "Add directory", "Add file"),
                                                    icon: either!(selected_file().is_dir, Icons::DIR_PLUS, Icons::FILE_PLUS),
                                                    onclick: move |_evt: Event<MouseData>| async move {
                                                        if let Some(file) = fetch_dir()
                                                            .unwrap_or_default()
                                                            .children
                                                            .get(selected_file_index())
                                                        {
                                                            let mut f = file.clone();
                                                            f.is_selected = false;
                                                            f.details = Some(
                                                                FileViewDetails::new(current_path(), file.file_name.clone()),
                                                            );
                                                            props.add_file.call(f);
                                                        }
                                                        js_hide_popover(Id::FileViewerContextMenuPhysical.as_str_postfix());
                                                    },
                                                }
                                            }
                                        }

                                        table {
                                            tr {
                                                th { "File" }
                                                th { "Size" }
                                                th { "Modified" }
                                            }
                                            for (index , child) in dir.children.clone().iter().enumerate() {
                                                if let is_dir = child.is_dir && let move_path = child.file_name.clone()
                                                    && let is_pending = child.details.is_some()
                                                {
                                                    tr {
                                                        class: [
                                                            either!(child.is_selected, Css::SELECTED, ""),
                                                            either!(is_pending, Css::FILE_VIEWER_PENDING_ROW, ""),
                                                        ]
                                                            .concat(),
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
                                }
                            }
                        }
                    }
                    None => rsx! {
                        Loading {}
                    },
                }
            }
        }
        if cfg!(debug_assertions) {
            Debug {
                is_virtual: props.is_virtual,
                current_path,
                breadcrumbs,
                selected_file,
                selected_file_index,
            }
        }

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
    let global_error = use_context::<GlobalContextError>();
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
            fn_api_bool_response(
                "Add new favourite",
                global_error.0,
                move || api_add_fv_favourites(new_path.clone(), is_virtual),
                move || path_favs.restart(),
            )
            .await;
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
                                if fn_is_enter(&evt) {
                                    update_current_path(edit_path());
                                    show_edit.set(false);
                                } else if fn_is_escape(&evt) {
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
fn Debug(
    is_virtual: bool,
    current_path: ReadSignal<String>,
    breadcrumbs: ReadSignal<Breadcrumb>,
    selected_file: ReadSignal<FileViewInfo>,
    selected_file_index: ReadSignal<usize>,
) -> Element {
    use crate::frontend::components::header::{
        header_extra::HeaderExtraIcons, header_icon::HeaderIconDebug,
    };
    let menu_text = either!(is_virtual, "virtual", "physical");
    let button_id = either!(is_virtual, "v-dbg_btn", "p-dbg_btn");
    let menu_id = either!(is_virtual, "v-dbg_menu", "p-dbg_menu");
    let position = either!(is_virtual, 1_usize, 2_usize);

    rsx! {
        HeaderExtraIcons { position,
            HeaderIconDebug { button_id, menu_id, icon: Icons::BUG,
                div { class: Css::DEBUG_MENU, style: "width:20rem",
                    h2 { margin: false, "{menu_text} debug" }
                    p { "current_path: {current_path}" }
                    p { "breadcrumbs: {breadcrumbs:?}" }
                    p { "selected_file: {selected_file:?}" }
                    p { "selected_file_index: {selected_file_index:?}" }
                }
            }
        }
    }
}
