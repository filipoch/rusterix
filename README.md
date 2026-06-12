# rusterix

ASTERIX decode/encode toolkit in Rust.

`rusterix` provides generated typed bindings for supported ASTERIX categories
plus untyped runtime APIs for dynamic tooling, raw rewrites, event/view decode,
and inspection.

This repository is preparing for its first source release. Crates are marked
`publish = false`; crates.io publishing is not enabled yet.

## API Shape

- `rusterix::typed::catXXX`: latest typed module for normal category-specific code.
- `rusterix::typed::editions::catXXX::vM_N`: pinned CAT edition.
- `rusterix::untyped::{latest, bind}`: dynamic, raw, event, and view workflows.
- `rusterix::meta`: optional selector metadata and semantic rendering helpers.

Executable examples are the primary API demonstrations.

## Examples

| Workflow | Command |
| --- | --- |
| Typed CAT048 encode/decode | `cargo run --example encode_typed_sample` |
| Raw FRN encode/decode | `cargo run --example encode_raw_sample` |
| Explicit binding with view/event decode | `cargo run --example untyped_view_event_sample` |
| Mixed typed/raw rewrite | `cargo run --example mixed_workflow_sample` |
| Typed stream decode | `cargo run --example typed_api_sample` |
| Untyped stream roundtrip | `cargo run --example stream_roundtrip_sample` |
| CAT048 SAC/SIC rewrite | `cargo run --example rewrite_cat048_sac_sic` |
| Semantic rendering | `cargo run --features meta --example semantic_render_sample` |

## Command-line interface

The `rusterix-cli` crate builds a `rusterix` binary: a terminal UI for browsing
captures and live feeds, plus non-interactive `decode`, `validate`, `rewrite`,
and `extract` commands. It reads raw ASTERIX block streams or pcap/pcapng
captures (auto-detected).

| Command | Purpose |
| --- | --- |
| `rusterix file <path>` | Inspect a capture in the TUI. |
| `rusterix udp <addr>` | Monitor a live UDP feed (incl. multicast) in the TUI. |
| `rusterix decode <path>` | Decode and summarize (text/JSON/NDJSON). |
| `rusterix validate <path>` | Decode every block, report pass/fail. |
| `rusterix rewrite <path>` | Set SAC/SIC and write the result out. |
| `rusterix extract <path>` | De-encapsulate a pcap into raw ASTERIX. |
| `rusterix meta <category>` | Print a category's item layout. |

```sh
cargo run -p rusterix-cli -- decode sample.pcap --cat auto
```

See [`crates/rusterix-cli/README.md`](crates/rusterix-cli/README.md) for the
full command reference, TUI keys, and the filter language.

## Supported Categories

Supported categories: CAT001, CAT002, CAT004, CAT007, CAT008, CAT009, CAT010,
CAT011, CAT015, CAT016, CAT017, CAT018, CAT019, CAT020, CAT021, CAT023,
CAT025, CAT032, CAT034, CAT048, CAT062, CAT063, CAT065, CAT150, CAT205,
CAT240, CAT247.

Latest typed modules are exposed under `rusterix::typed::catXXX`; pinned
editions are under `rusterix::typed::editions`.

## Features

- Core typed and untyped decode/encode APIs require no optional feature.
- `meta`: optional metadata and semantic projection helpers.

## Development

Fast local checks:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets --all-features
cargo test --workspace --all-features
cargo doc -p rusterix --all-features --no-deps
```

Release-gating workflow:

```sh
scripts/verify-local.sh --skip-bench
```
