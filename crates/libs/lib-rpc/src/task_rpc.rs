use crate::params::{ParamsForCreate, ParamsForUpdate, ParamsIded, ParamsList};
use lib_core::{
    ctx::Ctx,
    model::{
        task::{Task, TaskBmc, TaskForCreate, TaskForUpdate},
        ModelManager,
    },
};

use crate::error::Result;

pub async fn create_task(
    ctx: Ctx,
    mm: ModelManager,
    params: ParamsForCreate<TaskForCreate>,
) -> Result<Task> {
    let ParamsForCreate { data } = params;

    let id = TaskBmc::create(&ctx, &mm, data).await?;
    let task = TaskBmc::get(&ctx, &mm, id).await?;

    Ok(task)
}

// TODO: need filter, ofset ect implementation
pub async fn list_tasks(ctx: Ctx, mm: ModelManager, params: ParamsList) -> Result<Vec<Task>> {
    let tasks = TaskBmc::list(&ctx, &mm, params.query_params).await?;

    Ok(tasks)
}

pub async fn update_task(
    ctx: Ctx,
    mm: ModelManager,
    params: ParamsForUpdate<TaskForUpdate>,
) -> Result<Task> {
    let ParamsForUpdate { id, data } = params;
    TaskBmc::update(&ctx, &mm, id, data).await?;
    let task = TaskBmc::get(&ctx, &mm, id).await?;

    Ok(task)
}

pub async fn delete_task(ctx: Ctx, mm: ModelManager, params: ParamsIded) -> Result<()> {
    let ParamsIded { id } = params;
    let task = TaskBmc::get(&ctx, &mm, id).await?;
    TaskBmc::delete(&ctx, &mm, task.id).await?;

    Ok(())
}
