use std::cmp::Ordering;

use chrono::{DateTime, Local};
use dioxus::fullstack::serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Deserialize, PartialEq, Clone)]
pub struct FileView {
    pub current_dir: Option<FileViewInfo>,
    pub children: Vec<FileViewInfo>,
}

#[derive(Debug, Default, Serialize, Deserialize, PartialEq, Clone)]
pub struct FileViewInfo {
    pub id: i64,
    pub is_selected: bool,
    pub is_dir: bool,
    pub file_name: String,
    pub file_size: i64,
    pub file_size_pretty: String,
    pub created: DateTime<Local>,
    pub modified: DateTime<Local>,
    pub icon: String,
    pub details: Option<FileViewDetails>,
}

#[derive(Debug, Default, Serialize, Deserialize, PartialEq, Clone)]
pub struct FileViewDetails {
    pub original_source: String,
    pub original_name: String,
}

impl FileViewDetails {
    pub fn new(original_source: String, original_name: String) -> FileViewDetails {
        FileViewDetails {
            original_source,
            original_name,
        }
    }
}

impl FileView {
    pub fn select_single_item(&mut self, index: usize, force: bool) {
        self.children.iter_mut().enumerate().for_each(|(i, f)| {
            if i == index {
                f.is_selected = if force { true } else { !f.is_selected };
            } else {
                f.is_selected = i == index;
            }
        });
    }

    pub fn selected(&self) -> Option<&FileViewInfo> {
        self.children.iter().find(|f| f.is_selected)
    }

    pub fn selected_mut(&mut self) -> Option<&mut FileViewInfo> {
        self.children.iter_mut().find(|f| f.is_selected)
    }
}

impl FileViewInfo {
    pub fn sort(children: &mut [FileViewInfo]) {
        children.sort_by(|a, b| {
            if a.is_dir == b.is_dir {
                a.file_name.cmp(&b.file_name)
            } else if a.is_dir {
                Ordering::Less // Directories at top
            } else {
                Ordering::Greater
            }
        });
    }

    pub fn pretty_size(file_size: i64) -> String {
        let mut size = file_size as f32;
        if size < 1024.0 {
            if size == 0.0 {
                return "empty".to_string();
            }
            return format!("{} bytes", file_size);
        }
        for unit in ["KB", "MB", "GB", "TB"] {
            size /= 1024.0;
            if size < 1024.0 {
                return format!("{:.2} {}", size, unit);
            }
        }
        format!("{:.2} TB", size)
    }

    #[cfg(feature = "server")]
    pub const fn default_dir_icon() -> &'static str {
        use crate::shared::r#const::Const;
        Const::FOLDER_DEFAULT
    }

    #[cfg(feature = "server")]
    fn dir_icon(icon: String) -> String {
        if icon.is_empty() {
            Self::default_dir_icon().to_string() // Default for dir
        } else {
            icon
        }
    }

    #[cfg(feature = "server")]
    fn file_icon(file_name: &String) -> String {
        use std::path::Path;
        Path::new(&file_name)
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
    }

    #[cfg(feature = "server")]
    pub fn get_icon(is_dir: bool, file_name: &String, icon: String) -> String {
        if is_dir {
            Self::dir_icon(icon)
        } else {
            Self::file_icon(file_name)
        }
    }

    #[cfg(feature = "server")]
    pub fn get_icon_default(is_dir: bool, file_name: &String) -> String {
        if is_dir {
            Self::default_dir_icon().to_string()
        } else {
            Self::file_icon(file_name)
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::shared::models::file_view::{FileView, FileViewInfo};

    #[test]
    fn check_pretty_size() {
        let test_data = [
            (0, "empty"),
            (888, "888 bytes"),
            (1024, "1.00 KB"),
            (1025, "1.00 KB"),
            (1099, "1.07 KB"),
            (1048576, "1.00 MB"),
            (345742486, "329.73 MB"),
            (1073741824, "1.00 GB"),
            (406643380416, "378.72 GB"),
            (1099511627776, "1.00 TB"),
            (1125899906842624, "1024.00 TB"), // No PB tape exists
            (9223372036854775807, "8388608.00 TB"),
        ];

        test_data.iter().for_each(|(size, str)| {
            assert_eq!(FileViewInfo::pretty_size(*size), str.to_string());
        });
    }

    #[test]
    fn default_folder_icon() {
        // As defined in sprite: external/files.json and assets/files-${theme}.svg
        assert_eq!(FileViewInfo::default_dir_icon(), "folder");
    }

    #[test]
    fn selected_item() {
        let mut file_view = FileView {
            current_dir: None,
            children: (0..8)
                .map(|i| FileViewInfo {
                    id: i,
                    is_selected: false,
                    is_dir: false,
                    file_name: format!("File {}", i),
                    file_size: i * 3,
                    ..Default::default()
                })
                .collect(),
        };
        assert_eq!(file_view.selected(), None);

        file_view.children.get_mut(3).unwrap().is_selected = true;
        assert!(file_view.selected().is_some());
    }
}
