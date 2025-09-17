#![allow(unused)] //TODO: delete

use anyhow::Result;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<()> {
    let hc = httpc_test::new_client("http://localhost:8080")?;

    //hc.do_get("/hello?name=Bartek").await?.print().await?;
    //hc.do_get("/hello2/Bartek").await?.print().await?;
    //hc.do_get("/static/main.rs").await?.print().await?;

    hc.do_get("/index.html").await?.print().await?;

    let req_login = hc.do_post(
        "/api/login",
        json!({
            "username": "demo1",
            "pwd": "maslo"
        }),
    );
    req_login.await?.print().await?;

    let req_login = hc.do_post(
        "/api/logoff",
        json!({
           "logoff": true
        }),
    );
    req_login.await?.print().await?;

    hc.do_get("/hello").await?.print().await?;

    //let req_post_ticket = hc.do_post(
    //    "/api/tickets",
    //    json!({
    //        "title": "test post",
    //    }),
    //);
    //req_post_ticket.await?.print().await?;

    //let req_get_tickets = hc.do_get("/api/tickets");
    //req_get_tickets.await?.print().await?;

    //let req_del_ticket = hc.do_delete("/api/tickets/1");
    //req_del_ticket.await?.print().await?;

    //let req_hello = hc.do_get("/api/hello");
    //req_hello.await?.print().await?;

    Ok(())
}
