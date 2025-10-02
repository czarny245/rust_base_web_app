use lib_core::model::base::QueryParams;
use serde::Deserialize;
use serde_json::Value;

/// JSON-RPC Request Body.
#[derive(Deserialize)]
struct RpcRequest {
    id: Option<Value>,
    method: String,
    params: Option<Value>,
}

#[derive(Deserialize)]
pub struct ParamsForCreate<D> {
    pub data: D,
}

#[derive(Deserialize)]
pub struct ParamsForUpdate<D> {
    pub id: i64,
    pub data: D,
}

/// used for DELETE and GET
#[derive(Deserialize)]
pub struct ParamsIded {
    pub id: i64,
}

#[derive(Deserialize)]
pub struct ParamsList {
    pub query_params: Option<QueryParams>,
}

#[derive(Debug, Clone)]
pub struct RpcInfo {
    pub id: Option<Value>,
    pub method: String,
}
