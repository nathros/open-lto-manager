use dioxus::prelude::info;
use rusqlite::{Connection, Error, ffi, params};
use std::{
    io::ErrorKind,
    sync::{LazyLock, Mutex},
};

use crate::{
    backend::{
        database::tables::{
            file::table_file::TableFile,
            job::table_job::TableJob,
            job_metadata::table_job_metadata::TableJobMetadata,
            manufacturer::table_manufacturer::TableManufacturer,
            setting::table_setting::TableSetting,
            table::{RecordUpdate, TableCreate, TableUpdate},
            tape::table_tape::TableTape,
            tape_type::table_tape_type::TableTapeType,
            user::table_user::TableUser,
        },
        env::{get_database_file, get_database_path},
    },
    shared::models::database::setting::{
        model_setting::RecordMisc,
        types_setting::{SettingEmpty, SettingTableVersion},
    },
};

const DB_VERSION_LATEST: i64 = 0;

fn database_init(conn: rusqlite::Connection) -> Result<rusqlite::Connection, String> {
    let current_database_version: i64;

    match TableUser::create_table(&conn) {
        Ok(created) => {
            if created {
                info!("TableUser created");
            }
            match TableSetting::create_table(&conn) {
                Ok(created) => {
                    if created {
                        match TableSetting::<SettingEmpty>::new_table_init(&conn, DB_VERSION_LATEST)
                        {
                            Ok(_) => current_database_version = DB_VERSION_LATEST,
                            Err(e) => {
                                return Err(format!("Failed to init settings table {}", e));
                            }
                        }
                    } else {
                        // If TableSetting does not exist then this a brand new database
                        match TableSetting::<RecordMisc<SettingTableVersion>>::get(&conn) {
                            Ok(v) => current_database_version = v.data,
                            Err(e) => return Err(format!("Failed to get table version {}", e)),
                        };
                    }
                }
                Err(e) => return Err(format!("TableVersion creation error {}", e)),
            }
        }
        Err(e) => return Err(format!("TableUser creation error {}", e)),
    }

    info!(
        "Database version: {}, latest is: {}",
        current_database_version, DB_VERSION_LATEST
    );

    type CreateTableFn = dyn Fn(&Connection) -> Result<bool, Error>;
    type UpdateTableFn = dyn Fn(&Connection, i64) -> Result<bool, Error>;
    let tables: Vec<(&str, &CreateTableFn, &UpdateTableFn)> = vec![
        (
            "TableUser",
            &|_| -> Result<bool, Error> { Ok(false) }, // Already created
            &TableUser::update_table,
        ),
        (
            "TableManufacturer",
            &TableManufacturer::create_table,
            &TableManufacturer::update_table,
        ),
        (
            "TableTapeType",
            &TableTapeType::create_table,
            &TableTapeType::update_table,
        ),
        (
            "TableTape",
            &TableTape::create_table,
            &TableTape::update_table,
        ),
        (
            "TableFile",
            &TableFile::create_table,
            &TableFile::update_table,
        ),
        ("TableJob", &TableJob::create_table, &TableJob::update_table),
        (
            "TableJobMetadata",
            &TableJobMetadata::create_table,
            &TableJobMetadata::update_table,
        ),
    ];

    // Create tables and update them if needed
    for (table_name, create_fn, update_fn) in tables.iter() {
        match create_fn(&conn) {
            Ok(created) => {
                if created {
                    info!("{} created", table_name);
                }
                match update_fn(&conn, current_database_version) {
                    Ok(updated) => {
                        if updated {
                            info!("{} updated to v{}", table_name, DB_VERSION_LATEST);
                        }
                    }
                    Err(e) => return Err(format!("{} update error {}", table_name, e)),
                }
            }
            Err(e) => return Err(format!("{} creation error {}", table_name, e)),
        }
    }

    if current_database_version != DB_VERSION_LATEST {
        match TableSetting::<RecordMisc<SettingTableVersion>>::update(
            &conn,
            &DB_VERSION_LATEST.into(),
        ) {
            Ok(_) => info!(
                "Upgraded table from {} to {}",
                current_database_version, DB_VERSION_LATEST
            ),
            Err(e) => {
                return Err(format!(
                    "Failed table upgrade from {} to {}, {}",
                    current_database_version, DB_VERSION_LATEST, e
                ));
            }
        }
    }

    Ok(conn)
}

pub fn create_database(db_path: String) -> Result<rusqlite::Connection, String> {
    if let Err(e) = std::fs::create_dir_all(&db_path)
        && e.kind() != ErrorKind::AlreadyExists
    {
        return Err(format!("Failed to create database dir: {}", e));
    }
    let db_file = get_database_file(&db_path);
    static FIRST_RUN: Mutex<bool> = Mutex::new(true);

    match rusqlite::Connection::open(&db_file) {
        Ok(conn) => match FIRST_RUN.lock() {
            Ok(mut guard) => {
                info!(
                    "New database connection from thread: {:?}",
                    std::thread::current().id()
                );
                if enable_fk_constraints(&conn).expect("Foreign key constraints") != 0 {
                    unreachable!("Set foreign key constraints should return 0");
                }
                if *guard {
                    *guard = false;
                    info!("Open database at path: {}", db_file);
                    database_init(conn)
                } else {
                    Ok(conn)
                }
            }
            Err(e) => Err(format!("Failed to get database init lock: {}", e)),
        },
        Err(e) => Err(format!("Failed to open database: {}", e)),
    }
}

fn enable_fk_constraints(db: &Connection) -> Result<usize, rusqlite::Error> {
    db.execute("PRAGMA foreign_keys = ON", [])
}

pub fn backup_database(db: &Connection, path: String) -> Result<usize, rusqlite::Error> {
    db.execute("VACUUM main INTO ?1", params![path])
}

pub fn sqlite_version(db: &Connection) -> Result<String, rusqlite::Error> {
    db.prepare("select sqlite_version()")?
        .query_one([], |row| row.get::<usize, String>(0))
}

pub fn database_generic_error(error: String) -> rusqlite::Error {
    rusqlite::Error::SqliteFailure(ffi::Error::new(1), Some(error)) // (1) SQLITE_ERROR
}

thread_local! {
    pub static DB: LazyLock<rusqlite::Connection> = LazyLock::new(|| {
        create_database(get_database_path()).expect("Attempt to open uninitialised database") // In separate function as rustfmt does not work inside this closure
    });
}

#[cfg(test)]
pub mod tests {

    use chrono::Local;
    use tempfile::tempdir;
    use uuid::Uuid;

    use crate::{
        backend::database::{
            db::{create_database, database_init, enable_fk_constraints, sqlite_version},
            tables::{
                table::RecordInsert, tape::table_tape::TableTape, user::table_user::TableUser,
            },
        },
        shared::models::database::{
            tape::model_tape::RecordTape,
            user::{
                model_user::{ColourMode, FileTheme, IconTheme, RecordUserConfig},
                model_user_sensitive::{HashAlgorithm, RecordUser},
            },
        },
    };

    pub fn create_test_database(init: bool) -> rusqlite::Connection {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        assert_eq!(enable_fk_constraints(&conn).unwrap(), 0);
        if init {
            database_init(conn).unwrap()
        } else {
            conn
        }
    }

    pub fn any_user(db: &rusqlite::Connection) -> RecordUserConfig {
        TableUser::<RecordUserConfig>::get_all(db)
            .unwrap()
            .first()
            .unwrap()
            .clone()
    }

    pub fn create_additional_user(db: &rusqlite::Connection) -> RecordUser {
        let mut new_user = RecordUser {
            id: 0,
            username: Uuid::new_v4().to_string(),
            description: "description".to_string(),
            hash: "#hash".to_string(),
            salt: "#salt".to_string(),
            algorithm: HashAlgorithm::latest(),
            enabled: true,
            created: Local::now(),
            language: 0,
            avatar: "".to_string(),
            system_theme: ColourMode::Dark,
            icon_theme: IconTheme::Tabler,
            file_theme: FileTheme::Breeze,
            accent_colour: "".to_string(),
        };
        new_user.id = TableUser::<RecordUser>::insert(db, &new_user).unwrap();
        new_user
    }

    // Expects TableTape to exist
    fn check_foreign_keys_constraints(db: &rusqlite::Connection) {
        assert_eq!(
            db.pragma_query_value(None, "foreign_keys", |row| {
                let foreign_keys_enabled: isize = row.get(0).unwrap();
                Ok(foreign_keys_enabled)
            })
            .unwrap(),
            1, // Enabled
            "Expected foreign keys constraints to be enabled"
        );
        // Try to insert record with bad foreign key
        let bad_record = RecordTape {
            manufacturer_id: 99999, // Not valid fk
            tape_type_id: 99999,    // Not valid fk
            ..RecordTape::default()
        };
        assert!(TableTape::insert(db, &bad_record).is_err());
        let insert_result = TableTape::insert(db, &bad_record);
        assert!(format!("{}", insert_result.unwrap_err()).contains("FOREIGN KEY"));
    }

    #[test]
    fn create_database_temp_memory() {
        let db = create_test_database(true);
        check_foreign_keys_constraints(&db);
    }

    #[test]
    fn create_database_file() {
        let tmp_dir = tempdir().unwrap();
        let path = tmp_dir.path().display().to_string();
        let db = create_database(path).unwrap();
        check_foreign_keys_constraints(&db);
    }

    #[test]
    fn check_sqlite_version() {
        let db = create_test_database(false);
        assert_eq!(sqlite_version(&db).unwrap(), "3.55.0");
    }
}
