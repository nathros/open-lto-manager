#[non_exhaustive]
pub struct Const;

#[allow(unused)]
impl Const {
    pub const APP_NAME: &str = "Open LTO Manager";

    pub const GROUP_ANY: &str = "tape";
    pub const GROUP_ARCH: &str = "storage";
    pub const OS_RELEASE_FILE: &str = "/etc/os-release";
    pub const OS_GROUPS_FILE: &str = "/etc/group";

    pub const CODE_39_BARCODE_LEN: usize = 10; // Full length of LTO barcode (including start and end '*')
    // LTO useable length = len(10) -len(2)A -len(2)B = 6
    // A = start(*) and end(*), B = LTO designation
    pub const CODE_39_LTO_MAIN_LEN: usize = 8; // Full length of LTO barcode (excluding start and end '*')
    pub const CODE_39_LTO_USABLE_LEN: usize = 6; // Length of LTO barcode excluding tape designation eg, L7
    pub const CODE_39_LTO_DESIGNATION_LEN: usize = 2;
    pub const BARCODE_VALID_CHARS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 -$%./+*";
    pub const BARCODE_ALLOWED_CHARS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 -$%./+";

    pub const FILENAME_DISALLOW: &str = "/\0"; // Characters to disallow in filename, / and newline
    pub const FILENAME_MAX_LEN: usize = 255; // Max filename len
    pub const TEXT_FIELD_MAX_LEN: usize = 96; // Common max text field len
    pub const TEXT_AREA_MAX_LEN: usize = 1024; // Common max text area len

    // As defined in external/files.json and assets/files-${theme}.svg
    pub const FOLDER_DEFAULT: &str = "folder";
    pub const FOLDER_ROOT: &str = "folder-root";
    pub const FOLDER_DOCUMENT: &str = "folder-document";
    pub const FOLDER_NETWORK: &str = "folder-network";
    pub const FOLDER_ICONS: [&str; 28] = [
        Const::FOLDER_DEFAULT,
        "folder-black",
        "folder-brown",
        "folder-cyan",
        "folder-green",
        "folder-grey",
        "folder-magenta",
        "folder-orange",
        "folder-red",
        "folder-violet",
        "folder-yellow",
        Const::FOLDER_ROOT,
        "folder-activities",
        Const::FOLDER_DOCUMENT,
        "folder-download",
        "folder-favourite",
        "folder-game",
        "folder-html",
        "folder-home",
        "folder-locked",
        "folder-music",
        Const::FOLDER_NETWORK,
        "folder-picture",
        "folder-script",
        "folder-share",
        "folder-recent",
        "folder-unlocked",
        "folder-video",
    ];
}
