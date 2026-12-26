use rusqlite::{Connection, params};

use crate::{
    backend::database::tables::{
        job_metadata::table_job_metadata::TableJobMetadata,
        table::{RecordFill, RecordInsertBatch},
    },
    shared::models::database::{
        job::model_backup_job::BackupFile, job_metadata::model_job_metadata::JobMetadataKey,
    },
};

impl RecordInsertBatch<BackupFile> for TableJobMetadata<BackupFile> {
    fn insert_batch(db: &Connection, records: &[BackupFile]) -> Result<usize, rusqlite::Error> {
        let mut count = 0;
        for record in records {
            count += db.execute(
                "INSERT INTO job_metadata (
                    job_id,
                    key,
                    [index],
                    value)
                VALUES (
                    ?1,
                    ?2,
                    ?3,
                    ?4);",
                params![record.job_id, JobMetadataKey::BackupFile, 0, record],
            )?;
        }
        Ok(count)
    }
}

impl RecordFill<BackupFile> for TableJobMetadata<BackupFile> {
    fn fill(row: &rusqlite::Row<'_>, offset: usize) -> Result<BackupFile, rusqlite::Error> {
        let mut backup_file: BackupFile = row.get(offset + 2)?;
        backup_file.id = row.get(offset)?;
        backup_file.job_id = row.get(offset + 1)?;
        Ok(backup_file)
    }
}

impl TableJobMetadata<BackupFile> {
    pub fn get(db: &Connection, job_id: i64) -> Result<Vec<BackupFile>, rusqlite::Error> {
        db.prepare(
            "SELECT
                    id,
                    job_id,
                    value
                FROM
                    job_metadata
                WHERE
                    job_id = ?1 AND key = ?2",
        )?
        .query_map(params![job_id, JobMetadataKey::BackupFile], |row| {
            TableJobMetadata::<BackupFile>::fill(row, 0)
        })?
        .collect::<Result<Vec<BackupFile>, rusqlite::Error>>()
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        backend::database::{
            db::tests::create_test_database,
            tables::{
                job_metadata::table_job_metadata::TableJobMetadata, table::RecordInsertBatch,
            },
        },
        shared::models::database::job::model_backup_job::BackupFile,
    };

    #[test]
    fn suite() {
        let conn = create_test_database(true);

        // Check failure when inserting for invalid job_id
        let result = TableJobMetadata::<BackupFile>::insert_batch(
            &conn,
            &[BackupFile {
                id: 0,
                job_id: 99,
                source: "a".to_string(),
                dest_path: "b".to_string(),
                dest_name: "c".to_string(),
            }],
        );
        assert!(result.is_err());

        // Other tests are made in table_job_backup
    }
}
