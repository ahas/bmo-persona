**English** | [한국어](README.ko.md) | [日本語](README.ja.md) | [简体中文](README.zh-CN.md)

# bmo-persona

The base persona and the lore library of a chat agent, kept as files. The base layer is the persona the
agent's system prompt carries, BMO's character and manner of speech in every room; the lore library is an
index of chunks the agent is offered as reference. Personal values in the base layer are placeholders filled
from the deployment's own configuration. The repository runs no service: its checks hold the content to the
format its readers rely on, and its installer writes it as a brain file for the chat agent's brain.

The content is optional: no install of the set holds it. Add it once your supervisor is registered, with
`bmo extension add bmo-persona` on a package install or `bmo-testbed install --add bmo-persona` on an install from
source.

## Layout

| Folder | Holds |
|---|---|
| `layers/` | The base layer |
| `lore/` | The lore index, its chunks under `chunks/`, and the source documents the chunks are cut from |
| `src/` | The installer: the content read as `docs/format.md` states it, written as a brain file |
| `tests/` | The checks that hold the content to its format, and the installer's test |
| `docs/` | The canonical statements of the format, the boundary and personal data |

At the root stand the Cargo manifest of the installer and the checks, `testbed.toml` with its Korean ledger, `install.toml` (what installing the content on a fresh machine needs, read by the testbed's install verb), `rustfmt.toml`, the MIT `LICENSE` and `CLAUDE.md`.

## Documents

| Document | States |
|---|---|
| `docs/format.md` | The shape of the base layer, the lore index and its chunks, and the placeholders |
| `docs/boundary.md` | What the repository offers, the brain file the installer writes, how a deployment places the content, and which unit receives what |
| `docs/PERSONAL-DATA.md` | The values that never enter the repository, the two it allows, and the check that holds them |

## Version

- **The version is the set's,** read off the git tag `v<version>` when a release is made; no file in the
  repository holds it, and the package's version is a placeholder that never moves.
- **How a change counts toward the next release** is stated in `docs/boundary.md`, 「What this repository is」.

## Commands

```sh
cargo check --all-targets
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run --bin bmo-persona-install -- --out <file>
```

The last writes the brain file (`docs/boundary.md`, 「The brain file」); injecting it into a brain is the
operator's step.
