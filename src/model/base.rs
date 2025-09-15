use super::util;
use crate::ctx::Ctx;
use crate::model::ModelManager;
use crate::model::{Error, Result};
use sqlx::postgres::PgRow;
use sqlx::FromRow;

pub trait DbBmc {
    const TABLE: &'static str;
}

fn colect_non_null_fields() {}

pub async fn create<'a, MC>(
    _ctx: &Ctx,
    mm: &ModelManager,
    columns: &'static [&'static str],
    data: Vec<String>,
) -> Result<i64>
where
    MC: DbBmc,
{
    let db = mm.db();

    let sql = format!(
        "INSERT INTO {} ({}) VALUES ({}) returning id",
        MC::TABLE,
        columns.join(", "),
        data.join(", ")
    );
    let (id,) = sqlx::query_as::<_, (i64,)>(&sql)
        .bind(data)
        .fetch_one(db)
        .await?;

    Ok((id))
}

// generics: MC (model controller) and E (entity)
// where MC has to implement a DbBmc trait
// and E to implement FromRow for sqlx
pub async fn get<MC, E>(
    _ctx: &Ctx,
    mm: &ModelManager,
    id: i64,
    columns: &'static [&'static str],
) -> Result<E>
where
    MC: DbBmc,
    E: for<'r> FromRow<'r, PgRow> + Unpin + Send,
{
    let db = mm.db();

    let sql = format!(
        "SELECT {} FROM {} where id = $1",
        columns.join(", "),
        MC::TABLE
    );
    let entity: E = sqlx::query_as(&sql)
        .bind(id)
        .fetch_optional(db)
        .await?
        .ok_or(Error::EntityNotFound {
            entity: MC::TABLE,
            id,
        })?;

    Ok((entity))
}

pub async fn list<MC, E>(
    _ctx: &Ctx,
    mm: &ModelManager,
    columns: &'static [&'static str],
) -> Result<Vec<E>>
where
    MC: DbBmc,
    E: for<'r> FromRow<'r, PgRow> + Unpin + Send,
{
    let db = mm.db();

    let sql = format!(
        "SELECT {} FROM {} ORDER BY id",
        columns.join(", "),
        MC::TABLE
    );
    let entities: Vec<E> = sqlx::query_as(&sql).fetch_all(db).await?;

    Ok((entities))
}

pub async fn update<'a, MC>(
    _ctx: &Ctx,
    mm: &ModelManager,
    columns: &'static [&'static str],
    data: &Vec<String>,
    id: i64,
) -> Result<()>
where
    MC: DbBmc,
{
    let db = mm.db();

    let fields = util::prep_update_fields(columns, data);

    let sql = format!(
        "UPDATE {} SET {} where id = $1",
        MC::TABLE,
        fields.join(", "),
    );
    let result: u64 = sqlx::query(&sql)
        .bind(id)
        .execute(db)
        .await?
        .rows_affected();

    Ok(())
}

pub async fn delete<MC>(_ctx: &Ctx, mm: &ModelManager, id: i64) -> Result<()>
where
    MC: DbBmc,
{
    let db = mm.db();

    let sql = format!("DELETE from {} where id = $1", MC::TABLE);

    let rows: u64 = sqlx::query(&sql)
        .bind(id)
        .execute(db)
        .await?
        .rows_affected();

    if rows == 0 {
        return Err(Error::EntityNotFound {
            entity: MC::TABLE,
            id,
        });
    }
    Ok(())
}
