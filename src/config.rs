use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub addr: String,
    {% if use_db -%}
    pub db: DbConfig,
    {%- endif %}
}

{% if use_db -%}
#[derive(Debug, Serialize, Deserialize)]
pub struct DbConfig {
    pub dsn: String,
    pub max_conns: u32,
}
{%- endif %}

impl Config {
    /// 如果是 .env，需要使用如下命名规则：`APP__DB__DSN`
    pub fn load() -> anyhow::Result<Self> {
        let _ = dotenvy::dotenv();
        ::config::Config::builder()
            .add_source(::config::File::with_name("config").required(false))
            .add_source(
                ::config::Environment::with_prefix("APP")
                    .prefix_separator("__")
                    .separator("__")
                    .try_parsing(true),
            )
            .build()?
            .try_deserialize()
            .map_err(|e| e.into())
    }
}
