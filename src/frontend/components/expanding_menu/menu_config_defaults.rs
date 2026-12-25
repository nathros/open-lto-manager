use crate::{
    frontend::{css::Css, icons::Icons},
    route::Route,
};

use super::menu_config::{ExpandingMenuConfig, ExpandingMenuItemConfig, MenuGroup};

impl ExpandingMenuConfig {
    pub fn default_aside(current_route: &String) -> ExpandingMenuConfig {
        // FIXME swap between library and jobs, icon wobble when only 1 child item in both
        ExpandingMenuConfig {
            enable_search: true,
            groups: vec![
                MenuGroup::new(
                    current_route,
                    "".to_string(),
                    "".to_string(),
                    vec![ExpandingMenuItemConfig {
                        icon: Icons::DASHBOARD.into(),
                        label: "Dashboard".to_string(),
                        link: Route::Dashboard {}.to_string(),
                    }],
                ),
                MenuGroup::new(
                    current_route,
                    Css::ICON_TAPE.into(),
                    "Library".to_string(),
                    vec![
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "View library".to_string(),
                            link: Route::ViewLibrary {}.to_string(),
                        },
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "Virtual filesystem".to_string(),
                            link: Route::VirtualFilesystem {}.to_string(),
                        },
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "Add tape".to_string(),
                            link: Route::Tape { id: (0) }.to_string(),
                        },
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "Generate LTO label".to_string(),
                            link: Route::GenLabel {}.to_string(),
                        },
                    ],
                ),
                MenuGroup::new(
                    current_route,
                    Icons::LIST.into(),
                    "Jobs".to_string(),
                    vec![
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "View jobs".to_string(),
                            link: Route::ViewJob {}.to_string(),
                        },
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "New backup job".to_string(),
                            link: Route::AddJob {}.to_string(),
                        },
                    ],
                ),
                MenuGroup::new(
                    current_route,
                    Icons::WARNING.into(),
                    "System".to_string(),
                    vec![
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "Show devices".to_string(),
                            link: Route::ShowDevices {}.to_string(),
                        },
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "Login sessions".to_string(),
                            link: Route::Sessions {}.to_string(),
                        },
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "Diagnostics".to_string(),
                            link: Route::Diagnostics {}.to_string(),
                        },
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "About".to_string(),
                            link: Route::About {}.to_string(),
                        },
                    ],
                ),
                #[cfg(debug_assertions)]
                MenuGroup::new(
                    current_route,
                    Icons::BUG.into(),
                    "Debug".to_string(),
                    vec![
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "Test".to_string(),
                            link: Route::Test {}.to_string(),
                        },
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "Show".to_string(),
                            link: Route::Show {}.to_string(),
                        },
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "Dev".to_string(),
                            link: Route::ShowDev {}.to_string(),
                        },
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "User".to_string(),
                            link: Route::DBUser {}.to_string(),
                        },
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "Type".to_string(),
                            link: Route::DBType {}.to_string(),
                        },
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "Tape".to_string(),
                            link: Route::DBTape {}.to_string(),
                        },
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "File".to_string(),
                            link: Route::DBFile {}.to_string(),
                        },
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "Job".to_string(),
                            link: Route::DBJob {}.to_string(),
                        },
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "Job Metadata".to_string(),
                            link: Route::DBJobMetaData {}.to_string(),
                        },
                    ],
                ),
                #[cfg(debug_assertions)]
                MenuGroup::new(
                    current_route,
                    Icons::SANDPIT.into(),
                    "Sandpit".to_string(),
                    vec![
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "Index".to_string(),
                            link: Route::Sandpit {
                                name: "".to_string(),
                            }
                            .to_string(),
                        },
                        ExpandingMenuItemConfig {
                            icon: "".to_string(),
                            label: "Showcase".to_string(),
                            link: Route::Sandpit {
                                name: "showcase".to_string(),
                            }
                            .to_string(),
                        },
                    ],
                ),
            ],
        }
    }
}
