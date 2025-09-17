use crate::ctx::Ctx;
use crate::log::log_request;
use crate::web;
use axum::extract::Request;
use axum::http::{Method, Uri};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;
use std::sync::Arc;
use tracing::{debug, info};
use uuid::Uuid;

use super::mw_auth::CtxExtError;

pub async fn mw_logger(request: Request, next: Next) -> Response {
    debug!("{:<12} - mw_logger", "LOGGER MIDDLEWARE");
    let req_method = request.method().clone();
    let uri = request.uri().clone();

    let ctx_result = request.extensions().get::<Result<Ctx, CtxExtError>>();
    let ctx: Option<Ctx> = ctx_result.and_then(|res| res.as_ref().ok().cloned());

    let response = next.run(request).await;

    let uuid = Uuid::new_v4();
    let web_error = response.extensions().get::<web::Error>();
    let client_status_error = web_error.map(|se| se.client_status_and_error());
    let client_error = client_status_error.unzip().1;

    // TODO: Need to hander if log_request fail (but should not fail request)
    let _ = log_request(uuid, req_method, uri, ctx, web_error, client_error).await;

    // TODO: delete printout in prod
    debug!("\n");
    response
}

pub async fn mw_reponse_map(
    //ctx: Result<Ctx, CtxExtError>, // currently failing in router
    uri: Uri,
    req_method: Method,
    res: Response,
) -> Response {
    debug!("{:<12} - mw_reponse_map", "RES_MAPPER");
    // TODO: add uuid in the response in the logger and retrieve it here
    let uuid = Uuid::new_v4();

    // -- Get the eventual response error.
    // !IMPORTANT to extract value from the response extensions you have
    // to use the identical typing. In this case the Arc wrappeb error
    // as it is injected in IntoResponse function
    let web_error = res.extensions().get::<Arc<web::Error>>();
    let client_status_error = web_error.map(|se| se.client_status_and_error());

    // -- If client error, build the new reponse.
    let error_response = client_status_error
        .as_ref()
        .map(|(status_code, client_error)| {
            let client_error_body = json!({
                "error": {
                    "type": client_error.as_ref(),
                    "req_uuid": uuid.to_string(),
                }
            });

            info!("CLIENT ERROR BODY:\n{client_error_body}");
            // Build the new response from the client_error_body
            (*status_code, Json(client_error_body)).into_response()
        });

    println!("\n");

    error_response.unwrap_or(res)
}
