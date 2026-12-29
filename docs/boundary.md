# Boundary

What this repository offers the other units, and how each of them receives it.

## What this repository is

- **A data repository with one program:** the base persona layer and the lore library, as files (`format.md`),
  and the installer that writes them as a brain file (「The brain file」). It runs no server, exposes no API,
  calls no unit and depends on no other repository.
- **No unit's code reads this repository or its paths.** What a unit needs of the content reaches it
  through the brain's API.
- **The persona and the lore are bound for the chat agent's brain,** which serves them to their readers
  through its own API. They reach it as the brain file the installer writes. The repository knows the brain file's
  shape as the brain's boundary states it, and nothing else of the brain.
- **The version is the set's,** the git tag `v<version>` a release puts on the commit (bmo-chat's
  `docs/conventions.md`, 「Versions」); no file here holds it, and the package's version is a placeholder that
  never moves. Toward the next release, a change to anything `format.md` states counts as a major step; a
  change to the content alone as a minor one; a change to the installer or the checks alone as a patch.

## The brain file

The installer reads the content tree and writes a brain file: the SQLite database the brain's
`POST /brains/{brainId}/injections` takes, in the shape the brain's boundary states under 「Brain files」,
shape 1.

- **The command** is `bmo-persona-install --out <file>`, with `--root <dir>` for the content tree (the
  current directory where none is given) and `--name <name>` for the file's name (the package's name where
  none is given). From a checkout it runs as `cargo run --bin bmo-persona-install -- --out <file>`. A file
  standing at `--out` is replaced, and the installer prints how many layers and pieces it wrote.
- **Injecting the file** is `POST /brains/{brainId}/injections` on the brain, the file
  as the body (`application/vnd.sqlite3`). The installer calls no unit, and the repository holds no brain id.
- **The tables:** `brain_file` holds one row, shape 1, the moment of writing as `exported_at` in
  milliseconds since the epoch, and the name. `layers` and `memories` hold what follows. `subjects` and
  `memory_subjects` stand empty.
- **The layers, positioned from zero in this order:** `persona` for the base layer; then the lore's layers in
  the index's order, `lore` for the entries above every section and `lore/<heading>` for each section. Each
  layer's description says what it is, a lore section's being its heading. The `persona` layer stands with no
  piece where the base layer's text is empty, and a section with no entry is no layer.
- **A section of the lore index** is a level-two heading. An entry belongs to the section whose heading
  stands last above it, and an entry above every such heading belongs to none. Sections with the same
  heading are one layer.
- **The persona piece** is one memory, where the base layer's text is not empty: type `persona`, `persona` as
  its key, position zero in its layer, and as its text the layer as its reader takes it (`format.md`). Its
  placeholders stay as they stand. Its label is `source`, the file's path in the tree. Its importance is 8.
- **A lore piece** is one memory per index entry: type `lore`, `lore/<slug>` as its key, the entry's
  position as its position, its section's layer, and as its text the entry's chunk, trimmed. Its labels are
  `source`, the chunk's path in the tree, `title`, the entry's title, and `scope`, the entry's scope tag
  where it has one. Its importance is 5. The source documents give no piece.
- **Every memory** is `active`, its own lineage with no successor, valid from the moment of writing, with
  no hit and no confirmation, strength 1, written by `bmo-persona-install`.
- **No memory is linked to a subject:** `format.md` states no form in which the lore names a person or a
  place for a machine to read.
- **Running the installer again gives the same layer names and keys,** so an injection of the new file
  reuses the layers by name, supersedes only the pieces whose text, type or layer changed, and adds nothing
  twice.

## How a deployment places the content

- **The content is optional.** No preset of the set holds this repository: it is added to an install by name, once
  the supervisor is registered, which makes its brain.
- **The content reaches the brain as the brain file alone;** no file of this repository is copied into another
  unit's tree. Where the repository is added to an install, the after-step `install.toml` declares writes the file
  and injects it into the chat agent's brain; otherwise the operator runs the installer and injects the file.
- **The placeholders' values are the deployment's** (`format.md`, 「Placeholders」): a values file in its data
  root, kept outside every repository. The install declaration writes it and names it in the agency's settings, and
  bmo-agency fills the base persona from it.
- **This repository's testbed declaration declares no deployment of its own.**

## Who receives what

| Unit | What it receives | From where | How |
|---|---|---|---|
| bmo-agency | the base persona | bmo-brain | at a chat launch it asks the agent's brain for its persona rendered of the layer named `persona` alone (`GET /brains/{brainId}/persona?layers=persona`), fills the placeholders from the deployment's values file, and opens the system prompt with it; the agency holds no persona and no lore of its own |
| bmo-brain | the persona piece and the lore pieces, as a brain file | the installer | `POST /brains/{brainId}/injections` with the file as the body (「The brain file」); the brain keeps each piece as a memory, body and all |
| bmo-gate | lore pieces for a room that reads the lore | bmo-brain | its `system-documents` gate reads the `lore` memories the brain keeps, one library a layer, and offers them beside the system's own reference documents |

- **Another chat agent's persona** is kept by that agent's own persona repository. This repository does not
  know it, and it does not know this one.
