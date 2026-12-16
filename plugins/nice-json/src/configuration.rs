use dprint_core::configuration::NewLineKind;
use serde::Serialize;

/// Resolved configuration for the nice JSON formatter.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Configuration {
  /// Number of spaces per indentation level.
  pub indent_width: u8,
  /// Newline style for the output.
  pub new_line_kind: NewLineKind,
  /// Arrays and objects collapse onto one line when their minified length is below this value.
  pub collapse_width: u32,
}

impl Default for Configuration {
  fn default () -> Self {
    Configuration {
      indent_width: 2,
      new_line_kind: NewLineKind::LineFeed,
      collapse_width: 50,
    }
  }
}
