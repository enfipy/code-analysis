use axum::{Router, response::Html, routing::get};
use open::that_detached;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::signal;

use crate::html_template::HTML_TEMPLATE;
use crate::types::ReportRow;

pub async fn write_report_and_serve(
    rows: Vec<ReportRow>,
    port: Option<u16>,
    open: bool,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let data_json = serde_json::to_string(&rows)?;
    let html = HTML_TEMPLATE.replace("__DATA__", &data_json);
    let html_arc = Arc::new(html);

    let app = Router::new().route(
        "/",
        get({
            let html = html_arc.clone();
            move || {
                let html = html.clone();
                async move { Html::<String>(html.as_str().to_owned()) }
            }
        }),
    );

    let bind_addr = match port {
        Some(p) => format!("127.0.0.1:{}", p),
        None => String::from("127.0.0.1:0"),
    };
    let listener = TcpListener::bind(&bind_addr).await?;
    let addr = listener.local_addr()?;
    let url = format!("http://{}:{}/", addr.ip(), addr.port());
    println!("Serving report at {}", url);
    if open {
        println!("Opening report in your default browser...");
        that_detached(&url).ok();
    }
    println!("Press Ctrl+C to stop the server.");

    axum::serve(listener, app.into_make_service())
        .with_graceful_shutdown(async {
            let _ = signal::ctrl_c().await;
            // Small delay to allow log flushing on some terminals
            tokio::time::sleep(Duration::from_millis(100)).await;
        })
        .await?;

    Ok(())
}
