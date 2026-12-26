use rusqlite::Connection;

use crate::{
    backend::database::tables::{
        job::table_job::TableJob,
        job_metadata::table_job_metadata::TableJobMetadata,
        table::{RecordInsert, RecordInsertBatch},
    },
    shared::models::database::job::{
        model_backup_job::{BackupFile, RecordBackupJob},
        model_job::RecordJob,
    },
};

impl RecordInsert<RecordBackupJob> for TableJob<RecordBackupJob> {
    fn insert(db: &Connection, record: &RecordBackupJob) -> Result<i64, rusqlite::Error> {
        let job_id = TableJob::insert(db, &record.job)?;
        let mut files = record.files.clone(); // TODO avoid clone
        files.iter_mut().for_each(|f| f.job_id = job_id); // Set new job id
        TableJobMetadata::<BackupFile>::insert_batch(db, &files)?;
        Ok(job_id)
    }
}

impl TableJob<RecordBackupJob> {
    fn get(
        db: &Connection,
        record_id: i64,
        user_id: i64,
    ) -> Result<RecordBackupJob, rusqlite::Error> {
        let job = TableJob::<RecordJob>::get(db, record_id, user_id)?;
        Ok(RecordBackupJob {
            files: TableJobMetadata::<BackupFile>::get(db, job.id)?,
            job,
        })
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
    use chrono::Local;

    use crate::{
        backend::database::{
            db::tests::{any_user, create_test_database},
            tables::{job::table_job::TableJob, table::RecordInsert},
        },
        shared::models::database::job::{
            model_backup_job::{BackupFile, RecordBackupJob},
            model_job::{JobStatus, JobType, RecordJob},
        },
    };

    #[test]
    fn suite() {
        let conn = create_test_database(true);

        let user = any_user(&conn);

        let mut backup_job_insert = RecordBackupJob {
            job: RecordJob {
                id: 0,
                user_id: user.id,
                name: "test name".to_string(),
                job_type: JobType::Backup,
                job_status: JobStatus::InProgress,
                start_time: Local::now(),
                end_time: Local::now(),
                comment: "comment data".to_string(),
            },
            files: vec![BackupFile {
                id: 1,
                job_id: 1, // Filled later when RecordJob is inserted
                source: "source file path".to_string(),
                dest_path: "destination file path".to_string(),
                dest_name: "file name".to_string(),
            }],
        };

        let insert_result = TableJob::<RecordBackupJob>::insert(&conn, &backup_job_insert);
        let insert_id = insert_result.unwrap();
        backup_job_insert.job.id = insert_id; // Set to newly inserted id

        let backup_job_fetch = TableJob::<RecordBackupJob>::get(&conn, insert_id, user.id).unwrap();
        assert_eq!(backup_job_insert, backup_job_fetch);
    }
}
