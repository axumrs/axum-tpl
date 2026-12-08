{% unless use_embed -%}
// 当前没有启用 rust-embed，你可以放心地删除 asset 模块
{%- endunless %}
pub mod asset;
mod config;
mod error;
pub mod router;
pub mod startup;
mod state;
pub mod cpu;

pub use config::*;
pub use error::*;
pub use state::*;

pub type Result<T> = std::result::Result<T, crate::Error>;
