use axum::response::IntoResponse;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    {% if use_uuid -%}
    #[error("UUID错误")]
    Uuid(#[from] uuid::Error),
    {%- endif %}

    {% if use_chrono -%}
    #[error("日期时间解析错误")]
    DateTime(#[from] chrono::ParseError),
    {%- endif %}

    {% if use_json -%}
    #[error("JSON错误")]
    SerdeJson(#[from] serde_json::Error),
    {%- endif %}

    {% if use_askama -%}
    #[error("模版错误")]
    Template(#[from]askama::Error),
    {%- endif %}

    {% if use_db -%}
    #[error("数据库错误")]
    Database(#[from] sqlx::Error),
    {%- endif %}

    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl IntoResponse for Error {
    fn into_response(self) -> axum::response::Response {
        tracing::error!("{self:?}");

        (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            self.to_string(),
        )
            .into_response()
    }
}
