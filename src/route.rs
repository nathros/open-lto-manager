use dioxus::prelude::*;

use crate::frontend::{
    components::header::header_base::Header,
    pages::{
        admin::about::About,
        admin::sessions::Sessions,
        dashboard::Dashboard,
        dbg::{
            db_dev::ShowDev, db_file::DBFile, db_job::DBJob, db_job_metadata::DBJobMetaData,
            db_tape::DBTape, db_type::DBType, db_user::DBUser, show_devices::ShowDevices,
        },
        job::{add_job::AddJob, view_job::ViewJob},
        library::{
            generate_label::GenLabel, tape::Tape, view_library::ViewLibrary,
            virtual_filesystem::VirtualFilesystem,
        },
        login::login_user::LoginUser,
        show::Show,
        system::diagnostics::Diagnostics,
        test::Test,
    },
    sandpit::index::Sandpit,
};

#[derive(Debug, Clone, Routable, PartialEq)]
pub enum Route {
    #[layout(Header)]
    #[route("/")]
    Dashboard {},

    #[route("/show")]
    Show {},

    #[route("/test")]
    Test {},

    #[route("/library/tape/:id")]
    Tape { id: i64 },
    #[route("/library/view")]
    ViewLibrary {},
    #[route("/library/generate/label")]
    GenLabel {},
    #[route("/library/virtual/filesystem")]
    VirtualFilesystem {},

    #[route("/jobs/view")]
    ViewJob {},
    #[route("/jobs/new/backup")]
    AddJob {},

    #[route("/admin/sessions")]
    Sessions {},
    #[route("/admin/About")]
    About {},

    #[route("/system/diagnostics")]
    Diagnostics {},

    // Debug only
    #[route("/show-dev")]
    ShowDevices {},

    #[route("/sandpit?:name")]
    Sandpit { name: String },

    #[route("/db-type")]
    DBType {},
    #[route("/db-user")]
    DBUser {},
    #[route("/db-job")]
    DBJob {},
    #[route("/db-job-meta")]
    DBJobMetaData {},
    #[route("/db-file")]
    DBFile {},
    #[route("/db-tape")]
    DBTape {},

    #[route("/dev")]
    ShowDev {},
    #[end_layout]
    // No layout
    #[route("/login")]
    LoginUser {},
}
