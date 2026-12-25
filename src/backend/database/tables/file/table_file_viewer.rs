use chrono::Local;
use rusqlite::{Connection, params};
use tracing::info;

use crate::{
    backend::database::{
        db::database_generic_error,
        tables::{file::table_file::TableFile, table::RecordFill},
    },
    shared::{
        models::{
            database::file::model_file::RecordFile,
            file_view::{FileView, FileViewInfo},
        },
        validator::{validator_base::TValidator, validators::Validators},
    },
};

impl RecordFill<FileViewInfo> for TableFile<FileViewInfo> {
    fn fill(row: &rusqlite::Row<'_>, offset: usize) -> Result<FileViewInfo, rusqlite::Error> {
        let file_name: String = row.get(offset + 1)?;
        let is_dir = row.get_ref(offset + 2)?.as_bytes_or_null()?.is_some();

        Ok(FileViewInfo {
            id: row.get(offset)?,
            is_selected: false,
            icon: FileViewInfo::get_icon(is_dir, &file_name, row.get(offset + 6)?),
            is_dir,
            file_name,
            file_size: row.get(offset + 3)?,
            file_size_pretty: FileViewInfo::pretty_size(row.get(offset + 3)?),
            created: row.get(offset + 4)?,
            modified: row.get(offset + 5)?,
            details: None,
        })
    }
}

impl TableFile<FileView> {
    pub fn get_in_virtual_dir(
        db: &Connection,
        user_id: i64,
        dir: String,
    ) -> Result<FileView, rusqlite::Error> {
        let dir_result: Result<FileViewInfo, rusqlite::Error> = db
            .prepare(
                "SELECT
                        id,
                        file_name_virt,
                        file_path_virt,
                        file_size,
                        created,
                        modified,
                        icon
                    FROM file
                    WHERE
                        user_id = ?1 AND file_path_virt = ?2",
            )?
            .query_one(params![user_id, dir], |row| TableFile::fill(row, 0));

        match dir_result {
            Ok(dir) => {
                let mut children_result = db
                    .prepare(
                        "SELECT
                                id,
                                file_name_virt,
                                file_path_virt,
                                file_size,
                                created,
                                modified,
                                icon
                            FROM file
                            WHERE
                                parent_id = ?1",
                    )?
                    .query_map(params![dir.id], |row| TableFile::fill(row, 0))?
                    .collect::<Result<Vec<FileViewInfo>, rusqlite::Error>>()?;

                FileViewInfo::sort(&mut children_result);

                Ok(FileView {
                    current_dir: Some(dir),
                    children: children_result,
                })
            }
            Err(e) => match e {
                rusqlite::Error::QueryReturnedNoRows => Ok(FileView {
                    // Directory not found
                    current_dir: None,
                    children: vec![],
                }),
                _ => Err(e), // Return error
            },
        }
    }

    pub fn add_new_dir(
        db: &Connection,
        user_id: i64,
        name: String,
        parent: String,
    ) -> Result<bool, rusqlite::Error> {
        // Duplicates handled by database UNIQUE constraint
        if let Some(error) = Validators::virtual_dir_name(vec![]).validate(&name) {
            return Err(database_generic_error(error));
        }

        let new_path = [parent.as_str(), name.as_str(), "/"].concat();
        let now = Local::now();
        info!(
            "Add new virtual dir: parent {}, name {}, new_path {}",
            parent, name, new_path
        );
        Ok(db.execute(
            "WITH const AS (
                    SELECT id FROM file
                    WHERE file_path_virt = ?1 AND user_id = ?2
                )
                INSERT INTO file (
                    parent_id,
                    user_id,
                    tape_id,
                    file_name_virt,
                    file_path_virt,
                    file_name_phy,
                    file_path_phy,
                    file_size,
                    created,
                    modified,
                    hash,
                    icon)
                SELECT
                    (SELECT id FROM const),
                    ?2,
                    NULL,
                    ?3,
                    ?4,
                    \"\",
                    \"\",
                    0,
                    ?5,
                    ?5,
                    \"\",
                    \"\"
                WHERE EXISTS (SELECT id FROM const);",
            params![parent, user_id, name, new_path, now],
        )? > 0)
    }

    pub fn rename(
        db: &Connection,
        user_id: i64,
        name: String,
        id: i64,
    ) -> Result<bool, rusqlite::Error> {
        // Duplicates handled by database UNIQUE constraint
        if let Some(error) = Validators::virtual_dir_name(vec![]).validate(&name) {
            return Err(database_generic_error(error));
        }

        // If NULL then this is a file
        let file_path_virt: Option<String> = db.query_one(
            "SELECT
                    file_path_virt
                FROM
                    file
                WHERE
                    id = ?1",
            params![id],
            |row: &rusqlite::Row<'_>| {
                let path = row.get(0)?;
                Ok(path)
            },
        )?;

        if let Some(original_path) = file_path_virt {
            Self::rename_dir(db, user_id, name, id, original_path)
        } else {
            Self::rename_file(db, user_id, name, id)
        }
    }

    fn rename_dir(
        db: &Connection,
        user_id: i64,
        name: String,
        id: i64,
        original_path: String,
    ) -> Result<bool, rusqlite::Error> {
        // When renaming a dir all children file_path_virt needs to update so they can be searchable

        let new_path = TableFile::<RecordFile>::rename_virt_dir(original_path.clone(), &name);
        // NULL parent_id is root, do not rename root, check user owns this file

        // FIXME a failure here can leave database in bad state, use transaction
        // Get all children directories of this dir: (id, file_path_virt)
        // Check user owns this file
        struct CDir {
            id: i64,
            file_path_virt: String,
        }
        let children_dirs = db
            .prepare(
                "SELECT
                        id,
                        file_path_virt
                    FROM
                        file
                    WHERE
                        user_id = ?1 AND
                        file_path_virt LIKE ?2",
            )?
            .query_map(
                params![user_id, format!("{}_%", original_path)], // _% is 1 or more character after
                |row| {
                    Ok(CDir {
                        id: row.get(0)?,
                        file_path_virt: row.get(1)?,
                    })
                },
            )?
            .collect::<Result<Vec<CDir>, rusqlite::Error>>()?;

        if !children_dirs.is_empty() {
            let mut update_children_sql = "UPDATE file\nSET file_path_virt = CASE id\n".to_string();
            let mut children_id_list = "".to_string();

            // Prevent allocations
            update_children_sql.reserve(children_dirs.len() * (new_path.len() + 3));
            let len = children_dirs
                .last()
                .unwrap_or(&CDir {
                    id: 0,
                    file_path_virt: "".to_string(),
                })
                .id
                .to_string()
                .len()
                + 3;
            children_id_list.reserve(children_dirs.len() * len);

            for child in children_dirs.iter() {
                let updated_path = format!(
                    "{}{}",
                    new_path,
                    &child.file_path_virt[original_path.len()..child.file_path_virt.len()]
                );
                update_children_sql
                    .push_str(format!("WHEN {} THEN '{}'\n", child.id, updated_path).as_str());
                children_id_list.push_str(child.id.to_string().as_str());
                children_id_list.push(',');
            }
            children_id_list.pop(); // Remove last ','
            update_children_sql.push_str("END\n");
            update_children_sql.push_str("WHERE ID IN (");
            update_children_sql.push_str(&children_id_list);
            update_children_sql.push(')');
            // Update children first
            /* Example target SQL
               UPDATE file
                   SET file_path_virt = CASE id
                       WHEN 7 THEN 'new A'
                       WHEN 8 THEN 'new B'
                   END
               WHERE ID IN (7, 8)
            */
            if db.execute(update_children_sql.as_str(), params![])? != children_dirs.len() {
                return Err(database_generic_error(
                    "Not all children updated".to_string(),
                ));
            }
        }

        // Now update target dir
        Ok(db.execute(
            "UPDATE file SET
                        file_name_virt = ?1,
                        file_path_virt = ?2
                    WHERE
                        user_id = ?3 AND
                        id = ?4 AND
                        parent_id is not(NULL)",
            params![name, new_path, user_id, id],
        )? > 0)
    }

    fn rename_file(
        db: &Connection,
        user_id: i64,
        name: String,
        id: i64,
    ) -> Result<bool, rusqlite::Error> {
        // Check null parentid to no rename root and check user owns this file
        Ok(db.execute(
            "UPDATE file SET
                    file_name_virt = ?1
                WHERE
                    user_id = ?2 AND
                    id = ?3 AND
                    parent_id is not(NULL)",
            params![name, user_id, id],
        )? > 0)
    }

    pub fn change_dir_icon(
        db: &Connection,
        user_id: i64,
        icon: String,
        id: i64,
    ) -> Result<bool, rusqlite::Error> {
        // NULL file_path_virt to change dir only except root) and check user owns this file
        Ok(db.execute(
            "UPDATE file SET
                    icon = ?1
                WHERE
                    user_id = ?2 AND
                    id = ?3 AND
                    file_path_virt is not(NULL)",
            params![icon, user_id, id],
        )? > 0)
    }

    pub fn delete(db: &Connection, user_id: i64, id: i64) -> Result<bool, rusqlite::Error> {
        // Check user owns this file
        Ok(db.execute(
            "DELETE FROM file WHERE user_id = ?1 AND id = ?2;",
            params![user_id, id],
        )? > 0)
    }
}

#[cfg(test)]
pub mod tests {
    use crate::{
        backend::database::{
            db::tests::create_test_database,
            tables::{file::table_file::TableFile, tape, user::table_user::tests::any_user},
        },
        shared::models::{database::file::model_file::RecordFile, file_view::FileView},
    };

    #[test]
    fn new_dir_add_invalid() {
        let conn = create_test_database();
        tape::table_tape::tests::create_table(&conn);
        let user = any_user(&conn);
        let user_root_dir = RecordFile::root_dir(user.id).file_path_virt.unwrap();

        assert!(
            TableFile::<FileView>::add_new_dir(
                &conn,
                user.id,
                "/invalid".to_string(),
                user_root_dir.clone(),
            )
            .is_err()
        );
        assert!(
            TableFile::<FileView>::add_new_dir(
                &conn,
                user.id,
                (0..64).map(|_| "long").collect(), // 64 x 4 = 256 chars
                user_root_dir.clone(),
            )
            .is_err()
        );
    }

    #[test]
    fn new_dir_add_nested() {
        let start_count = 2;
        let conn = create_test_database();
        tape::table_tape::tests::create_table(&conn);
        let user = any_user(&conn);
        let user_root_dir = RecordFile::root_dir(user.id);

        {
            let user_virt_files = TableFile::<FileView>::get_in_virtual_dir(
                &conn,
                user.id,
                user_root_dir.file_name_virt.clone(),
            )
            .unwrap();

            // Check user root dir is set and valid
            assert!(user_virt_files.current_dir.is_some()); // Root dir exists
            if let Some(root_dir) = user_virt_files.current_dir {
                assert!(root_dir.is_dir);
                assert_eq!(root_dir.file_name, user_root_dir.file_name_virt);
            }
            assert!(
                user_virt_files.children.len() == start_count,
                "Expected 2 default children in root dir for new user"
            );
        }

        // Add new child dir to root
        let dir1 = "nested".to_string();
        let dir1_path = "/nested/".to_string();
        let dir2 = "test inner".to_string();
        assert!(
            TableFile::<FileView>::add_new_dir(
                &conn,
                user.id,
                dir1.clone(),
                user_root_dir.file_path_virt.as_ref().unwrap().clone(),
            )
            .unwrap(),
            "Failed to add new dir"
        );
        // Add again should fail
        assert!(
            TableFile::<FileView>::add_new_dir(
                &conn,
                user.id,
                dir1.clone(),
                user_root_dir.file_path_virt.unwrap().clone(),
            )
            .is_err(),
            "Should not have been able to add same dir again"
        );

        {
            // Refetch root dir
            let user_virt_files = TableFile::<FileView>::get_in_virtual_dir(
                &conn,
                user.id,
                user_root_dir.file_name_virt.clone(),
            )
            .unwrap();
            assert!(
                user_virt_files.children.len() == 1 + start_count,
                "Expected 1 child to root dir for new user"
            );

            let new_child = user_virt_files
                .children
                .iter()
                .find(|d| d.file_name == dir1)
                .unwrap();
            assert!(new_child.is_dir);
            //assert_eq!(new_child.file_name, dir1);

            // Add nested dir of new dir
            {
                assert!(
                    TableFile::<FileView>::add_new_dir(
                        &conn,
                        user.id,
                        dir2.clone(),
                        dir1_path.clone()
                    )
                    .unwrap(),
                    "Failed to add second new dir"
                );
                assert!(
                    TableFile::<FileView>::add_new_dir(
                        &conn,
                        user.id,
                        dir2.clone(),
                        dir1_path.clone()
                    )
                    .is_err(),
                    "Should not have been able to add same dir again"
                );
                let user_virt_files_nested =
                    TableFile::<FileView>::get_in_virtual_dir(&conn, user.id, dir1_path.clone())
                        .unwrap();

                let new_child_inner = user_virt_files_nested.children.first().unwrap();
                assert!(new_child_inner.is_dir);
                assert_eq!(new_child_inner.file_name, dir2);
                assert!(user_virt_files_nested.current_dir.is_some());

                //TableFile::<RecordFile>::get_all(&conn)
                //    .unwrap()
                //    .iter()
                //    .for_each(|f| println!("{:?}", f));
            }
        }
    }
}
