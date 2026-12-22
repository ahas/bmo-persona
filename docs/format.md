# Format

The shape the content's readers rely on. The repository's tests hold the content to it, so a reader that
keeps to this document reads the content as it is meant.

## The persona layer

`layers/base.md` is the base persona, BMO's character and its manner of speech, the same in every room. It is
markdown, and a reader takes its text trimmed of surrounding white space; a missing file reads as empty. A chat
agent's system prompt opens with it, before the chat line's own prompt, under the persona header its reader
keeps; with an empty layer the prompt carries none. It lists no people: who a person is, what they are called
and how BMO speaks to them are the brain's memories about that person, under the layer's manner by person,
which speaks 반말 to the owner alone and to everyone else 존댓말 with their messenger name and 님.

## Lore

`lore/` holds the lore library: its index, its chunks, and the source documents the chunks are cut from.

- **`lore/index.md`** is the index a reader offers the lore by.
- **`lore/chunks/<slug>.md`** is the body of the index entry with that slug.
- **`lore/bmo-character.md`, `lore/bmo-history.md`, `lore/relations.md` and `lore/work.md`** are the source
  documents. No index entry points at them, and no reader offers them as pieces.

### An index entry

- **One entry is one line:** a dash and a space, the slug, optionally white space and a scope tag in square
  brackets, then white space, an em dash, white space and the title, which runs to the end of the line.
- **The slug** is one or more lowercase ASCII letters, digits and hyphens.
- **The scope tag** is taken as written, brackets included; an entry with none has no scope.
- **A line of any other shape is not an entry:** headings, prose and blank lines are skipped.
- **The first line with a slug wins;** a later line with the same slug is ignored.
- **An entry's position** is its place among the entries in the order they first appear, counting from zero.
- **Every entry has its chunk, and every chunk has its entry.**

## Placeholders

A personal value in the persona layer is replaced by a placeholder.

- **A placeholder is two opening braces, a key and two closing braces.** A key is one or more words of lowercase
  ASCII letters, digits and hyphens, joined by dots.
- **Only the keys `owner.name` and `owner.id` appear.** Their values are the deployment's, kept outside every
  repository.
- **A placeholder stands for the exact text it replaced.** Filling every placeholder in the layer with its value
  gives back the layer as its reader read it before, byte for byte.
- **A reader never sees a placeholder.** The deployment fills them in before the layer reaches its reader
  (`boundary.md`).
- **The lore holds no placeholders.**
