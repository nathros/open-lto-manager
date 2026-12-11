use rusqlite::{Connection, Row, params};

use crate::{
    backend::database::{db::database_generic_error, tables::setting::table_setting::TableSetting},
    shared::models::database::setting::{
        model_file_view_favourite::RecordFileViewFavourite, model_setting::SettingsKey,
        types_setting::SettingEmpty,
    },
};

impl TableSetting<RecordFileViewFavourite> {
    pub fn insert(
        db: &rusqlite::Connection,
        user_id: i64,
        path: String,
        is_virtual: bool,
    ) -> Result<i64, rusqlite::Error> {
        let index = Self::max_index(db, user_id, is_virtual)?;
        db.execute(
            TableSetting::<SettingEmpty>::INSERT_NO_NULLS,
            params![user_id, Self::settings_key(is_virtual), index, path],
        )?;
        Ok(db.last_insert_rowid())
    }

    pub fn update(
        db: &rusqlite::Connection,
        user_id: i64,
        record: RecordFileViewFavourite,
    ) -> Result<usize, rusqlite::Error> {
        db.execute(
            TableSetting::<SettingEmpty>::UPDATE_SECONDARY,
            params![record.index, record.id, user_id],
        )
    }

    pub fn delete(
        db: &rusqlite::Connection,
        user_id: i64,
        id: i64,
        is_virtual: bool,
    ) -> Result<bool, rusqlite::Error> {
        // Fetch all as with multiple tabs they may not have same state
        let mut index = 0;
        let mut current = Self::get_all(db, user_id, is_virtual)?;
        current.retain_mut(|e| {
            if e.id == id {
                false // Remove this
            } else {
                e.index = index; // Update index
                index += 1;
                true // Keep
            }
        });

        if TableSetting::<SettingEmpty>::delete_user_setting(db, id, user_id)? > 0 {
            for record in current {
                Self::update(db, user_id, record)?;
            }
            return Ok(true);
        }

        Ok(false)
    }

    pub fn get_all(
        db: &Connection,
        user_id: i64,
        is_virtual: bool,
    ) -> Result<Vec<RecordFileViewFavourite>, rusqlite::Error> {
        db.prepare(
            TableSetting::<SettingEmpty>::SELECT_BY_USER_ID_AND_KEY_PRIMARY_ORDER_BY_SECONDARY,
        )?
        .query_map(
            params![user_id, Self::settings_key(is_virtual)],
            |row: &Row<'_>| match row.get_ref(1)?.as_str()?.parse::<i64>() {
                Ok(index) => Ok(RecordFileViewFavourite {
                    id: row.get(0)?,
                    user_id,
                    index,
                    path: row.get(2)?,
                }),
                Err(e) => Err(database_generic_error(format!("key_secondary {}", e))),
            },
        )?
        .collect::<Result<Vec<RecordFileViewFavourite>, rusqlite::Error>>()
    }

    fn max_index(
        db: &rusqlite::Connection,
        user_id: i64,
        is_virtual: bool,
    ) -> Result<i64, rusqlite::Error> {
        db.query_one(
            "SELECT
                    COUNT(*)
                FROM
                    setting
                WHERE
                    key_primary = ?1 AND user_id = ?2",
            params![Self::settings_key(is_virtual), user_id],
            |row: &rusqlite::Row<'_>| row.get(0),
        )
    }

    fn settings_key(is_virtual: bool) -> SettingsKey {
        match is_virtual {
            true => SettingsKey::UserFileViewFavVirtual,
            false => SettingsKey::UserFileViewFavPhysical,
        }
    }
}

#[cfg(test)]
mod tests {

    use crate::{
        backend::database::{
            db::tests::create_test_database,
            tables::{
                setting::table_setting::{self, TableSetting},
                user::table_user,
            },
        },
        shared::models::database::setting::model_file_view_favourite::RecordFileViewFavourite,
    };

    #[test]
    fn suite() {
        let conn = create_test_database();
        table_setting::tests::create_table(&conn);

        let user_id = table_user::tests::any_user(&conn).id;

        // User has none set
        assert!(
            TableSetting::<RecordFileViewFavourite>::get_all(&conn, user_id, true)
                .unwrap()
                .is_empty()
        );
        assert!(
            TableSetting::<RecordFileViewFavourite>::get_all(&conn, user_id, false)
                .unwrap()
                .is_empty()
        );

        // Insert virtual
        let mut to_insert_records = (0..7)
            .map(|i| RecordFileViewFavourite {
                id: 0,
                user_id,
                index: i,
                path: format!("path {}", i * 3),
            })
            .collect::<Vec<RecordFileViewFavourite>>();

        for record in to_insert_records.iter_mut() {
            let new_id = TableSetting::<RecordFileViewFavourite>::insert(
                &conn,
                record.user_id,
                record.path.clone(),
                true,
            )
            .unwrap();
            record.id = new_id;
        }
        let inserted =
            TableSetting::<RecordFileViewFavourite>::get_all(&conn, user_id, true).unwrap();
        assert_eq!(inserted, to_insert_records);
        assert!(
            TableSetting::<RecordFileViewFavourite>::get_all(&conn, user_id, false)
                .unwrap()
                .is_empty(),
            "Only added virtual not expected any physical favourites"
        );

        for (index, record) in inserted.iter().as_ref().iter().enumerate() {
            assert_eq!(index, record.index as usize); // Check sequential ordering
        }

        let remove_id = inserted.get(4).unwrap().id;
        assert!(
            TableSetting::<RecordFileViewFavourite>::delete(&conn, user_id, remove_id, true)
                .unwrap()
        );
        let check_deleted =
            TableSetting::<RecordFileViewFavourite>::get_all(&conn, user_id, true).unwrap();
        assert_eq!(
            check_deleted.len() + 1,
            inserted.len(),
            "Expected 1 element to be removed"
        );
        for (index, record) in check_deleted.iter().as_ref().iter().enumerate() {
            assert_eq!(index, record.index as usize); // Check sequential ordering on updated list
        }
    }
}
