use crate::ctx::Ctx;
use crate::model::Error;
use crate::model::ModelManager;
use crate::model::Result;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use struct_field_names_as_array::FieldNamesAsArray;

use super::base;
use super::base::DbBmc;

#[derive(Debug, Clone, FromRow, Serialize, FieldNamesAsArray)]
pub struct Task {
    pub id: i64,
    pub title: String,
}

#[derive(Deserialize, FieldNamesAsArray)]
pub struct TaskForCreate {
    pub title: String,
}

#[derive(Deserialize, FieldNamesAsArray)]
pub struct TaskForUpdate {
    pub title: Option<String>,
}

pub struct TaskBmc;

impl DbBmc for TaskBmc {
    const TABLE: &'static str = "task";
}

impl TaskBmc {
    pub async fn create(ctx: &Ctx, mm: &ModelManager, task_c: TaskForCreate) -> Result<i64> {
        let mut data: Vec<String> = Vec::new();
        if (task_c.title == "") {
            data.push("NULL".to_string());
        } else {
            data.push(format!("'{}'", &task_c.title))
        }

        base::create::<Self>(ctx, mm, &TaskForCreate::FIELD_NAMES_AS_ARRAY, data).await
    }

    pub async fn list(ctx: &Ctx, mm: &ModelManager) -> Result<Vec<Task>> {
        base::list::<Self, _>(ctx, mm, &Task::FIELD_NAMES_AS_ARRAY).await
    }

    pub async fn get(ctx: &Ctx, mm: &ModelManager, id: i64) -> Result<Task> {
        // for generics we use Self(TaskBmc) for MC and Taks for E
        // as Task is also indicated as a return, we can leave an "_". The compiler will infer it.
        base::get::<Self, _>(ctx, mm, id, &Task::FIELD_NAMES_AS_ARRAY).await
    }

    pub async fn update(
        ctx: &Ctx,
        mm: &ModelManager,
        id: i64,
        task_u: TaskForUpdate,
    ) -> Result<()> {
        let mut data: Vec<String> = Vec::new();

        match task_u.title {
            Some(title) => {
                if (title == "") {
                    data.push("NULL".to_string());
                } else {
                    data.push(title)
                }
            }
            None => data.push("NULL".to_string()),
        }

        base::update::<Self>(ctx, mm, &TaskForUpdate::FIELD_NAMES_AS_ARRAY, &data, id).await
    }

    pub async fn delete(ctx: &Ctx, mm: &ModelManager, id: i64) -> Result<()> {
        base::delete::<Self>(ctx, mm, id).await
    }
}

#[cfg(test)]
mod test {
    use crate::{_dev_utils, model};
    use serial_test::serial;
    use tracing::level_filters::STATIC_MAX_LEVEL;

    use super::*;
    use anyhow::Result;

    #[serial]
    #[tokio::test]
    async fn test_create_ok() -> Result<()> {
        // -- Setup & Fixtures
        let mm = _dev_utils::init_test().await;
        let ctx = Ctx::root_ctx();
        let fx_title = "test_crate_ok title";

        // -- Exec
        let task_c = TaskForCreate {
            title: fx_title.to_string(),
        };
        let id = TaskBmc::create(&ctx, &mm, task_c).await?;

        // -- Check
        let task = TaskBmc::get(&ctx, &mm, id).await?;
        assert_eq!(task.title, fx_title);

        // -- Clean
        TaskBmc::delete(&ctx, &mm, id).await?;

        Ok(())
    }

    #[serial]
    #[tokio::test]
    async fn test_list_ok() -> Result<()> {
        // -- Setup & Fixtures
        let mm = _dev_utils::init_test().await;
        let ctx = Ctx::root_ctx();
        let titles = &["title_1", "title_2"];
        _dev_utils::seed_tasks(&ctx, &mm, titles).await?;

        // -- Exec
        let tasks = TaskBmc::list(&ctx, &mm).await?;

        //// -- Check
        //let tasks: Vec<Task> = tasks
        //    .into_iter()
        //    .filter(|t| t.title.starts_with("title"))
        //    .collect();
        //assert_eq!(tasks.len(), 2);

        // -- Clean
        for task in tasks.iter() {
            TaskBmc::delete(&ctx, &mm, task.id).await?;
        }

        Ok(())
    }

    #[serial]
    #[tokio::test]
    async fn test_get_not_found() -> Result<()> {
        // -- Setup & Fixtures
        let mm = _dev_utils::init_test().await;
        let ctx = Ctx::root_ctx();
        let fx_title = "test_get_err title";
        let fx_id = 100;

        // -- Exec
        let task = TaskBmc::get(&ctx, &mm, fx_id).await;

        // -- Check
        assert!(matches!(
            task,
            Err(Error::EntityNotFound {
                entity: "task",
                id: fx_id
            })
        ),);

        Ok(())
    }

    #[serial]
    #[tokio::test]
    async fn test_update_ok() -> Result<()> {
        // -- Setup & Fixtures
        let mm = _dev_utils::init_test().await;
        let ctx = Ctx::root_ctx();
        let titles = &["title_1", "title_2"];
        let tasks = _dev_utils::seed_tasks(&ctx, &mm, titles).await?;
        let fx_new_title = "updated_title_1";
        let fx_task = TaskForUpdate {
            title: Some(fx_new_title.to_string()),
        };

        // --Exec
        let res = TaskBmc::update(&ctx, &mm, tasks[0].id, fx_task).await?;

        // --Check
        let task = TaskBmc::get(&ctx, &mm, tasks[0].id).await?;

        assert_eq!(task.title, fx_new_title);

        // -- Clean
        for task in tasks.iter() {
            TaskBmc::delete(&ctx, &mm, task.id).await?;
        }

        Ok(())
    }

    #[serial]
    #[tokio::test]
    async fn test_delete_not_found() -> Result<()> {
        // -- Setup & Fixtures
        let mm = _dev_utils::init_test().await;
        let ctx = Ctx::root_ctx();
        let fx_title = "test_delete_err title";
        let fx_id = 100;

        // -- Exec
        let res = TaskBmc::delete(&ctx, &mm, fx_id).await;

        // -- Check
        assert!(matches!(
            res,
            Err(Error::EntityNotFound {
                entity: "task",
                id: fx_id
            })
        ),);

        Ok(())
    }
}
