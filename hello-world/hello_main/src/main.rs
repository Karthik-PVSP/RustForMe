use anyhow::{Context,bail};
use axum::{Json, Router, http::StatusCode, response::IntoResponse, routing::get};
use serde::Serialize;
use rand::{random};

// async fn hello() -> &'static str {
//     "Hello, world!"
// }
// This allows ? to automatically convert anyhow::Error to AppError
impl From<anyhow::Error> for AppError {
    fn from(value: anyhow::Error) -> Self {
        Self(value)
    }
}
impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        (StatusCode::INTERNAL_SERVER_ERROR, self.0.to_string()).into_response()
    }
}
struct AppError(anyhow::Error);

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let app = Router::new().route("/", get(hello_json))
                                   .layer(tower_http::catch_panic::CatchPanicLayer::new());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.context("failed to bind TCP listener")?;
    
    
    axum::serve(listener, app).await.context("axum::serve failed")?;

    Ok(())
}

#[derive(Serialize)]
struct Response {
    message: &'static str,
}
// async fn hello_json() -> (StatusCode, Json<Response>) {
//     let response = Response {
//         message: "Hello, world!",
//     };

//     (StatusCode::OK, Json(response))
// }
// async fn hello_json() -> (StatusCode, Json<Response>) {
//     let response = Response {
//         message: generate_message().expect("failed to generate message"),
//     };

//     (StatusCode::OK, Json(response))
// }
async fn hello_json() -> Result<(StatusCode, Json<Response>), AppError> {
    let response = Response {
        message: generate_message().context("failed to generate message")?,
    };

    Ok((StatusCode::OK, Json(response)))
}


/// Generates the hello world message.
fn generate_message() -> anyhow::Result<&'static str> {
    if random() {
        bail!("no message for you");
    }
    Ok("Hello, world!")
}