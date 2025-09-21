use crate::ctx::Ctx;
use crate::log::log_request;
use crate::web;
use crate::web::rpc::RpcInfo;
use axum::extract::Request;
use axum::http::{Method, Uri};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::{json, to_value};
use std::sync::Arc;
use tracing::{debug, info};
use uuid::Uuid;

use super::mw_auth::CtxExtError;

pub async fn mw_reponse_map(
    //ctx: Option<Ctx>,
    //ctx: Result<Ctx, CtxExtError>,
    uri: Uri,
    req_method: Method,
    res: Response,
) -> Response {
    debug!("{:<12} - mw_reponse_map", "RES_MAPPER");
    // TODO: add uuid in the response in the logger and retrieve it here
    let uuid = Uuid::new_v4();

    let rpc_info = res.extensions().get::<RpcInfo>();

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
            let client_error = to_value(client_error).ok();
            let message = client_error.as_ref().and_then(|v| v.get("message"));
            let details = client_error.as_ref().and_then(|v| v.get("detail"));

            let client_error_body = json!({
                "id": rpc_info.as_ref().map(|rpc| rpc.id.clone()),
                "error": {
                    "message": message, // Variant name
                    "data": {
                        "req_uuid": uuid.to_string(),
                        "details": details,
                    }
                }
            });

            info!("CLIENT ERROR BODY:\n{client_error_body}");
            // Build the new response from the client_error_body
            (*status_code, Json(client_error_body)).into_response()
        });

    // -- Build and log the server log line.
    let client_error = client_status_error.unzip().1;
    // TODO: Need to hander if log_request fail (but should not fail request)
    let ctx = res
        .extensions()
        .get::<Result<Ctx, CtxExtError>>()
        .and_then(|res| res.as_ref().ok().cloned());

    let _ = log_request(
        uuid,
        req_method,
        uri,
        rpc_info,
        ctx,
        web_error.map(|v| &**v),
        client_error,
    )
    .await;

    println!("\n");

    error_response.unwrap_or(res)
}
