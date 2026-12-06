# xim-fuzz

cargo-fuzz targets for the protocol parser (`xim-parser`) and the compound
text codec (`xim-ctext`). Nightly-only, so the crate is excluded from the
root workspace (`[workspace]` in `fuzz/Cargo.toml`) and its lockfile is not
tracked, like every other lockfile in this repository.

## Targets

| target | what it checks |
|---|---|
| `parser_request` | every `Request` that `xim_parser::read` accepts writes back to exactly `size()` bytes (every byte below `size()` touched, none past it) and reads back equal |
| `parser_values` | the same check for the value types nested in requests (`InputStyle`, `u32`, `Attribute`, `Point`, `Rectangle`, `InputStyleList`, `FontSet`, `Attr`, `Extension`, `HotKeyTriggers`, `StatusTextContent`, `TriggerKey`, `XEvent`, `CommitData`); the first input byte (mod 14) picks the type. The server reads `InputStyle`, `u32`, `Attribute` and `Point` out of attribute payloads (`src/server/connection.rs`) |
| `ctext_decode` | `compound_text_to_utf8` never panics, and an input without an ESC byte decodes as plain ISO 8859-1 (`xim-ctext/src/lib.rs`, doc comment of `compound_text_to_utf8`) |
| `ctext_roundtrip` | text encoded with `utf8_to_compound_text` / `CText` decodes back unchanged after an ESC-free ISO 8859-1 prefix, and `CText::len` / `CText::write` agree with `utf8_to_compound_text` |

## Running

```sh
rustup toolchain install nightly
cargo install cargo-fuzz
cd fuzz
./prepare-corpus.sh parser_request
cargo +nightly fuzz run parser_request -- -max_total_time=600
```

Starting inputs are assembled into `corpus/<target>/` by
`prepare-corpus.sh`, which CI runs too. It never points cargo-fuzz at
tracked files: cargo-fuzz writes what it discovers into the corpus
directory, which would bury the inputs in thousands of generated files.
`seeds/<target>/` holds only inputs that exist nowhere else as files: the
byte literals of the unit tests in `xim-parser/src/lib.rs` and
`xim-ctext/src/lib.rs`. `parser_values` seeds start with the selector byte of
their type; `ctext_roundtrip` takes structured input and has no seeds.

CI (`.github/workflows/fuzz.yml`) runs every target daily at 05:00 KST
(20:00 UTC) on the self-hosted `docker-ci` runner, 600 s per target. It
installs nightly and cargo-fuzz on each run, keeps `fuzz/corpus` across runs
through actions/cache, and uploads the crashing inputs and the logs when a
run fails. `workflow_dispatch` takes a target list and a per-target time
budget in seconds.

## Triage — a crash artifact appeared

1. Reproduce: `cargo +nightly fuzz run <target> artifacts/<target>/crash-<hash>`
2. Minimize: `cargo +nightly fuzz tmin <target> artifacts/<target>/crash-<hash>`
3. File an issue describing the minimized reproduction.
4. On a branch off master, commit the minimized input as a plain failing
   `#[test]` in the crate that owns the bug (`xim-parser` or `xim-ctext`).
5. Fix it in the same PR, so its CI run shows the red-to-green flip.
