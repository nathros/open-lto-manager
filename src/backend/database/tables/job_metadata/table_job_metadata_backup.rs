use rusqlite::{Connection, params};

use crate::{
    backend::database::tables::{
        job_metadata::table_job_metadata::TableJobMetadata, table::RecordInsertBatch,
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

#[cfg(test)]
mod tests {
    use crate::backend::database::{
        db::tests::create_test_database,
        tables::job_metadata::table_job_metadata::tests::create_table,
    };

    #[test]
    fn suite() {
        let conn = create_test_database();
        create_table(&conn);
    }
}
