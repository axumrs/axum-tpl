{% if use_embed -%}
pub mod asset;
{%- endif %}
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
