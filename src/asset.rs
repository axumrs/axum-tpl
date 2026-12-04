{% if use_embed -%}
use axum::{
    http::{StatusCode, Uri, header},
    response::{Html, IntoResponse, Response},
};
use rust_embed::Embed;

const INDEX_HTML: &'static str = "index.html";

#[derive(Embed)]
#[folder = "assets/"]
pub struct Assets;

pub async fn static_handler(uri: Uri) -> impl IntoResponse {
    let path = uri.path().trim_start_matches("/");

    if let Some(content) = Assets::get(path) {
        let mime = mime_guess::from_path(path).first_or_octet_stream();

        return ([(header::CONTENT_TYPE, mime.as_ref())], content.data).into_response();
    }
    if let Some(content) = Assets::get(INDEX_HTML) {
        return Html(content.data).into_response();
    }

    return not_found().await;
}

pub async fn not_found() -> Response {
    (StatusCode::NOT_FOUND, "404").into_response()
}
{%- else -%}
// 你没有启用 rust-embed，可以放心删除本文件
{%- endif %}
