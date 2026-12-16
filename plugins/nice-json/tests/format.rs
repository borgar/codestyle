use dprint_core::configuration::NewLineKind;
use dprint_plugin_nice_json::format_text;
use dprint_plugin_nice_json::Configuration;

fn fmt (input: &str) -> String {
  format_text(input, &Configuration::default()).unwrap()
}

fn fmt_with (input: &str, config: Configuration) -> String {
  format_text(input, &config).unwrap()
}

fn fmt_err (input: &str) -> String {
  format_text(input, &Configuration::default()).unwrap_err()
}

#[test]
fn primitives () {
  assert_eq!(fmt("\"hello\""), "\"hello\"\n");
  assert_eq!(fmt("\"a \\\"b\\\" c\""), "\"a \\\"b\\\" c\"\n");
  assert_eq!(fmt("\"line\\nbreak\""), "\"line\\nbreak\"\n");
  assert_eq!(fmt("42"), "42\n");
  assert_eq!(fmt("-1.5"), "-1.5\n");
  assert_eq!(fmt("0"), "0\n");
  assert_eq!(fmt("true"), "true\n");
  assert_eq!(fmt("false"), "false\n");
  assert_eq!(fmt("null"), "null\n");
}

#[test]
fn scalars_are_kept_verbatim () {
  assert_eq!(fmt("[1.0,1e3,2E-7]"), "[ 1.0, 1e3, 2E-7 ]\n");
  assert_eq!(fmt("\"\\u00e9\\/\""), "\"\\u00e9\\/\"\n");
}

#[test]
fn arrays () {
  assert_eq!(fmt("[]"), "[]\n");
  assert_eq!(fmt("[ \n ]"), "[]\n");
  assert_eq!(fmt("[1,2,3]"), "[ 1, 2, 3 ]\n");
  assert_eq!(fmt("[{\"a\":1}]"), "[ { \"a\": 1 } ]\n");
  assert_eq!(fmt("[{\"a\":1},{\"b\":2}]"), "[\n  { \"a\": 1 },\n  { \"b\": 2 }\n]\n");
  assert_eq!(
    fmt("[\"aaaaaaaaaa\",\"bbbbbbbbbb\",\"cccccccccc\",\"dddddddddd\"]"),
    "[\n  \"aaaaaaaaaa\",\n  \"bbbbbbbbbb\",\n  \"cccccccccc\",\n  \"dddddddddd\"\n]\n"
  );
  assert_eq!(fmt("[[1,2],[3,4]]"), "[\n  [ 1, 2 ],\n  [ 3, 4 ]\n]\n");
  assert_eq!(fmt("[[]]"), "[ [] ]\n");
}

#[test]
fn single_item_array_expands_when_its_item_does () {
  assert_eq!(fmt("[{\"a\":[1]}]"), "[\n  {\n    \"a\": [ 1 ]\n  }\n]\n");
}

#[test]
fn objects () {
  assert_eq!(fmt("{}"), "{}\n");
  assert_eq!(fmt("{\"a\":1,\"b\":2}"), "{ \"a\": 1, \"b\": 2 }\n");
  assert_eq!(fmt("{\"a\":{\"b\":1}}"), "{\n  \"a\": { \"b\": 1 }\n}\n");
  assert_eq!(fmt("{\"a\":[]}"), "{\n  \"a\": []\n}\n");
  assert_eq!(
    fmt("{\"longKeyOne\":\"longValueOne\",\"longKeyTwo\":\"longValueTwo\",\"longKeyThree\":\"longValueThree\"}"),
    "{\n  \"longKeyOne\": \"longValueOne\",\n  \"longKeyTwo\": \"longValueTwo\",\n  \"longKeyThree\": \"longValueThree\"\n}\n"
  );
}

#[test]
fn null_is_a_scalar () {
  assert_eq!(fmt("{\"a\":1,\"c\":null}"), "{ \"a\": 1, \"c\": null }\n");
  assert_eq!(fmt("[1,null]"), "[ 1, null ]\n");
}

#[test]
fn collapse_threshold_is_exclusive () {
  // Minified length 49 collapses, 50 expands.
  assert_eq!(fmt(&format!("[\"{}\"]", "a".repeat(45))), format!("[ \"{}\" ]\n", "a".repeat(45)));
  assert_eq!(fmt(&format!("[\"{}\"]", "a".repeat(46))), format!("[\n  \"{}\"\n]\n", "a".repeat(46)));
}

#[test]
fn nesting_and_indentation () {
  assert_eq!(
    fmt("{\"outer\":{\"inner\":[\"aaaaaaaaaaaaaaaaaaaa\",\"bbbbbbbbbbbbbbbbbbbb\",\"cccccccccccccccccccc\"]}}"),
    "{\n  \"outer\": {\n    \"inner\": [\n      \"aaaaaaaaaaaaaaaaaaaa\",\n      \"bbbbbbbbbbbbbbbbbbbb\",\n      \"cccccccccccccccccccc\"\n    ]\n  }\n}\n"
  );
}

#[test]
fn comments () {
  assert_eq!(fmt("// head\n[1, 2]"), "// head\n[ 1, 2 ]\n");
  assert_eq!(fmt("[1, 2] // tail"), "[ 1, 2 ] // tail\n");
  assert_eq!(fmt("[1, 2]\n// tail"), "[ 1, 2 ]\n// tail\n");
  assert_eq!(fmt("[1, // one\n2]"), "[\n  1, // one\n  2\n]\n");
  assert_eq!(fmt("[1 /* one */, 2]"), "[\n  1, /* one */\n  2\n]\n");
  assert_eq!(fmt("[1,\n// two\n2]"), "[\n  1,\n  // two\n  2\n]\n");
  assert_eq!(fmt("[1, 2\n// end\n]"), "[\n  1,\n  2\n  // end\n]\n");
  assert_eq!(fmt("[\n// only\n]"), "[\n  // only\n]\n");
  assert_eq!(fmt("{\"a\": 1 // one\n}"), "{\n  \"a\": 1 // one\n}\n");
  assert_eq!(fmt("[[1, // one\n2]]"), "[\n  [\n    1, // one\n    2\n  ]\n]\n");
}

#[test]
fn trailing_commas_are_removed () {
  assert_eq!(fmt("[1, 2,]"), "[ 1, 2 ]\n");
  assert_eq!(fmt("{\"a\": 1,}"), "{ \"a\": 1 }\n");
}

#[test]
fn formatting_is_idempotent () {
  let once = fmt("// c\n{\"a\":[1,2],\"b\":{\"c\":null,\"d\":[{\"e\":1},{\"f\":2}]}, // x\n\"g\":\"h\"}");
  assert_eq!(fmt(&once), once);
}

#[test]
fn options () {
  let config = Configuration { indent_width: 4, ..Configuration::default() };
  assert_eq!(fmt_with("{\"a\":{\"b\":1}}", config), "{\n    \"a\": { \"b\": 1 }\n}\n");
  let config = Configuration { collapse_width: 5, ..Configuration::default() };
  assert_eq!(fmt_with("[1,2,3]", config), "[\n  1,\n  2,\n  3\n]\n");
  let config = Configuration { new_line_kind: NewLineKind::CarriageReturnLineFeed, ..Configuration::default() };
  assert_eq!(fmt_with("{\"a\":{\"b\":1}}", config), "{\r\n  \"a\": { \"b\": 1 }\r\n}\r\n");
}

#[test]
fn byte_order_mark_is_removed () {
  assert_eq!(fmt("\u{FEFF}[1]"), "[ 1 ]\n");
}

#[test]
fn errors () {
  assert_eq!(fmt_err("[1 2]"), "Expected `,` or `]` but found `2` at line 1, column 4");
  assert_eq!(fmt_err("{a: 1}"), "Invalid value `a` at line 1, column 2");
  assert_eq!(fmt_err("[01]"), "Invalid value `01` at line 1, column 2");
  assert_eq!(fmt_err("\"abc"), "Unterminated string at line 1, column 1");
  assert_eq!(fmt_err("[1] 2"), "Expected the end of the file but found `2` at line 1, column 5");
  assert_eq!(fmt_err("[1,\n"), "Expected a value but reached the end of the file");
}
