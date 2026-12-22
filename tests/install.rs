//! The installer: the brain file it writes over a file standing there, from the repository's own content,
//! holds the base persona and a piece per chunk, its layers in their order (`docs/boundary.md`, 「The brain
//! file」).

use crate::support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use bmo_persona::brain_file::{LORE_IMPORTANCE, PERSONA_IMPORTANCE, SHAPE};
use bmo_persona::content::{Entry, sections};
use rusqlite::{Connection, OpenFlags};
use support::{ROOT, files_under, read};

/// A directory of this test run's own under the temporary directory, empty.
fn scratch() -> PathBuf {
  let dir = std::env::temp_dir().join(format!("bmo-persona-install-{}", std::process::id()));
  let _ = fs::remove_dir_all(&dir);
  fs::create_dir_all(&dir).expect("the scratch directory is made");
  dir
}

/// The installer run over the repository's content, writing `out`.
fn install(out: &Path, name: &str) {
  let run = Command::new(env!("CARGO_BIN_EXE_bmo-persona-install"))
    .arg("--root")
    .arg(ROOT)
    .arg("--out")
    .arg(out)
    .arg("--name")
    .arg(name)
    .output()
    .expect("the installer runs");
  assert!(run.status.success(), "the installer fails: {}", String::from_utf8_lossy(&run.stderr));
}

fn open(path: &Path) -> Connection {
  Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).expect("the brain file opens")
}

fn count(file: &Connection, sql: &str) -> usize {
  file.query_row(sql, [], |row| row.get::<_, i64>(0)).expect("a count reads") as usize
}

/// A memory as the file holds it, with its layer's name.
#[derive(Debug)]
struct Row {
  key: String,
  kind: String,
  text: String,
  layer: String,
  position: i64,
  status: String,
  importance: i64,
  hits: i64,
  strength: f64,
  own_lineage: bool,
  live: bool,
  labels: BTreeMap<String, String>,
}

/// Every memory of the file, in id order.
fn rows(file: &Connection) -> Vec<Row> {
  let mut query = file
    .prepare(
      "SELECT m.key, m.type, m.text, l.name, m.position, m.status, m.importance, m.hits, m.strength, \
       m.lineage_id = m.id, m.superseded_by IS NULL AND m.valid_to IS NULL, m.labels \
       FROM memories m JOIN layers l ON l.id = m.layer_id ORDER BY m.id",
    )
    .expect("the memories query");
  query
    .query_map([], |row| {
      let labels: String = row.get(11)?;
      Ok(Row {
        key: row.get(0)?,
        kind: row.get(1)?,
        text: row.get(2)?,
        layer: row.get(3)?,
        position: row.get(4)?,
        status: row.get(5)?,
        importance: row.get(6)?,
        hits: row.get(7)?,
        strength: row.get(8)?,
        own_lineage: row.get(9)?,
        live: row.get(10)?,
        labels: serde_json::from_str(&labels).expect("the labels are a map of strings"),
      })
    })
    .expect("the memories read")
    .collect::<Result<_, _>>()
    .expect("every memory reads")
}

/// The file's layers by position, each name with its position.
fn layers(file: &Connection) -> Vec<(String, i64)> {
  let mut query = file
    .prepare("SELECT name, position FROM layers ORDER BY position, id")
    .expect("a query");
  query
    .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
    .expect("the layers read")
    .collect::<Result<_, _>>()
    .expect("every layer reads")
}

/// The slugs of the chunks under `lore/chunks/`.
fn chunk_slugs() -> BTreeSet<String> {
  files_under(&Path::new(ROOT).join("lore/chunks"))
    .iter()
    .filter_map(|path| path.file_name()?.to_str()?.strip_suffix(".md").map(str::to_owned))
    .collect()
}

#[test]
fn the_brain_file_holds_the_content() {
  let dir = scratch();
  let out = dir.join("persona.sqlite");
  fs::write(&out, "a file standing there").expect("a file is put at --out");
  install(&out, "a persona");
  let file = open(&out);

  let (shape, name): (i64, String) = file
    .query_row("SELECT shape, name FROM brain_file", [], |row| Ok((row.get(0)?, row.get(1)?)))
    .unwrap();
  assert_eq!((shape, name.as_str()), (SHAPE, "a persona"));
  assert_eq!(count(&file, "SELECT count(*) FROM brain_file"), 1);
  assert_eq!(count(&file, "SELECT count(*) FROM subjects"), 0, "no subject is written");
  assert_eq!(count(&file, "SELECT count(*) FROM memory_subjects"), 0, "no memory is linked");

  let sections = sections(&read("lore/index.md"));
  let section_layer = |heading: &Option<String>| match heading {
    Some(heading) => format!("lore/{heading}"),
    None => "lore".to_owned(),
  };
  let mut expected = vec!["persona".to_owned()];
  expected.extend(sections.iter().map(|section| section_layer(&section.heading)));
  let layers = layers(&file);
  let names: Vec<String> = layers.iter().map(|(name, _)| name.clone()).collect();
  assert_eq!(names, expected, "the layers stand in their order");
  let positions: Vec<i64> = layers.iter().map(|(_, position)| *position).collect();
  assert_eq!(
    positions,
    (0..layers.len() as i64).collect::<Vec<_>>(),
    "the layers are positioned from zero"
  );

  let rows = rows(&file);
  for row in &rows {
    assert_eq!(row.status, "active", "{} is active", row.key);
    assert!(row.own_lineage && row.live, "{} is a first, live version", row.key);
    assert_eq!((row.hits, row.strength), (0, 1.0), "{} is unread", row.key);
  }

  let (persona, lore): (Vec<&Row>, Vec<&Row>) = rows.iter().partition(|row| row.kind == "persona");
  let [persona] = persona[..] else { panic!("one persona piece, not {}", persona.len()) };
  let base = read("layers/base.md");
  assert!(!base.trim().is_empty(), "the base layer holds a persona");
  assert_eq!(
    (persona.key.as_str(), persona.layer.as_str(), persona.text.as_str()),
    ("persona", "persona", base.trim())
  );
  assert_eq!((persona.position, persona.importance), (0, PERSONA_IMPORTANCE));
  assert_eq!(persona.labels, BTreeMap::from([("source".to_owned(), "layers/base.md".to_owned())]));

  let by_key: BTreeMap<&str, &Row> = lore.iter().map(|row| (row.key.as_str(), *row)).collect();
  let keys: BTreeSet<String> = chunk_slugs().iter().map(|slug| format!("lore/{slug}")).collect();
  assert!(!keys.is_empty(), "there are chunks");
  assert_eq!(
    by_key.keys().map(|key| (*key).to_owned()).collect::<BTreeSet<_>>(),
    keys,
    "a lore piece per chunk"
  );
  assert_eq!(lore.len(), keys.len(), "no key is written twice");

  for section in &sections {
    for Entry {
      slug,
      scope,
      title,
      position,
    } in &section.entries
    {
      let row = by_key[format!("lore/{slug}").as_str()];
      let source = format!("lore/chunks/{slug}.md");
      let mut labels =
        BTreeMap::from([("source".to_owned(), source.clone()), ("title".to_owned(), title.clone())]);
      labels.extend(scope.iter().map(|scope| ("scope".to_owned(), scope.clone())));
      assert_eq!(row.labels, labels);
      assert_eq!(row.kind, "lore");
      assert_eq!(row.text, read(&source).trim(), "{source} is taken trimmed");
      assert_eq!((row.position, row.importance), (*position as i64, LORE_IMPORTANCE));
      assert_eq!(row.layer, section_layer(&section.heading), "{slug} stands in its section's layer");
    }
  }

  let _ = fs::remove_dir_all(&dir);
}
