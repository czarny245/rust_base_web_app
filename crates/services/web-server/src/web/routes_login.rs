use crate::web::error::Error;
use crate::web::{remove_token_cookie, set_token_cookie, Result};
use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};
use lib_auth::pwd::scheme::SchemeStatus;
use lib_auth::pwd::{self, ContentToHash};
use lib_core::ctx::Ctx;
use lib_core::model::user::{AppUserBmc, AppUserForLogin};
use lib_core::model::ModelManager;
use serde::Deserialize;
use serde_json::{json, Value};
use tower_cookies::Cookies;
use tracing::debug;

pub fn routes(mm: ModelManager) -> Router {
    Router::new()
        .route("/api/login", post(api_login_handler))
        .route("/api/logoff", post(api_logoff_handler))
        //.route("/api/hello", get(hello))
        .with_state(mm)
}

async fn api_login_handler(
    mm: State<ModelManager>,
    cookies: Cookies,
    Json(payload): Json<LoginPayload>,
) -> Result<Json<Value>> {
    debug!("{:<12} - api_login_handler", "HANDLER");

    let LoginPayload {
        username,
        pwd: pwd_clear,
    } = payload;

    let root_ctx = Ctx::root_ctx();

    let user: AppUserForLogin =
        AppUserBmc::first_by_username(&root_ctx, &mm, &username.to_string())
            .await?
            .ok_or(Error::LoginFailUsernameNotFound)?;

    let user_id = user.id;
    // -- Validate the password.
    let Some(pwd) = user.pwd else {
        return Err(Error::LoginFailUserHasNoPwd { user_id });
    };

    let scheme_status = pwd::validate_pwd(
        &ContentToHash {
            content: pwd_clear.clone(),
            salt: user.pwd_salt,
        },
        &pwd.to_string(),
    )
    .map_err(|_| Error::LoginFailPwdNotMatching { user_id })?;

    // Update password scheme if needed
    if let SchemeStatus::Outdated = scheme_status {
        debug!("pwd encrypt scheme outdated, upgrading.");
        AppUserBmc::update_pwd(&root_ctx, &mm, user.id, &pwd_clear).await?;
    }

    // -- Set the web token.
    set_token_cookie(&cookies, &user.username, user.token_salt)?;

    // Create the success body.
    let body = Json(json!({
        "result": {
            "success": true
        }
    }));

    Ok(body)
}

async fn hello() -> Result<Json<Value>> {
    // Create the success body.
    let body = Json(json!({
        "result": {
        "hello": "world"
    }
    }));

    Ok(body)
}

#[derive(Debug, Deserialize)]
struct LoginPayload {
    username: String,
    pwd: String,
}

async fn api_logoff_handler(
    cookies: Cookies,
    Json(payload): Json<LogoffPayload>,
) -> Result<Json<Value>> {
    debug!("{:<12} - api_logoff_handler", "HANDLER");
    let should_logoff = payload.logoff;

    if should_logoff {
        remove_token_cookie(&cookies)?;
    }

    // Create success body
    let body = Json(json!({
        "result": {
            "logged_off": should_logoff
        }
    }));

    Ok(body)
}

#[derive(Debug, Deserialize)]
struct LogoffPayload {
    logoff: bool,
}
