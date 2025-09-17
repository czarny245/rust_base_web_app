use std::usize;

use super::base::DbBmc;
use crate::crypt::pwd;
use crate::crypt::EncryptContent;
use crate::ctx::Ctx;
use crate::model::Error;
use crate::model::ModelManager;
use crate::model::Result;
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgRow;
use sqlx::FromRow;
use struct_field_names_as_array::FieldNamesAsArray;
use uuid::Uuid;

#[derive(Clone, FieldNamesAsArray, Debug, Serialize, FromRow)]
pub struct User {
    pub id: i64,
    pub username: String,
}

#[derive(Deserialize)]
pub struct UserForCreate {
    pub username: String,
    pub pwd_clear: String,
}

#[derive(FieldNamesAsArray)]
struct UserForInsert {
    username: String,
}

#[derive(Clone, FieldNamesAsArray, Debug, FromRow)]
pub struct UserForLogin {
    pub id: i64,
    pub username: String,
    //-- pwd and token info
    pub pwd: Option<String>, // encrpyted, #_scheme_id_#....
    pub pwd_salt: Uuid,
    pub token_salt: Uuid,
}

#[derive(Clone, FieldNamesAsArray, Debug, FromRow)]
pub struct UserForAuth {
    pub id: i64,
    pub username: String,

    // -- token info
    pub token_salt: Uuid,
}

/// Marker trait
pub trait UserBy<const N: usize>:
    FieldNamesAsArray<N> + for<'r> FromRow<'r, PgRow> + Unpin + Send
{
}

impl UserBy<2> for User {}
impl UserBy<5> for UserForLogin {}
impl UserBy<3> for UserForAuth {}

pub struct UserBmc;
impl DbBmc for UserBmc {
    const TABLE: &'static str = "public.user";
}

impl UserBmc {
    pub async fn get<E, const N: usize>(ctx: &Ctx, mm: &ModelManager, id: i64) -> Result<E>
    where
        E: UserBy<N>,
    {
        super::base::get::<Self, _>(ctx, mm, id, &E::FIELD_NAMES_AS_ARRAY).await
    }

    pub async fn first_by_username<E, const N: usize>(
        ctx: &Ctx,
        mm: &ModelManager,
        username: &str,
    ) -> Result<Option<E>>
    where
        E: UserBy<N>,
    {
        let db = mm.db();

        let sql = format!(
            "SELECT {} FROM {} where username = $1",
            E::FIELD_NAMES_AS_ARRAY.join(", "),
            Self::TABLE,
        );

        let user: Option<E> = sqlx::query_as(&sql)
            .bind(&username)
            .fetch_optional(db)
            .await?;

        Ok(user)
    }

    pub async fn update_pwd(ctx: &Ctx, mm: &ModelManager, id: i64, pwd_clear: &str) -> Result<()> {
        let db = mm.db();

        let user: UserForLogin = Self::get(ctx, mm, id).await?;

        let pwd = pwd::encrypt_pwd(&EncryptContent {
            content: pwd_clear.to_string(),
            salt: user.pwd_salt.to_string(),
        })?;

        let sql = format!("UPDATE {} SET pwd = $1", Self::TABLE);
        sqlx::query(&sql)
            .bind(pwd)
            .execute(db)
            .await?
            .rows_affected();

        Ok(())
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
        let user: User = UserBmc::first_by_username(&ctx, &mm, fx_username)
            .await?
            .context("Should have user 'demo1'")?;

        // -- Check
        assert_eq!(user.username, fx_username);

        Ok(())
    }
}
