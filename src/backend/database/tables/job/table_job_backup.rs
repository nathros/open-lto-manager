use rusqlite::Connection;
use tracing::info;

use crate::{
    backend::database::tables::{
        job::table_job::TableJob,
        job_metadata::table_job_metadata::TableJobMetadata,
        table::{RecordInsert, RecordInsertBatch, RecordRead},
    },
    shared::models::database::job::model_backup_job::{BackupFile, RecordBackupJob},
};

/*impl RecordRead<RecordBackupJob> for TableJob<RecordBackupJob> {
    fn get(db: &Connection, record_id: i64) -> Result<RecordBackupJob, rusqlite::Error> {
        let job = TableJob::get(db, record_id)?;
        Ok(RecordBackupJob { job, files: vec![] })
    }
}*/

impl RecordInsert<RecordBackupJob> for TableJob<RecordBackupJob> {
    fn insert(db: &Connection, record: &RecordBackupJob) -> Result<i64, rusqlite::Error> {
        let job_id = TableJob::insert(db, &record.job)?;
        let mut files = record.files.clone(); // TODO avoid clone
        files.iter_mut().for_each(|f| f.job_id = job_id); // Set new job id
        TableJobMetadata::<BackupFile>::insert_batch(db, &files)?;
        Ok(job_id)
    }
}

/*impl RecordUpdate<RecordJob> for TableJob<RecordJob> {
    fn update(db: &Connection, record: &RecordJob) -> Result<usize, rusqlite::Error> {
        db.execute(
            "UPDATE job SET
                    user_id = ?1,
                    name = ?2,
                    job_type = ?3,
                    job_status = ?4,
                    start_time = ?5,
                    end_time = ?6,
                    comment = ?7
                WHERE id = ?8;",
            params![
                record.user_id,
                record.name,
                record.job_type,
                record.job_status,
                record.start_time,
                record.end_time,
                record.comment,
                record.id
            ],
        )
    }
}

impl RecordDelete<RecordJob> for TableJob<RecordJob> {
    fn delete(db: &Connection, record_id: i64) -> Result<usize, rusqlite::Error> {
        TableJobMetadata::delete_by_job(db, record_id)?;
        db.execute("DELETE FROM job WHERE id = ?1;", params![record_id])
    }
}

impl RecordFill<RecordBackupJob> for TableJob<RecordBackupJob> {
    fn fill(row: &rusqlite::Row<'_>, offset: usize) -> Result<RecordBackupJob, rusqlite::Error> {
        Ok(RecordBackupJob {
            id: row.get(offset)?,
            user_id: row.get(offset + 1)?,
            name: row.get(offset + 2)?,
            job_type: row.get(offset + 3)?,
            job_status: row.get(offset + 4)?,
            start_time: row.get(offset + 5)?,
            end_time: row.get(offset + 6)?,
            comment: row.get(offset + 7)?,
            files: vec![],
        })
    }
}*/

#[cfg(test)]
pub mod tests {
    use crate::backend::database::{
        db::tests::create_test_database, tables::job::table_job::tests::create_table,
    };

    #[test]
    fn suite() {
        let conn = create_test_database();
        create_table(&conn);
    }
}
