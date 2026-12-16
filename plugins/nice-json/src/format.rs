//! Compact JSON formatting in the style of `niceJson`.
//!
//! Short arrays and objects without nesting collapse onto one line. Everything else expands, with one
//! item per line. Scalars are copied verbatim from the source, and comments are kept in place.

use dprint_core::configuration::resolve_new_line_kind;

use crate::Configuration;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TokenKind {
  Punct(u8),
  Str,
  Word,
  Comment,
}

#[derive(Clone, Copy, Debug)]
struct Token<'a> {
  kind: TokenKind,
  text: &'a str,
  start: usize,
  /// Whether a line break separates this token from the previous one.
  nl_before: bool,
}

struct Comment<'a> {
  text: &'a str,
  nl_before: bool,
}

enum Value<'a> {
  Scalar(&'a str),
  Array(Container<'a>),
  Object(Container<'a>),
}

struct Container<'a> {
  items: Vec<Item<'a>>,
  /// Comments after the last item, before the closing bracket.
  end_comments: Vec<Comment<'a>>,
}

struct Item<'a> {
  /// Comments on the lines before the item.
  leading: Vec<Comment<'a>>,
  /// The raw property name, for object members.
  key: Option<&'a str>,
  value: Value<'a>,
  /// Comments on the same line, after the item.
  trailing: Vec<Comment<'a>>,
}

struct Document<'a> {
  leading: Vec<Comment<'a>>,
  value: Option<Value<'a>>,
  trailing: Vec<Comment<'a>>,
}

/// Formats JSON or JSONC text.
pub fn format_text (text: &str, config: &Configuration) -> Result<String, String> {
  let source = text.strip_prefix('\u{FEFF}').unwrap_or(text);
  let tokens = tokenize(source)?;
  let doc = Parser { source, tokens, pos: 0 }.parse_document()?;

  let mut out = String::new();
  for comment in &doc.leading {
    out.push_str(comment.text);
    out.push('\n');
  }
  if let Some(value) = &doc.value {
    let printer = Printer { config };
    printer.emit(&value, 0, &mut out);
  }
  for comment in &doc.trailing {
    if doc.value.is_some() && !comment.nl_before {
      out.push(' ');
    }
    else if !out.is_empty() && !out.ends_with('\n') {
      out.push('\n');
    }
    out.push_str(comment.text);
  }
  if !out.is_empty() && !out.ends_with('\n') {
    out.push('\n');
  }

  let out = out.replace("\r\n", "\n");
  let new_line = resolve_new_line_kind(text, config.new_line_kind);
  if new_line == "\n" {
    Ok(out)
  }
  else {
    Ok(out.replace('\n', new_line))
  }
}

fn position (source: &str, offset: usize) -> String {
  let before = &source[..offset];
  let line = before.matches('\n').count() + 1;
  let column = before.rsplit('\n').next().map_or(0, |s| s.chars().count()) + 1;
  format!("line {line}, column {column}")
}

fn tokenize (source: &str) -> Result<Vec<Token<'_>>, String> {
  let bytes = source.as_bytes();
  let mut tokens = Vec::new();
  let mut i = 0;
  let mut nl_before = false;

  while i < bytes.len() {
    let c = bytes[i];
    let start = i;

    if c == b'\n' {
      nl_before = true;
      i += 1;
      continue;
    }
    if c == b' ' || c == b'\t' || c == b'\r' {
      i += 1;
      continue;
    }

    let kind;
    if matches!(c, b'[' | b']' | b'{' | b'}' | b',' | b':') {
      kind = TokenKind::Punct(c);
      i += 1;
    }
    else if c == b'"' {
      kind = TokenKind::Str;
      i += 1;
      loop {
        if i >= bytes.len() || bytes[i] == b'\n' {
          return Err(format!("Unterminated string at {}", position(source, start)));
        }
        if bytes[i] == b'\\' {
          i += 2;
        }
        else if bytes[i] == b'"' {
          i += 1;
          break;
        }
        else {
          i += 1;
        }
      }
    }
    else if c == b'/' && bytes.get(i + 1) == Some(&b'/') {
      kind = TokenKind::Comment;
      while i < bytes.len() && bytes[i] != b'\n' {
        i += 1;
      }
    }
    else if c == b'/' && bytes.get(i + 1) == Some(&b'*') {
      kind = TokenKind::Comment;
      match source[i + 2..].find("*/") {
        Some(end) => i += 2 + end + 2,
        None => return Err(format!("Unterminated comment at {}", position(source, start))),
      }
    }
    else if c.is_ascii_alphanumeric() || matches!(c, b'-' | b'+' | b'.') {
      kind = TokenKind::Word;
      while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'-' | b'+' | b'.')) {
        i += 1;
      }
      let word = &source[start..i];
      if !is_literal(word) {
        return Err(format!("Invalid value `{word}` at {}", position(source, start)));
      }
    }
    else {
      let ch = source[i..].chars().next().unwrap_or('?');
      return Err(format!("Unexpected character `{ch}` at {}", position(source, start)));
    }

    let mut text = &source[start..i];
    if kind == TokenKind::Comment {
      text = text.trim_end();
    }
    tokens.push(Token { kind, text, start, nl_before });
    nl_before = false;
  }

  Ok(tokens)
}

/// Checks for `true`, `false`, `null`, or a JSON number.
fn is_literal (word: &str) -> bool {
  if word == "true" || word == "false" || word == "null" {
    return true;
  }
  let b = word.as_bytes();
  let mut i = 0;
  let digits = |i: &mut usize| {
    let from = *i;
    while *i < b.len() && b[*i].is_ascii_digit() {
      *i += 1;
    }
    *i > from
  };
  if b.first() == Some(&b'-') {
    i += 1;
  }
  if b.get(i) == Some(&b'0') {
    i += 1;
  }
  else if !digits(&mut i) {
    return false;
  }
  if b.get(i) == Some(&b'.') {
    i += 1;
    if !digits(&mut i) {
      return false;
    }
  }
  if matches!(b.get(i), Some(b'e') | Some(b'E')) {
    i += 1;
    if matches!(b.get(i), Some(b'+') | Some(b'-')) {
      i += 1;
    }
    if !digits(&mut i) {
      return false;
    }
  }
  i == b.len()
}

struct Parser<'a> {
  source: &'a str,
  tokens: Vec<Token<'a>>,
  pos: usize,
}

impl<'a> Parser<'a> {
  fn peek (&self) -> Option<Token<'a>> {
    self.tokens.get(self.pos).copied()
  }

  fn next (&mut self) -> Option<Token<'a>> {
    let token = self.peek();
    self.pos += 1;
    token
  }

  fn error (&self, expected: &str) -> String {
    match self.peek() {
      Some(token) => format!("Expected {expected} but found `{}` at {}", token.text, position(self.source, token.start)),
      None => format!("Expected {expected} but reached the end of the file"),
    }
  }

  fn is_punct (&self, c: u8) -> bool {
    matches!(self.peek(), Some(Token { kind: TokenKind::Punct(p), .. }) if p == c)
  }

  /// Consumes consecutive comments.
  fn comments (&mut self, out: &mut Vec<Comment<'a>>) {
    while let Some(token) = self.peek() {
      if token.kind != TokenKind::Comment {
        break;
      }
      out.push(Comment { text: token.text, nl_before: token.nl_before });
      self.pos += 1;
    }
  }

  /// Consumes consecutive comments that are on the same line as the previous token.
  fn same_line_comments (&mut self, out: &mut Vec<Comment<'a>>) {
    while let Some(token) = self.peek() {
      if token.kind != TokenKind::Comment || token.nl_before {
        break;
      }
      out.push(Comment { text: token.text, nl_before: false });
      self.pos += 1;
    }
  }

  fn parse_document (mut self) -> Result<Document<'a>, String> {
    let mut leading = Vec::new();
    self.comments(&mut leading);
    if self.peek().is_none() {
      return Ok(Document { leading, value: None, trailing: Vec::new() });
    }
    let value = self.parse_value()?;
    let mut trailing = Vec::new();
    self.comments(&mut trailing);
    if self.peek().is_some() {
      return Err(self.error("the end of the file"));
    }
    Ok(Document { leading, value: Some(value), trailing })
  }

  fn parse_value (&mut self) -> Result<Value<'a>, String> {
    let Some(token) = self.peek() else {
      return Err(self.error("a value"));
    };
    match token.kind {
      TokenKind::Str | TokenKind::Word => {
        self.pos += 1;
        Ok(Value::Scalar(token.text))
      }
      TokenKind::Punct(b'[') => {
        self.pos += 1;
        Ok(Value::Array(self.parse_container(b']', false)?))
      }
      TokenKind::Punct(b'{') => {
        self.pos += 1;
        Ok(Value::Object(self.parse_container(b'}', true)?))
      }
      _ => Err(self.error("a value")),
    }
  }

  fn parse_container (&mut self, close: u8, is_object: bool) -> Result<Container<'a>, String> {
    let mut items = Vec::new();
    loop {
      let mut leading = Vec::new();
      self.comments(&mut leading);
      if self.is_punct(close) {
        self.pos += 1;
        return Ok(Container { items, end_comments: leading });
      }

      let mut key = None;
      if is_object {
        match self.peek() {
          Some(Token { kind: TokenKind::Str, text, .. }) => {
            self.pos += 1;
            key = Some(text);
          }
          _ => return Err(self.error("a property name")),
        }
        self.comments(&mut leading);
        if !self.is_punct(b':') {
          return Err(self.error("`:`"));
        }
        self.pos += 1;
        self.comments(&mut leading);
      }

      let value = self.parse_value()?;
      let mut trailing = Vec::new();
      self.same_line_comments(&mut trailing);
      if self.is_punct(b',') {
        self.next();
        self.same_line_comments(&mut trailing);
      }
      else if !self.is_punct(close) && !matches!(self.peek(), Some(Token { kind: TokenKind::Comment, .. })) {
        return Err(self.error(if close == b']' { "`,` or `]`" } else { "`,` or `}`" }));
      }
      items.push(Item { leading, key, value, trailing });
    }
  }
}

struct Printer<'c> {
  config: &'c Configuration,
}

impl Printer<'_> {
  fn indent (&self, depth: usize, out: &mut String) {
    for _ in 0..depth * self.config.indent_width as usize {
      out.push(' ');
    }
  }

  fn emit (&self, value: &Value, depth: usize, out: &mut String) {
    let (container, open, close) = match value {
      Value::Scalar(text) => {
        out.push_str(text);
        return;
      }
      Value::Array(c) => (c, '[', ']'),
      Value::Object(c) => (c, '{', '}'),
    };

    if container.items.is_empty() && container.end_comments.is_empty() {
      out.push(open);
      out.push(close);
      return;
    }

    if self.collapses(value) {
      out.push(open);
      out.push(' ');
      for (i, item) in container.items.iter().enumerate() {
        if i > 0 {
          out.push_str(", ");
        }
        if let Some(key) = item.key {
          out.push_str(key);
          out.push_str(": ");
        }
        self.emit(&item.value, depth + 1, out);
      }
      out.push(' ');
      out.push(close);
      return;
    }

    out.push(open);
    out.push('\n');
    let count = container.items.len();
    for (i, item) in container.items.iter().enumerate() {
      for comment in &item.leading {
        self.indent(depth + 1, out);
        out.push_str(comment.text);
        out.push('\n');
      }
      self.indent(depth + 1, out);
      if let Some(key) = item.key {
        out.push_str(key);
        out.push_str(": ");
      }
      self.emit(&item.value, depth + 1, out);
      if i + 1 < count {
        out.push(',');
      }
      for comment in &item.trailing {
        out.push(' ');
        out.push_str(comment.text);
      }
      out.push('\n');
    }
    for comment in &container.end_comments {
      self.indent(depth + 1, out);
      out.push_str(comment.text);
      out.push('\n');
    }
    self.indent(depth, out);
    out.push(close);
  }

  /// Whether a non-empty array or object prints on one line.
  fn collapses (&self, value: &Value) -> bool {
    let width = self.config.collapse_width as usize;
    match value {
      Value::Scalar(_) => true,
      Value::Array(c) => {
        let has_nesting = c.items.iter().any(|item| is_container(&item.value));
        !has_comments(value)
          && (!has_nesting || c.items.len() == 1)
          && compact_length(value) < width
          && c.items.iter().all(|item| self.collapses(&item.value))
      }
      Value::Object(c) => {
        let has_nesting = c.items.iter().any(|item| is_container(&item.value));
        !has_comments(value) && !has_nesting && compact_length(value) < width
      }
    }
  }
}

fn is_container (value: &Value) -> bool {
  !matches!(value, Value::Scalar(_))
}

fn has_comments (value: &Value) -> bool {
  match value {
    Value::Scalar(_) => false,
    Value::Array(c) | Value::Object(c) => {
      !c.end_comments.is_empty()
        || c.items.iter().any(|item| {
          !item.leading.is_empty() || !item.trailing.is_empty() || has_comments(&item.value)
        })
    }
  }
}

/// Length of the minified form, in UTF-16 code units like JavaScript's `String#length`.
fn compact_length (value: &Value) -> usize {
  match value {
    Value::Scalar(text) => text.encode_utf16().count(),
    Value::Array(c) | Value::Object(c) => {
      let commas = c.items.len().saturating_sub(1);
      let items: usize = c
        .items
        .iter()
        .map(|item| item.key.map_or(0, |key| key.encode_utf16().count() + 1) + compact_length(&item.value))
        .sum();
      2 + commas + items
    }
  }
}
