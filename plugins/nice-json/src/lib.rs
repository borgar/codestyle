pub mod configuration;
pub mod format;

pub use configuration::Configuration;
pub use format::format_text;

#[cfg(target_arch = "wasm32")]
mod wasm_plugin;
