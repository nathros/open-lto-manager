use dioxus::prelude::*;

use crate::shared::{
    models::database::setting::{
        model_file_view_favourite::RecordFileViewFavourite,
        model_label_preset::{LabelOptions, RecordLabelPreset},
    },
    validator::validator_base::TValidator,
};

#[get("/api/label_preset", user_id: crate::backend::auth::UserIdSession)]
pub async fn get_user_preset() -> Result<Vec<RecordLabelPreset>> {
    use crate::backend::{
        database::db::DB, database::tables::setting::table_setting::TableSetting,
    };

    DB.with(
        |db| match TableSetting::<RecordLabelPreset>::get_all(db, user_id.0) {
            Ok(records) => Ok(records),
            Err(e) => Err(e)?,
        },
    )
}

#[post("/api/label_preset", user_id: crate::backend::auth::UserIdSession)]
pub async fn save_label_preset(name: String, options: LabelOptions) -> Result<bool> {
    use crate::{
        backend::database::{
            db::{DB, database_generic_error},
            tables::{setting::table_setting::TableSetting, table::RecordInsert},
        },
        shared::validator::validators::Validators,
    };

    // Duplicates handled by database unique check
    if let Some(error) = Validators::lto_label_preset_name(vec![]).validate(&name) {
        return Err(database_generic_error(error).into());
    }

    DB.with(|db| {
        match TableSetting::<RecordLabelPreset>::insert(
            db,
            &RecordLabelPreset {
                id: 0,
                user_id: user_id.0,
                name,
                options,
            },
        ) {
            Ok(record) => Ok(record > 1),
            Err(e) => Err(e)?,
        }
    })
}

#[post("/api/del_label_preset", user_id: crate::backend::auth::UserIdSession)]
pub async fn del_label_preset(id: i64) -> Result<bool> {
    use crate::{
        backend::{database::db::DB, database::tables::setting::table_setting::TableSetting},
        shared::models::database::setting::types_setting::SettingEmpty,
    };

    DB.with(
        |db| match TableSetting::<SettingEmpty>::delete_user_setting(db, id, user_id.0) {
            Ok(record) => Ok(record > 1),
            Err(e) => Err(e)?,
        },
    )
}

#[get("/api/fv/virtual/fav?is_virtual", user_id: crate::backend::auth::UserIdSession)]
pub async fn api_get_fv_favourites(is_virtual: bool) -> Result<Vec<RecordFileViewFavourite>> {
    use crate::backend::{
        database::db::DB, database::tables::setting::table_setting::TableSetting,
    };

    DB.with(|db| {
        match TableSetting::<RecordFileViewFavourite>::get_all(db, user_id.0, is_virtual) {
            Ok(records) => Ok(records),
            Err(e) => Err(e)?,
        }
    })
}

#[put("/api/fv/virtual/fav/add", user_id: crate::backend::auth::UserIdSession)]
pub async fn api_add_fv_favourites(path: String, is_virtual: bool) -> Result<bool> {
    use crate::backend::{
        database::db::DB, database::tables::setting::table_setting::TableSetting,
    };
    DB.with(|db| {
        match TableSetting::<RecordFileViewFavourite>::insert(db, user_id.0, path, is_virtual) {
            Ok(record) => Ok(record > 1),
            Err(e) => Err(e)?,
        }
    })
}

#[delete("/api/fv/virtual/fav", user_id: crate::backend::auth::UserIdSession)]
pub async fn api_del_fv_favourites(id: i64, is_virtual: bool) -> Result<bool> {
    use crate::backend::{
        database::db::DB, database::tables::setting::table_setting::TableSetting,
    };

    DB.with(|db| {
        match TableSetting::<RecordFileViewFavourite>::delete(db, user_id.0, id, is_virtual) {
            Ok(result) => Ok(result),
            Err(e) => Err(e)?,
        }
    })
}
