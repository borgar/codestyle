use dprint_core::configuration::get_unknown_property_diagnostics;
use dprint_core::configuration::get_value;
use dprint_core::configuration::ConfigKeyMap;
use dprint_core::configuration::GlobalConfiguration;
use dprint_core::configuration::NewLineKind;
use dprint_core::generate_plugin_code;
use dprint_core::plugins::CheckConfigUpdatesMessage;
use dprint_core::plugins::ConfigChange;
use dprint_core::plugins::FileMatchingInfo;
use dprint_core::plugins::FormatError;
use dprint_core::plugins::FormatResult;
use dprint_core::plugins::PluginInfo;
use dprint_core::plugins::PluginResolveConfigurationResult;
use dprint_core::plugins::SyncFormatRequest;
use dprint_core::plugins::SyncHostFormatRequest;
use dprint_core::plugins::SyncPluginHandler;

use crate::format_text;
use crate::Configuration;

pub struct NiceJsonPluginHandler;

impl SyncPluginHandler<Configuration> for NiceJsonPluginHandler {
  fn resolve_config (
    &mut self,
    mut config: ConfigKeyMap,
    global_config: &GlobalConfiguration,
  ) -> PluginResolveConfigurationResult<Configuration> {
    let defaults = Configuration::default();
    let mut diagnostics = Vec::new();
    let indent_width = get_value(
      &mut config,
      "indentWidth",
      global_config.indent_width.unwrap_or(defaults.indent_width),
      &mut diagnostics,
    );
    let new_line_kind = get_value(
      &mut config,
      "newLineKind",
      global_config.new_line_kind.unwrap_or(NewLineKind::LineFeed),
      &mut diagnostics,
    );
    let collapse_width = get_value(&mut config, "collapseWidth", defaults.collapse_width, &mut diagnostics);
    diagnostics.extend(get_unknown_property_diagnostics(config));

    PluginResolveConfigurationResult {
      config: Configuration { indent_width, new_line_kind, collapse_width },
      diagnostics,
      file_matching: FileMatchingInfo {
        file_extensions: vec![ "json".to_string(), "jsonc".to_string() ],
        file_names: vec![],
        additive: false,
      },
    }
  }

  fn plugin_info (&mut self) -> PluginInfo {
    PluginInfo {
      name: env!("CARGO_PKG_NAME").to_string(),
      version: env!("CARGO_PKG_VERSION").to_string(),
      config_key: "niceJson".to_string(),
      help_url: "https://github.com/borgar/codestyle".to_string(),
      config_schema_url: String::new(),
      update_url: None,
      supports_range_formatting: false,
      skip_stable_format: false,
    }
  }

  fn license_text (&mut self) -> String {
    "MIT".to_string()
  }

  fn check_config_updates (&self, _message: CheckConfigUpdatesMessage) -> Result<Vec<ConfigChange>, FormatError> {
    Ok(Vec::new())
  }

  fn format (
    &mut self,
    request: SyncFormatRequest<Configuration>,
    _format_with_host: impl FnMut(SyncHostFormatRequest) -> FormatResult,
  ) -> FormatResult {
    let text = String::from_utf8(request.file_bytes).map_err(FormatError::new)?;
    let output = format_text(&text, request.config).map_err(FormatError::new)?;
    if output == text {
      Ok(None)
    }
    else {
      Ok(Some(output.into_bytes()))
    }
  }
}

generate_plugin_code!(NiceJsonPluginHandler, NiceJsonPluginHandler);
