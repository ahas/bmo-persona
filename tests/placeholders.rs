//! Placeholders: only the documented keys appear, none in the lore, and no
//! brace pair that is not a whole placeholder.

use crate::support;

use std::sync::LazyLock;

use regex::Regex;
use support::{content_files, read, shown};

/// A placeholder: two opening braces, a key of dotted lowercase words, two closing braces.
static PLACEHOLDER: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"\{\{([a-z0-9-]+(?:\.[a-z0-9-]+)*)\}\}").expect("a placeholder"));

/// The keys a layer may hold.
const LAYER_KEYS: [&str; 2] = ["owner.name", "owner.id"];

/// What is wrong with the placeholders of one file at `path`.
fn wrong(path: &str, text: &str) -> Vec<String> {
  let in_lore = path.starts_with("lore/");
  let mut found: Vec<String> = PLACEHOLDER
    .captures_iter(text)
    .map(|captured| captured[1].to_owned())
    .filter(|key| in_lore || !LAYER_KEYS.contains(&key.as_str()))
    .map(|key| format!("{path}: {key}"))
    .collect();
  let left = PLACEHOLDER.replace_all(text, "");
  if left.contains("{{") || left.contains("}}") {
    found.push(format!("{path}: a brace pair that is no placeholder"));
  }
  found
}

#[test]
fn only_documented_placeholders_appear() {
  let found: Vec<String> = content_files()
    .iter()
    .flat_map(|path| {
      let path = shown(path);
      wrong(&path, &read(&path))
    })
    .collect();
  assert!(found.is_empty(), "placeholders out of place: {found:?}");
}
