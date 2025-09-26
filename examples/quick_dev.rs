#![allow(unused)] //TODO: delete

use anyhow::Result;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<()> {
    let hc = httpc_test::new_client("http://localhost:8080")?;

    //hc.do_get("/hello?name=Bartek").await?.print().await?;
    //hc.do_get("/hello2/Bartek").await?.print().await?;
    //hc.do_get("/static/main.rs").await?.print().await?;

    //hc.do_get("/index.html").await?.print().await?;

    // -- LOGIN
    let req_login = hc.do_post(
        "/api/login",
        json!({
            "username": "demo1",
            "pwd": "maslo"
        }),
    );
    req_login.await?.print().await?;

    // -- LOGOFF
    //let req_login = hc.do_post(
    //    "/api/logoff",
    //    json!({
    //       "logoff": true
    //    }),
    //);
    //req_login.await?.print().await?;

    // -- CREATE TASK
    let req_create_task = hc.do_post(
        "/api/rpc",
        json!({
            "id": 1,
            "method": "create_task",
            "params": {
                "data": {
                    "title": "do_stuff",
                }
            }
        }),
    );
    req_create_task.await?.print().await?;
    // -- CREATE TASK
    let req_create_task = hc.do_post(
        "/api/rpc",
        json!({
            "id": 2,
            "method": "create_task",
            "params": {
                "data": {
                    "title": "do_other_stuff",
                }
            }
        }),
    );
    req_create_task.await?.print().await?;

    //-- LIST TASK
    let req_list_task = hc.do_post(
        "/api/rpc",
        json!({
            "id": 3,
            "method": "list_tasks",
            //"params": {},
            "params": {
                "query_params": {
                    //"eq": {
                    //    "title": "do_other_stuff"
                    //},
                    "like": {
                        "title": "other"
                    },
                },
            },
        }),
    );
    req_list_task.await?.print().await?;

    // -- UPDATE TASK
    //let req_update_task = hc.do_post(
    //    "/api/rpc",
    //    json!({
    //        "id": 3,
    //        "method": "update_task",
    //        "params": {
    //            "id": 1000,
    //            "data": {
    //                "title": "new_task_updated",
    //            }
    //        }
    //    }),
    //);
    //req_update_task.await?.print().await?;

    // -- LIST TASK 2
    //let req_list_task = hc.do_post(
    //    "/api/rpc",
    //    json!({
    //        "id": 4,
    //        "method": "list_tasks"
    //    }),
    //);
    //req_list_task.await?.print().await?;

    // -- DELETE TASK
    //let req_delete_task = hc.do_post(
    //    "/api/rpc",
    //    json!({
    //        "id": 5,
    //        "method": "delete_task",
    //        "params": {
    //            "id": 1000,
    //        }
    //    }),
    //);
    //req_delete_task.await?.print().await?;

    // -- LIST TASK 3
    //let req_list_task = hc.do_post(
    //    "/api/rpc",
    //    json!({
    //        "id": 6,
    //        "method": "list_tasks"
    //    }),
    //);
    //req_list_task.await?.print().await?;

    Ok(())
}
