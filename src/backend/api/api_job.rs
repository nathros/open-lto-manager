use dioxus::prelude::*;

use crate::shared::models::database::job::{
    model_backup_job::RecordBackupJob, model_job::RecordJob,
};

#[get("/api/job/all",  user_id: crate::backend::auth::UserIdSession)]
pub async fn api_list_jobs() -> Result<Vec<RecordJob>> {
    use crate::backend::database::{db::DB, tables::job::table_job::TableJob};

    DB.with(|db| match TableJob::get_all(db, user_id.0) {
        Ok(records) => Ok(records),
        Err(e) => Err(e)?,
    })
}

#[post("/api/job/new_backup",  user_id: crate::backend::auth::UserIdSession)]
pub async fn api_new_backup(mut new_job: RecordBackupJob) -> Result<bool> {
    use crate::backend::database::{
        db::DB,
        tables::{job::table_job::TableJob, table::RecordInsert},
    };
    new_job.job.user_id = user_id.0;

    DB.with(
        |db| match TableJob::<RecordBackupJob>::insert(db, &new_job) {
            Ok(id) => Ok(id > 0),
            Err(e) => Err(e)?,
        },
    )
}

#[delete("/api/job", _user_id: crate::backend::auth::UserIdSession)]
pub async fn api_delete_job(job_id: i64) -> Result<usize> {
    use crate::backend::database::{
        db::DB,
        tables::{job::table_job::TableJob, table::RecordDelete},
    };

    DB.with(|db| match TableJob::delete(db, job_id) {
        Ok(records) => Ok(records),
        Err(e) => Err(e)?,
    })
}
