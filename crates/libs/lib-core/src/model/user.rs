use sea_query::SimpleExpr;
use sea_query_binder::SqlxBinder;
use std::usize;

use super::base::ColNames;
use super::base::DbBmc;
use crate::ctx::Ctx;
use crate::model::error::Error;
use crate::model::ModelManager;
use crate::model::Result;
use lib_auth::pwd_legacy;
use sea_query::enum_def;
use sea_query::Expr;
use sea_query::Iden;
use sea_query::PostgresQueryBuilder;
use sea_query::Query;
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgRow;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Clone)]
pub enum AppUserIden {
    Table,
    Id,
    Username,
    Pwd,
    PwdSalt,
    TokenSalt,
}
// Mapping between Enum variant and its corresponding string value
impl Iden for AppUserIden {
    fn unquoted(&self, s: &mut dyn std::fmt::Write) {
        write!(
            s,
            "{}",
            match self {
                Self::Table => "app_user",
                Self::Id => "id",
                Self::Username => "username",
                Self::Pwd => "pwd",
                Self::PwdSalt => "pwd_salt",
                Self::TokenSalt => "token_salt",
            }
        )
        .unwrap();
    }
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct AppUser {
    pub id: i64,
    pub username: String,
}

#[derive(Deserialize)]
pub struct AppUserForCreate {
    pub username: String,
    pub pwd_clear: String,
}

// TODO: uncomment when need
//struct AppUserForInsert {
//    username: String,
//}

#[derive(Clone, Debug, FromRow)]
#[enum_def]
pub struct AppUserForLogin {
    pub id: i64,
    pub username: String,
    //-- pwd and token info
    pub pwd: Option<String>, // encrpyted, #_scheme_id_#....
    pub pwd_salt: Uuid,
    pub token_salt: Uuid,
}

#[derive(Clone, Debug, FromRow)]
pub struct AppUserForAuth {
    pub id: i64,
    pub username: String,

    // -- token info
    pub token_salt: Uuid,
}

// TODO: legacy solution to provide columns for getters, remove
/// Marker trait
pub trait AppUserBy<const N: usize>: for<'r> FromRow<'r, PgRow> + Unpin + Send {}

impl ColNames for AppUser {
    type Iden = AppUserIden;

    fn list() -> &'static [Self::Iden] {
        &[AppUserIden::Id, AppUserIden::Username]
    }
}

impl ColNames for AppUserForLogin {
    type Iden = AppUserIden;

    fn list() -> &'static [Self::Iden] {
        &[
            AppUserIden::Id,
            AppUserIden::Username,
            AppUserIden::Pwd,
            AppUserIden::PwdSalt,
            AppUserIden::TokenSalt,
        ]
    }
}

impl ColNames for AppUserForAuth {
    type Iden = AppUserIden;

    fn list() -> &'static [Self::Iden] {
        &[
            AppUserIden::Id,
            AppUserIden::Username,
            AppUserIden::TokenSalt,
        ]
    }
}

impl AppUserBy<2> for AppUser {}
impl AppUserBy<5> for AppUserForLogin {}
impl AppUserBy<3> for AppUserForAuth {}

pub struct AppUserBmc;
impl DbBmc for AppUserBmc {
    const TABLE: &'static str = "app_user";
}

impl AppUserBmc {
    pub async fn get<E, const N: usize>(ctx: &Ctx, mm: &ModelManager, id: i64) -> Result<E>
    where
        E: AppUserBy<N> + ColNames,
    {
        let columns = E::list();
        super::base::get::<Self, _, E::Iden>(ctx, mm, id, columns).await
    }

    pub async fn first_by_username<E, const N: usize>(
        _ctx: &Ctx,
        mm: &ModelManager,
        username: &str,
    ) -> Result<Option<E>>
    where
        E: AppUserBy<N> + ColNames,
    {
        let db = mm.db();
        let mut query = Query::select();
        query
            .columns(E::list().iter().cloned())
            .from(AppUserIden::Table)
            .and_where(Expr::col(AppUserIden::Username).eq(username));

        let (sql, values) = query.build_sqlx(PostgresQueryBuilder);

        let user: Option<_> = sqlx::query_as_with(&sql, values).fetch_optional(db).await?;

        Ok(user)
    }

    pub async fn update_pwd(ctx: &Ctx, mm: &ModelManager, id: i64, pwd_clear: &str) -> Result<()> {
        let db = mm.db();

        let user: AppUserForLogin = Self::get(ctx, mm, id).await?;

        let pwd = pwd_legacy::hash_pwd(&pwd_legacy::ContentToHash {
            content: pwd_clear.to_string(),
            salt: user.pwd_salt,
        })?;

        let mut query = Query::update();
        query
            .table(AppUserIden::Table)
            .value(AppUserIden::Pwd, SimpleExpr::from(pwd))
            .and_where(Expr::col(AppUserIden::Id).eq(id));

        let (sql, values) = query.build_sqlx(PostgresQueryBuilder);

        let count = sqlx::query_with(&sql, values)
            .execute(db)
            .await?
            .rows_affected();

        if count == 0 {
            Err(Error::EntityNotFound {
                entity: Self::TABLE,
                id: id,
            })
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::_dev_utils;
    use anyhow::{Context, Result};
    use serial_test::serial;

    #[serial]
    #[tokio::test]
    async fn test_first_ok_demo1() -> Result<()> {
        // -- Setup && Fixtures
        let mm = _dev_utils::init_test().await;
        let ctx = Ctx::root_ctx();
        let fx_username = "demo1";

        // -- Exec
        let user: AppUser = AppUserBmc::first_by_username(&ctx, &mm, fx_username)
            .await?
            .context("Should have user 'demo1'")?;

        // -- Check
        assert_eq!(user.username, fx_username);

        Ok(())
    }
}
