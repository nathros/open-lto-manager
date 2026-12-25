use enum_iterator::Sequence;

use crate::static_concat;

use super::css::Css;

#[derive(Sequence, PartialEq)]
pub enum Id {
    GlobalError,
    HeaderBaseAnchor1,
    HeaderBaseAnchor2,
    HeaderBaseAnchor3,
    HeaderNotificationIcon,
    HeaderInfoIcon,
    HeaderUserIcon,
    HeaderAccentIcon,
    HeaderIconIcon,
    HeaderThemeIcon,

    AccentPicker,

    FileViewerSettingsAnchorVirtual,
    FileViewerContextMenuVirtual,
    FileViewerContextMenuVirtualIcons,
    FileViewerThemeVirtual,
    FileViewerThemePhysical,
    FileViewerFavouritesVirtual,
    FileViewerFavouritesPhysical,
    FileViewerDialog,
    FileViewerSettingsAnchorPhysical,
    FileViewerContextMenuPhysical,

    GenerateLabelPresetMenu,
    GenerateLabelPresetDialog,

    DebugMenu,

    ModalJob,
    ModalSandpitError,
    ModalSandpitWarning,
    ModalSandpitInfo,
    ModalSandpitSuccess,
    ContextMenuSandpit,
    DropDownSandpitSingleAnchor,
}

impl Id {
    pub const fn as_str(&self) -> &str {
        match self {
            Id::GlobalError => "ge",
            Id::HeaderBaseAnchor1 => Css::HEADER_ANCHOR_BASE_1,
            Id::HeaderBaseAnchor2 => Css::HEADER_ANCHOR_BASE_2,
            Id::HeaderBaseAnchor3 => Css::HEADER_ANCHOR_BASE_3,
            Id::HeaderNotificationIcon => "h-not_i",
            Id::HeaderInfoIcon => "h-info_i",
            Id::HeaderUserIcon => "h-user_i",
            Id::HeaderAccentIcon => "h-acc_i",
            Id::HeaderIconIcon => "h-ico_i",
            Id::HeaderThemeIcon => "h-the_i",

            Id::AccentPicker => Css::ID_ACCENT_PICKER,

            Id::FileViewerSettingsAnchorVirtual => "fv-v-set",
            Id::FileViewerContextMenuVirtual => "fv-v-con",
            Id::FileViewerContextMenuVirtualIcons => "fv-v-ico",
            Id::FileViewerThemeVirtual => "fv-v-th",
            Id::FileViewerThemePhysical => "fv-p-th",
            Id::FileViewerFavouritesVirtual => "fv-v-fav",
            Id::FileViewerFavouritesPhysical => "fv-p-fav",
            Id::FileViewerDialog => "fv-v-dia",
            Id::FileViewerSettingsAnchorPhysical => "fv-p-set",
            Id::FileViewerContextMenuPhysical => "fv-p-con",

            Id::GenerateLabelPresetMenu => "gl-menu",
            Id::GenerateLabelPresetDialog => "gl-dia",

            Id::DebugMenu => "dbg_menu",

            Id::ModalJob => "modal-b_job",
            Id::ModalSandpitError => "modal-sandpit_e",
            Id::ModalSandpitWarning => "modal-sandpit_w",
            Id::ModalSandpitInfo => "modal-sandpit_i",
            Id::ModalSandpitSuccess => "modal-sandpit_s",
            Id::ContextMenuSandpit => "context-sandpit_s",
            Id::DropDownSandpitSingleAnchor => "sandpit-dropdown_a",
        }
    }

    // Can be used as second part of an Id pair, for anchors for example
    pub const fn as_str_postfix(&self) -> &str {
        const POSTFIX: &str = "_m";
        match self {
            Id::GlobalError => static_concat!(Id::GlobalError.as_str(), POSTFIX),
            Id::HeaderBaseAnchor1 => static_concat!(Id::HeaderBaseAnchor1.as_str(), POSTFIX),
            Id::HeaderBaseAnchor2 => static_concat!(Id::HeaderBaseAnchor2.as_str(), POSTFIX),
            Id::HeaderBaseAnchor3 => static_concat!(Id::HeaderBaseAnchor3.as_str(), POSTFIX),
            Id::HeaderNotificationIcon => {
                static_concat!(Id::HeaderNotificationIcon.as_str(), POSTFIX)
            }
            Id::HeaderInfoIcon => static_concat!(Id::HeaderInfoIcon.as_str(), POSTFIX),
            Id::HeaderUserIcon => static_concat!(Id::HeaderUserIcon.as_str(), POSTFIX),
            Id::HeaderAccentIcon => static_concat!(Id::HeaderAccentIcon.as_str(), POSTFIX),
            Id::HeaderIconIcon => static_concat!(Id::HeaderIconIcon.as_str(), POSTFIX),
            Id::HeaderThemeIcon => static_concat!(Id::HeaderThemeIcon.as_str(), POSTFIX),

            Id::AccentPicker => static_concat!(Id::AccentPicker.as_str(), POSTFIX),

            Id::FileViewerSettingsAnchorVirtual => {
                static_concat!(Id::FileViewerSettingsAnchorVirtual.as_str(), POSTFIX)
            }
            Id::FileViewerContextMenuVirtual => {
                static_concat!(Id::FileViewerContextMenuVirtual.as_str(), POSTFIX)
            }
            Id::FileViewerContextMenuVirtualIcons => {
                static_concat!(Id::FileViewerContextMenuVirtualIcons.as_str(), POSTFIX)
            }
            Id::FileViewerThemeVirtual => {
                static_concat!(Id::FileViewerThemeVirtual.as_str(), POSTFIX)
            }
            Id::FileViewerThemePhysical => {
                static_concat!(Id::FileViewerThemePhysical.as_str(), POSTFIX)
            }
            Id::FileViewerFavouritesVirtual => {
                static_concat!(Id::FileViewerFavouritesVirtual.as_str(), POSTFIX)
            }
            Id::FileViewerFavouritesPhysical => {
                static_concat!(Id::FileViewerFavouritesPhysical.as_str(), POSTFIX)
            }
            Id::FileViewerDialog => static_concat!(Id::FileViewerDialog.as_str(), POSTFIX),
            Id::FileViewerSettingsAnchorPhysical => {
                static_concat!(Id::FileViewerSettingsAnchorPhysical.as_str(), POSTFIX)
            }
            Id::FileViewerContextMenuPhysical => {
                static_concat!(Id::FileViewerContextMenuPhysical.as_str(), POSTFIX)
            }

            Id::GenerateLabelPresetMenu => {
                static_concat!(Id::GenerateLabelPresetMenu.as_str(), POSTFIX)
            }
            Id::GenerateLabelPresetDialog => {
                static_concat!(Id::GenerateLabelPresetDialog.as_str(), POSTFIX)
            }

            Id::DebugMenu => static_concat!(Id::DebugMenu.as_str(), POSTFIX),

            Id::ModalJob => static_concat!(Id::ModalJob.as_str(), POSTFIX),
            Id::ModalSandpitError => static_concat!(Id::ModalSandpitError.as_str(), POSTFIX),
            Id::ModalSandpitWarning => static_concat!(Id::ModalSandpitWarning.as_str(), POSTFIX),
            Id::ModalSandpitInfo => static_concat!(Id::ModalSandpitInfo.as_str(), POSTFIX),
            Id::ModalSandpitSuccess => static_concat!(Id::ModalSandpitSuccess.as_str(), POSTFIX),
            Id::ContextMenuSandpit => static_concat!(Id::ContextMenuSandpit.as_str(), POSTFIX),
            Id::DropDownSandpitSingleAnchor => {
                static_concat!(Id::DropDownSandpitSingleAnchor.as_str(), POSTFIX)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use enum_iterator::all;

    use super::Id;

    #[test]
    fn check_duplicates() {
        let enums = all::<Id>().collect::<Vec<Id>>();

        {
            // Check all as_str
            let all_str_vec: Vec<&str> = enums.iter().map(|f| f.as_str()).collect();
            let all_str_map: HashSet<&str> = HashSet::from_iter(all_str_vec.iter().cloned());
            assert!(
                all_str_map.len() == all_str_vec.len(),
                "Duplicate as_str() found"
            );
        }
        {
            // Check all as_str_postfix
            let all_str_vec: Vec<&str> = enums.iter().map(|f| f.as_str_postfix()).collect();
            let all_str_map: HashSet<&str> = HashSet::from_iter(all_str_vec.iter().cloned());
            assert!(
                all_str_map.len() == all_str_vec.len(),
                "Duplicate as_str_postfix() found"
            );
        }
        {
            // Check as_str and as_str_postfix for duplicates
            let all_str_vec: Vec<&str> = enums.iter().map(|f| f.as_str()).collect();
            let all_as_str_postfix_vec: Vec<&str> =
                enums.iter().map(|f| f.as_str_postfix()).collect();
            let mut all_map: HashSet<&str> = HashSet::from_iter(all_str_vec.iter().cloned());
            all_map.extend(all_as_str_postfix_vec.clone());
            //println!(
            //    "{} {} {}",
            //    all_str_vec.len(),
            //    all_as_str_postfix_vec.len(),
            //    all_map.len()
            //);
            assert!(
                all_map.len() == (all_str_vec.len() + all_as_str_postfix_vec.len()),
                "Duplicate between as_str() and as_str_postfix() found"
            );
        }
    }
}
