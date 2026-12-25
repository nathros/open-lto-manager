use dioxus::fullstack::serde::{Deserialize, Serialize};
#[cfg(feature = "server")]
use rusqlite::{
    ToSql,
    types::{FromSql, FromSqlError, FromSqlResult, ValueRef},
};

#[cfg(feature = "server")]
use crate::backend::database::db::database_generic_error;
use crate::shared::models::database::job::model_job::RecordJob;

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct RecordBackupJob {
    pub job: RecordJob,
    pub files: Vec<BackupFile>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct BackupFile {
    pub id: i64,
    pub job_id: i64,
    pub source: String,
    pub dest_path: String,
    pub dest_name: String,
}

#[cfg(feature = "server")]
impl ToSql for BackupFile {
    fn to_sql(&self, assign: rusqlite::types::Assign) -> rusqlite::Result<()> {
        assign.assign_transient_text(self.sql_str())
    }
}

#[cfg(feature = "server")]
impl FromSql for BackupFile {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_str() {
            Ok(str) => {
                let mut split = str.split("\n");
                if let Some(source) = split.next()
                    && let Some(dest_path) = split.next()
                    && let Some(dest_name) = split.next()
                    && split.next().is_none()
                {
                    return Ok(BackupFile {
                        id: 0,
                        job_id: 0,
                        source: source.to_string(),
                        dest_path: dest_path.to_string(),
                        dest_name: dest_name.to_string(),
                    });
                }
                FromSqlResult::Err(FromSqlError::Other(Box::new(database_generic_error(
                    format!("Failed to parse BackupFile from database: {}", str),
                ))))
            }
            Err(e) => FromSqlResult::Err(e),
        }
    }
}

#[cfg(feature = "server")]
impl BackupFile {
    pub fn sql_str(&self) -> String {
        [
            self.source.as_str(),
            self.dest_path.as_str(),
            self.dest_name.as_str(),
        ]
        .join("\n")
    }
}

#[cfg(test)]
mod tests {
    use rusqlite::types::{FromSql, FromSqlResult, ValueRef};

    use crate::shared::models::database::job::model_backup_job::BackupFile;

    #[test]
    fn backup_file_deserialise() {
        // OK
        let sql_str = "123\nabc\nZZZ";
        let val_ref = ValueRef::Text(sql_str.as_bytes());
        let result: FromSqlResult<BackupFile> = FromSql::column_result(val_ref);
        assert_eq!(
            result.unwrap(),
            BackupFile {
                id: 0,
                job_id: 0,
                source: "123".to_string(),
                dest_path: "abc".to_string(),
                dest_name: "ZZZ".to_string(),
            }
        );

        // Errors
        [
            "123\nabc",         // Too few
            "",                 // Empty
            "123\nabc\nBBB\ns", // Too many
        ]
        .iter()
        .for_each(|sql_str| {
            let val_ref = ValueRef::Text(sql_str.as_bytes());
            let result: FromSqlResult<BackupFile> = FromSql::column_result(val_ref);
            assert!(result.is_err());
        });
    }

    #[test]
    fn backup_file_serialise() {
        // reference.to_sql() can no longer be used with rusqlite 0.44.0 or newer
        assert_eq!(
            BackupFile {
                id: 0,
                job_id: 0,
                source: "123".to_string(),
                dest_path: "abc".to_string(),
                dest_name: "ZZZ".to_string(),
            }
            .sql_str(),
            "123\nabc\nZZZ"
        )
    }
}
