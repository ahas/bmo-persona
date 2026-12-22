//! The lore index read into its sections as `docs/format.md` states it.

use bmo_persona::content::{Entry, Section, sections};

#[test]
fn the_index_reads_into_sections() {
  let index = "\
# Lore

Prose before the entries.

- above \u{2014} Above every section

## The `first` part

- one \u{2014} One
- tagged [room] \u{2014} A scoped title
- Not-a-slug \u{2014} skipped, uppercase
-missing-space \u{2014} skipped
- no-dash - skipped, a hyphen and not an em dash

## Empty part

Prose only.

## The `first` part

- two \u{2014} Two
- one \u{2014} A later line with the same slug
";
  let entry = |slug: &str, scope: Option<&str>, title: &str, position| Entry {
    slug: slug.to_owned(),
    scope: scope.map(str::to_owned),
    title: title.to_owned(),
    position,
  };
  assert_eq!(
    sections(index),
    [
      Section {
        heading: None,
        entries: vec![entry("above", None, "Above every section", 0)],
      },
      Section {
        heading: Some("The first part".to_owned()),
        entries: vec![
          entry("one", None, "One", 1),
          entry("tagged", Some("[room]"), "A scoped title", 2),
          entry("two", None, "Two", 3),
        ],
      },
    ]
  );
}
