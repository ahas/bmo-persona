//! The content as `docs/format.md` states it: the base persona layer, and the lore index with its entries,
//! its sections and its chunks.

use std::fs;
use std::io;
use std::path::Path;
use std::sync::LazyLock;

use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
use regex::Regex;

use crate::Error;

/// One lore index entry.
#[derive(Debug, PartialEq, Eq)]
pub struct Entry {
  pub slug: String,
  pub scope: Option<String>,
  pub title: String,
  pub position: usize,
}

/// An index line: a dash and a space, the slug, an optional bracketed scope tag, then an em dash between
/// white space and the title to the end of the line.
static ENTRY: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r"^- ([a-z0-9-]+)(?:\s+(\[[^\]]*\]))?\s+\u{2014}\s+(.+)$").expect("an index line")
});

/// The lines of `text`, each with the byte offset it starts at, ended as `str::lines` ends them.
fn lines_at(text: &str) -> impl Iterator<Item = (usize, &str)> {
  text.split_inclusive('\n').scan(0, |offset, line| {
    let at = *offset;
    *offset += line.len();
    let line = line.strip_suffix('\n').unwrap_or(line);
    Some((at, line.strip_suffix('\r').unwrap_or(line)))
  })
}

/// The entries of `index` as a reader takes them, each with the byte offset of its line.
fn located(index: &str) -> Vec<(usize, Entry)> {
  let mut kept: Vec<(usize, Entry)> = Vec::new();
  for (at, line) in lines_at(index) {
    let Some(found) = ENTRY.captures(line) else { continue };
    if kept.iter().any(|(_, entry)| entry.slug == found[1]) {
      continue;
    }
    let entry = Entry {
      slug: found[1].to_owned(),
      scope: found.get(2).map(|tag| tag.as_str().to_owned()),
      title: found[3].to_owned(),
      position: kept.len(),
    };
    kept.push((at, entry));
  }
  kept
}

/// A section of the index: a level-two heading and the entries under it, or no heading for the entries
/// above every such heading.
#[derive(Debug, PartialEq, Eq)]
pub struct Section {
  pub heading: Option<String>,
  pub entries: Vec<Entry>,
}

/// The level-two headings of `markdown`, each with the byte offset it starts at and its text trimmed.
fn headings(markdown: &str) -> Vec<(usize, String)> {
  let mut found = Vec::new();
  let mut open: Option<(usize, String)> = None;
  for (event, range) in Parser::new(markdown).into_offset_iter() {
    match event {
      Event::Start(Tag::Heading {
        level: HeadingLevel::H2,
        ..
      }) => open = Some((range.start, String::new())),
      Event::Text(text) | Event::Code(text) => {
        if let Some((_, heading)) = open.as_mut() {
          heading.push_str(&text);
        }
      }
      Event::End(TagEnd::Heading(HeadingLevel::H2)) => {
        found.extend(open.take().map(|(at, heading)| (at, heading.trim().to_owned())))
      }
      _ => {}
    }
  }
  found
}

/// The sections of `index` in the order their first entries appear: an entry belongs to the level-two
/// heading standing last above it, sections with the same heading are one, and a heading with no entry is
/// no section.
pub fn sections(index: &str) -> Vec<Section> {
  let headings = headings(index);
  let mut sections: Vec<Section> = Vec::new();
  for (at, entry) in located(index) {
    let heading = headings.iter().rev().find(|(start, _)| *start <= at).map(|(_, text)| text.clone());
    match sections.iter_mut().find(|section| section.heading == heading) {
      Some(section) => section.entries.push(entry),
      None => sections.push(Section {
        heading,
        entries: vec![entry],
      }),
    }
  }
  sections
}

/// A lore piece: an index entry with its chunk, and the path the chunk is read from.
#[derive(Debug)]
pub struct LorePiece {
  pub entry: Entry,
  pub source: String,
  pub text: String,
}

/// A section of the index with its pieces.
#[derive(Debug)]
pub struct LoreSection {
  pub heading: Option<String>,
  pub pieces: Vec<LorePiece>,
}

/// The base persona layer's file.
pub const BASE_LAYER: &str = "layers/base.md";

/// The content tree: the base persona layer's text, trimmed; and the lore, section by section.
#[derive(Debug)]
pub struct Content {
  pub base: String,
  pub lore: Vec<LoreSection>,
}

/// A file of the tree, read as text.
fn text(root: &Path, relative: &str) -> Result<String, Error> {
  fs::read_to_string(root.join(relative)).map_err(|why| Error::at(relative, why))
}

/// A layer file, read as text; a missing file reads as empty.
fn layer_text(root: &Path, relative: &str) -> Result<String, Error> {
  match fs::read_to_string(root.join(relative)) {
    Err(why) if why.kind() == io::ErrorKind::NotFound => Ok(String::new()),
    read => read.map_err(|why| Error::at(relative, why)),
  }
}

impl Content {
  /// The content tree standing at `root`.
  pub fn read(root: &Path) -> Result<Self, Error> {
    let base = layer_text(root, BASE_LAYER)?.trim().to_owned();

    let mut lore = Vec::new();
    for section in sections(&text(root, "lore/index.md")?) {
      let mut pieces = Vec::new();
      for entry in section.entries {
        let source = format!("lore/chunks/{}.md", entry.slug);
        let text = text(root, &source)?.trim().to_owned();
        pieces.push(LorePiece {
          entry,
          source,
          text,
        });
      }
      lore.push(LoreSection {
        heading: section.heading,
        pieces,
      });
    }
    Ok(Self { base, lore })
  }
}
