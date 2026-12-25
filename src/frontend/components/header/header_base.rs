use dioxus::{fullstack::FullstackContext, prelude::*};

#[cfg(all(feature = "auto_login", debug_assertions))]
use crate::backend::api::api_login::api_login_bypass;

use crate::{
    Route,
    backend::api::{api_login::api_current_user, api_logout::api_logout, api_user::update_user},
    frontend::{
        assets::{
            ICONS_ASSET_ICONOIR, ICONS_ASSET_REMIX, ICONS_ASSET_SARGAM_LINE, ICONS_ASSET_TABLER,
            LOGO_ASSET,
        },
        collections::message::{Message, MessageDetails},
        components::{
            expanding_menu::{component::ExpandingMenu, menu_config::ExpandingMenuConfig},
            header::header_icon::HeaderIcon,
            main_body::MainBody,
        },
        css::Css,
        elements::{
            input::InputType,
            menu_item::{MenuItem, MenuItemLink, MenuItemNested},
        },
        icons::Icons,
        id::Id,
        js::js_hide_popover,
        level::Level,
        modules::modal::Modal,
        pages::login::login_user::LoginUser,
    },
    shared::{
        r#const::Const,
        href::Href,
        models::{
            context::GlobalContextError,
            database::user::model_user::{
                ACCENT_BLUE, ACCENT_GREEN, ACCENT_RED, ACCENT_STANDARD, ColourMode, IconTheme,
            },
        },
    },
    static_concat,
};

fn error_handler(err: ErrorContext) -> Element {
    let mut msg = MessageDetails::default();
    if let Some(e) = err.error() {
        let http_error = FullstackContext::commit_error_status(e);
        match http_error.status {
            StatusCode::NOT_FOUND => msg.text = "404 - Page not found".to_string(),
            StatusCode::UNAUTHORIZED => {
                msg.text = "401 - Unauthorized".to_string();
                msg.level = Level::Warning;
            }
            StatusCode::INTERNAL_SERVER_ERROR => {
                msg.text = "500 - Internal Server Error".to_string();
            }
            _ => msg.text = "An unknown error occurred".to_string(),
        }
    }
    //let cloned_errors = err.clone(); // Clear on load
    //use_effect(move || {
    //    cloned_errors.clear_errors();
    //    error!("clear");
    //});
    rsx! {
        Message { details: msg }
        p { "-- Refresh needed --" }
        button {
            onclick: move |_| {
                err.clear_errors();
            },
            "Retry"
        }
    }
}

#[component]
pub fn Header() -> Element {
    let mut current_user = use_loader(api_current_user)?;
    use_context_provider(|| current_user); // Global user state for user

    let error_sig = use_signal(|| "".to_string());
    let global_error = use_context_provider(|| GlobalContextError(error_sig)); // Global user state for user

    #[cfg(all(feature = "auto_login", debug_assertions))]
    {
        let mut skip = use_signal(|| false);
        if !skip() && current_user().is_none() {
            spawn(async move {
                // TODO fix called twice
                if api_login_bypass().await.is_ok() {
                    skip.set(true);
                    current_user.restart();
                }
            });
        }
    }

    let change_theme = move |theme: ColourMode| async move {
        if let Some(mut user) = current_user() {
            user.system_theme = theme;
            if update_user(user.clone()).await.is_ok() {
                current_user.set(Some(user));
            }
        }
    };
    let change_accent = move |colour: String| async move {
        if let Some(mut user) = current_user() {
            user.accent_colour = colour.clone().to_string();
            if update_user(user.clone()).await.is_ok() {
                current_user.set(Some(user));
            }
        }
    };
    let change_icon = move |icon: IconTheme| async move {
        if let Some(mut user) = current_user() {
            user.icon_theme = icon;
            if update_user(user.clone()).await.is_ok() {
                current_user.set(Some(user));
            }
        }
    };

    let route = use_route::<Route>();
    let route_str = route.to_string();
    let mut last_route_str = use_signal(|| route.to_string());
    let mut aside_config = use_signal(|| ExpandingMenuConfig::default_aside(&route_str));
    if last_route_str() != route_str {
        last_route_str.set(route_str.clone());
        aside_config.set(ExpandingMenuConfig::default_aside(&route_str)); // TODO fix Menu is rendered twice on route change
    }

    rsx! {
        if let user = current_user().unwrap_or_default() {
            MainBody { user: user.clone(),
                Modal {
                    id: &Id::GlobalError,
                    level: Level::Error,
                    message: global_error.0,
                }
                if current_user().is_some() {
                    aside { class: Css::MAIN_ASIDE,
                        ExpandingMenu { config: aside_config, current_route: route_str }
                    }
                    header { class: Css::MAIN_HEADER,
                        div { class: Css::MAIN_HEADER_LOGO, "{Const::APP_NAME}" }

                        button {
                            id: Id::HeaderBaseAnchor3.as_str(),
                            class: Css::HIDDEN_BUTTON_ANCHOR,
                        } // Anchor for more Icons if needed
                        button {
                            id: Id::HeaderBaseAnchor2.as_str(),
                            class: Css::HIDDEN_BUTTON_ANCHOR,
                        } // Anchor for more Icons if needed
                        button {
                            id: Id::HeaderBaseAnchor1.as_str(),
                            class: Css::HIDDEN_BUTTON_ANCHOR,
                        } // Anchor for more Icons if needed

                        HeaderIcon { // TODO use DropDown component
                            button_id: Id::HeaderNotificationIcon.as_str(),
                            menu_id: Id::HeaderNotificationIcon.as_str_postfix(),
                            icon: Icons::NOTIFICATION,
                            MenuItem { text: "..." }
                        }

                        HeaderIcon {
                            button_id: Id::HeaderInfoIcon.as_str(),
                            menu_id: Id::HeaderInfoIcon.as_str_postfix(),
                            icon: Icons::INFO,
                            MenuItem {
                                text: "Docs",
                                icon: Icons::BOOK,
                                onclick: move |_evt: Event<MouseData>| async move {
                                    js_hide_popover(Id::HeaderInfoIcon.as_str_postfix());
                                    let _ = document::eval("alert('Not ready yet');").await;
                                },
                            }
                            MenuItemLink {
                                text: "GitHub",
                                link: Href::GITHUB,
                                new_tab: true,
                                icon_style: format!("mask-image:url({}#github)", LOGO_ASSET),
                                onclick: move |_evt: Event<MouseData>| async move {
                                    js_hide_popover(Id::HeaderInfoIcon.as_str_postfix()); // FIXME does not close
                                },
                            }
                            MenuItemLink {
                                text: "Bug report",
                                link: Href::GITHUB_REPORT,
                                new_tab: true,
                                icon: Icons::BUG,
                                onclick: move |_evt: Event<MouseData>| {
                                    js_hide_popover(Id::HeaderInfoIcon.as_str_postfix()); // FIXME
                                },
                            }
                        }

                        HeaderIcon {
                            button_id: Id::HeaderUserIcon.as_str(),
                            menu_id: Id::HeaderUserIcon.as_str_postfix(),
                            icon: Icons::USER,
                            div { class: static_concat!(Css::ICON_LIST_ITEM, Css::HEADER_USER),
                                "{user.username}"
                            }

                            MenuItemLink {
                                text: "Account",
                                link: Route::DBUser {}.to_string(),
                                icon: Icons::USER,
                                onclick: move |_evt: Event<MouseData>| {
                                    js_hide_popover(Id::HeaderUserIcon.as_str_postfix()); // FIXME
                                },
                            }
                            MenuItemNested {
                                anchor_id: &Id::HeaderAccentIcon,
                                text: "Accent",
                                icon: Icons::PALETTE,
                                if let colour_options = [
                                    (ACCENT_STANDARD, "Standard"),
                                    (ACCENT_RED, "Red"),
                                    (ACCENT_GREEN, "Green"),
                                    (ACCENT_BLUE, "Blue"),
                                ]
                                {
                                    for (accent , text) in colour_options {
                                        MenuItem {
                                            text,
                                            icon: Css::HEADER_COL,
                                            icon_style: ["background-color:", accent].concat(),
                                            selected: user.accent_colour == accent,
                                            onclick: move |_evt: Event<MouseData>| async move {
                                                change_accent(accent.into()).await;
                                            },
                                        }
                                    }
                                    MenuItem {
                                        text: "Custom",
                                        icon: static_concat!(Css::HEADER_COL, Css::RAINBOW),
                                        selected: colour_options.iter().filter(|(accent, _)| user.accent_colour == *accent).count()
                                            == 0,
                                        input {
                                            id: Css::ID_ACCENT_PICKER,
                                            r#type: InputType::Colour.to_string(),
                                            oninput: move |evt| async move {
                                                evt.stop_propagation();
                                                change_accent(evt.value()).await;
                                            },
                                            value: user.accent_colour.clone(),
                                        }
                                    }
                                }
                            }

                            MenuItemNested {
                                anchor_id: &Id::HeaderIconIcon,
                                text: "Icons",
                                icon: Icons::SANDPIT,
                                for (theme , theme_name , asset) in [
                                    (IconTheme::Tabler, "Tabler", ICONS_ASSET_TABLER),
                                    (IconTheme::Remix, "Remix", ICONS_ASSET_REMIX),
                                    (IconTheme::Iconoir, "Iconoir", ICONS_ASSET_ICONOIR),
                                    (IconTheme::Sargam, "Sargam", ICONS_ASSET_SARGAM_LINE),
                                ]
                                {
                                    MenuItem {
                                        text: theme_name,
                                        icon: Css::HEADER_COL,
                                        icon_style: format!("mask-image:url({}#sandpit)", asset),
                                        selected: user.icon_theme == theme,
                                        onclick: move |_evt: Event<MouseData>| async move {
                                            change_icon(theme).await;
                                        },
                                    }
                                }
                            }

                            MenuItemNested {
                                anchor_id: &Id::HeaderThemeIcon,
                                text: "Theme",
                                icon: Icons::CONTRAST,
                                for (colour_mode , colour_name , icon) in [
                                    (ColourMode::System, "System", Icons::SYSTEM),
                                    (ColourMode::Light, "Light", Icons::LIGHT),
                                    (ColourMode::Dark, "Dark", Icons::DARK),
                                ]
                                {
                                    MenuItem {
                                        text: colour_name,
                                        icon,
                                        selected: user.system_theme == colour_mode,
                                        onclick: move |_evt: Event<MouseData>| async move {
                                            change_theme(colour_mode).await;
                                        },
                                    }
                                }
                            }

                            hr {}

                            MenuItemLink {
                                text: "Log out",
                                link: Route::LoginUser {}.to_string(),
                                icon: Icons::LOGOUT,
                                onclick: move |_evt: Event<MouseData>| async {
                                    let _ = api_logout().await;
                                },
                            }
                        }
                    }

                    ErrorBoundary { handle_error: error_handler, Outlet::<Route> {} }
                } else {
                    ErrorBoundary { handle_error: error_handler,
                        LoginUser {
                            success_signal: move |_| async move {
                                current_user.restart();
                            },
                        }
                    }
                }
            }
        }
    }
}
