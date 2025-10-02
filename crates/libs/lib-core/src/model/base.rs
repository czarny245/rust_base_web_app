use std::collections::HashMap;
use std::str::FromStr;

use crate::ctx::Ctx;
use crate::model::ModelManager;
use crate::model::{Error, Result};
use sea_query::{
    Cond, Condition, Expr, Iden, IntoIden, IntoTableRef, PostgresQueryBuilder, Query, SimpleExpr,
    TableRef,
};
use sea_query_binder::SqlxBinder;
use serde::Deserialize;
use sqlx::postgres::PgRow;
use sqlx::FromRow;

pub trait DbBmc {
    const TABLE: &'static str;

    fn table_ref() -> TableRef {
        Self::TABLE.into_table_ref()
    }
}

#[derive(Iden)]
pub enum CommonIden {
    Id,
}

/// trait that can be implemented by iden representing
/// a table in the database, list() will return all columns(enums)
pub trait ColNames {
    type Iden: Iden + Clone + 'static;
    fn list() -> &'static [Self::Iden];
}

/// query params to use with an json-rpc request to list items
#[derive(Debug, Deserialize)]
pub struct QueryParams {
    pub eq: Option<HashMap<String, String>>,
    pub like: Option<HashMap<String, String>>,
    // TODO: extend by gt, gte, lt, lte ect
    // every new implementation has to be added to prep_filter_conditions
    // TODO: implement mandatory minimal limit
    //pub limit: Option<i64>,
    //pub offset: Option<i64>,
    //pub page: Option<i64>,
}

fn prep_filter_conditions<T>(filters: QueryParams) -> Cond
where
    T: Iden + Clone + FromStr + 'static,
{
    let mut cond = Condition::all();

    if let Some(eq_map) = filters.eq {
        for (field, value) in eq_map {
            if let Ok(col) = T::from_str(&field) {
                cond = cond.add(Expr::col(col).eq(value));
            }
        }
    }

    if let Some(like_map) = filters.like {
        for (field, value) in like_map {
            if let Ok(col) = T::from_str(&field) {
                cond = cond.add(Expr::col(col).like(format!("%{}%", value)));
            }
        }
    }

    cond
}

pub async fn create<MC, T>(
    _ctx: &Ctx,
    mm: &ModelManager,
    columns: &[T],
    values: Vec<SimpleExpr>,
) -> Result<i64>
where
    MC: DbBmc,
    T: Iden + Clone + 'static,
{
    let db = mm.db();

    let mut query = Query::insert();
    query
        .into_table(MC::table_ref())
        .columns(columns.iter().cloned())
        .values(values)?
        .returning(Query::returning().columns([CommonIden::Id]));

    let (sql, values) = query.build_sqlx(PostgresQueryBuilder);
    let (id,) = sqlx::query_as_with::<_, (i64,), _>(&sql, values)
        .fetch_one(db)
        .await?;

    Ok(id)
}

// generics: MC (model controller) and E (entity)
// where MC has to implement a DbBmc trait
// and E to implement FromRow for sqlx
pub async fn get<MC, E, T>(_ctx: &Ctx, mm: &ModelManager, id: i64, columns: &[T]) -> Result<E>
where
    MC: DbBmc,
    E: for<'r> FromRow<'r, PgRow> + Unpin + Send,
    T: Iden + Clone + 'static,
{
    let db = mm.db();

    let mut query = Query::select();
    query
        .columns(columns.iter().cloned())
        .from(MC::table_ref())
        .and_where(Expr::col(CommonIden::Id).eq(SimpleExpr::from(id)));

    let (sql, values) = query.build_sqlx(PostgresQueryBuilder);
    let entity = sqlx::query_as_with::<_, E, _>(&sql, values)
        .fetch_optional(db)
        .await?
        .ok_or(Error::EntityNotFound {
            entity: MC::TABLE,
            id,
        })?;

    Ok(entity)
}

pub async fn list<MC, E, T>(
    _ctx: &Ctx,
    mm: &ModelManager,
    columns: &[T],
    query_params: Option<QueryParams>,
) -> Result<Vec<E>>
where
    MC: DbBmc,
    E: for<'r> FromRow<'r, PgRow> + Unpin + Send,
    T: Iden + Clone + FromStr + 'static,
{
    let db = mm.db();

    let mut query = Query::select();
    query.columns(columns.iter().cloned()).from(MC::table_ref());

    if let Some(query_params) = query_params {
        let cond = prep_filter_conditions::<T>(query_params);
        query.and_where(cond.into());
    }

    let (sql, values) = query.build_sqlx(PostgresQueryBuilder);
    let entities: Vec<E> = sqlx::query_as_with::<_, E, _>(&sql, values)
        .fetch_all(db)
        .await?;

    Ok(entities)
}

pub async fn update<MC, E>(
    _ctx: &Ctx,
    mm: &ModelManager,
    values: &[(E, SimpleExpr)],
    id: i64,
) -> Result<()>
where
    MC: DbBmc,
    E: IntoIden + Clone,
{
    let db = mm.db();

    let mut query = Query::update();
    query
        .table(MC::table_ref())
        .values(values.iter().cloned())
        .and_where(Expr::col(CommonIden::Id).eq(SimpleExpr::from(id)));

    let (sql, values) = query.build_sqlx(PostgresQueryBuilder);
    let result: u64 = sqlx::query_with(&sql, values)
        .execute(db)
        .await?
        .rows_affected();

    if result == 0 {
        Err(Error::EntityNotFound {
            entity: MC::TABLE,
            id,
        })
    } else {
        Ok(())
    }
}

pub async fn delete<MC>(_ctx: &Ctx, mm: &ModelManager, id: i64) -> Result<()>
where
    MC: DbBmc,
{
    let db = mm.db();

    let mut query = Query::delete();
    query
        .from_table(MC::TABLE)
        .and_where(Expr::col(CommonIden::Id).eq(id));

    let (sql, values) = query.build_sqlx(PostgresQueryBuilder);

    let count: u64 = sqlx::query_with(&sql, values)
        .execute(db)
        .await?
        .rows_affected();

    if count == 0 {
        return Err(Error::EntityNotFound {
            entity: MC::TABLE,
            id,
        });
    }
    Ok(())
}
