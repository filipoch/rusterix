# rusterix-cli

`rusterix` — an ASTERIX inspector, live monitor, and decode/convert toolkit.

The crate builds a single binary, `rusterix`, with a terminal UI for browsing
captures and live feeds plus non-interactive commands for decoding, validating,
rewriting, and extracting ASTERIX data.

> Part of the [`rusterix`](../../README.md) workspace. The binary is not yet
> published to crates.io (`publish = false`).

## Install / run

Run without installing:

```sh
cargo run -p rusterix-cli -- <command> [args]
```

Install the `rusterix` binary onto your `PATH`:

```sh
cargo install --path crates/rusterix-cli
```

The examples below assume an installed `rusterix`; otherwise prefix them with
`cargo run -p rusterix-cli --`.

## Commands

| Command | Purpose |
| --- | --- |
| `file <path>` | Inspect a capture file in the TUI. |
| `udp <addr>` | Monitor a live UDP feed in the TUI (incl. multicast). |
| `decode <path>` | Decode and print a summary (non-TUI); text/JSON/NDJSON. |
| `validate <path>` | Decode every block and report pass/fail. |
| `rewrite <path>` | Set the SAC/SIC of every record and write the result out. |
| `extract <path>` | De-encapsulate a pcap/pcapng into a raw ASTERIX stream. |
| `meta <category>` | Print a category's item layout from the metadata registry. |

Run `rusterix <command> --help` for the full flag list.

## Concepts

### Input: raw ASTERIX or a capture

Every command that reads a `<path>` accepts either:

- a **raw ASTERIX block stream** (concatenated data blocks: category byte +
  2-byte length + payload), or
- a **pcap/pcapng capture**, auto-detected by its magic number.

A capture is treated as a recorded UDP feed: each packet's UDP payload is
de-encapsulated (Ethernet/VLAN, raw IP, BSD loopback, or Linux "cooked" link
layers, over IPv4/IPv6) and framed as ASTERIX. `--udp-port <PORT>` keeps only
packets to a given destination port — useful for captures with mixed traffic.

### Category selection

ASTERIX has no on-wire edition marker, so the codec must be chosen:

- `--cat auto` (default) — detect the category per block from byte 0 and bind
  the latest edition for each.
- `--cat <n>` — force a single category (e.g. `--cat 48`).
- `--binding "CAT048 v1.32"` — pin an exact category + edition.

### Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Success. |
| `1` | Operational error (bad arguments, missing file, write failure). |
| `2` | Bad input: a finite stream decoded but contained a decode failure, malformed framing, or a truncated capture. |

`validate`, `decode`, and `extract` use code `2` so scripts can distinguish
"ran fine, data is bad" from "couldn't run".

## `file` — TUI inspector

```sh
rusterix file capture.pcap --cat auto
rusterix file feed.bin --cat 48
rusterix file capture.pcapng --udp-port 8600
```

Large files open instantly and stream in via a background reader. Records are
kept in a bounded ring (`--max-records`, default `1000000`): the whole file is
still read, but only the most recent N records are retained for browsing —
older rows are evicted and counted as `dropped` in the status bar, while the
per-category totals keep accumulating. Raise `--max-records` to keep more
(memory permitting).

Because record size varies, a count is a rough memory proxy; `--max-buffer-size`
caps the retained raw block bytes instead, accepting human-readable sizes like
`64MB` or `256MiB` (suffixes are powers of 1024). Eviction fires when either cap
is exceeded, and the status bar shows a `buf <used>/<cap>` gauge while a byte cap
is set. Unbounded when unset.

For a capture, the status bar shows `N pkts → M dgrams (K skipped)` and flags a
`truncated` capture.

## `udp` — live TUI monitor

```sh
rusterix udp 239.1.2.3:30003 --interface 0.0.0.0 --cat auto
rusterix udp 192.168.1.10:8600 --cat 48
```

A multicast destination joins the group on `--interface`; a unicast address
binds directly. Same ring eviction behaviour as `file` (`--max-records` and
`--max-buffer-size`).

## `decode` — non-TUI decode

```sh
# Fully decoded, human-readable (default level + format)
rusterix decode capture.pcap --cat auto

# Per-category tallies only
rusterix decode feed.bin --cat 48 --level counts

# Stream one JSON object per record into jq
rusterix decode feed.bin --cat auto --format ndjson | jq 'select(.category==48)'

# Just records 0..100, projecting two items
rusterix decode feed.bin --cat 48 --records 0..100 --item I010 --item I040

# What sources/categories are in this file?
rusterix decode capture.pcap --cat auto --stats --by source

# Decode a live feed for 10 seconds
rusterix decode --udp 239.1.2.3:30003 --duration 10 --format ndjson
```

Key flags:

- `--level counts|structural|semantic` (default `semantic`) — decode depth.
  `counts` = per-category tallies; `structural` = `FRN:length` item presence;
  `semantic` = fully decoded, labelled fields.
- `--format text|json|ndjson` (default `text`). `json` is one document and needs
  a finite input; `ndjson` streams records to stdout with the summary on stderr.
- `--records <RANGE>` — a half-open range like `50`, `0..100`, `10..`, `..20`.
  A finite upper bound stops the walk early and marks the summary `partial`.
- `--item <TOKEN>` (repeatable) — project only these items (requires
  `--level semantic`), e.g. `--item I010`.
- `--all-fields` — include all selectors, not just metadata-backed fields.
- `--stats` with `--by source|cat|source-cat` — aggregate into a table instead
  of dumping records.
- `--udp <addr>` / `--interface <addr>` / `--duration <secs>` — decode a live
  feed instead of a file.

For a capture, the de-encapsulation tally (and a `truncated` flag) appears in
the text header and under a `pcap` object in the JSON/NDJSON output.

## `validate` — pass/fail check

```sh
rusterix validate capture.pcap --cat auto && echo "OK"
```

Decodes every block and prints a per-category pass/fail summary ending in
`VALID` or `INVALID`. Exits `2` on any decode failure, malformed framing, or a
truncated capture — convenient as a gate in scripts.

## `rewrite` — set SAC/SIC

```sh
rusterix rewrite feed.bin --cat 48 --set-sac 17 --set-sic 34 --out out.bin
rusterix rewrite capture.pcap --cat 48 --set-sic 9 --out out.bin
```

Rewrites the Data Source Identifier (FRN 1) on every record and writes a raw
ASTERIX stream to `--out`. Requires a fixed `--cat <n>` or `--binding` (there is
no single codec to re-encode with under `--cat auto`). pcap input is
de-encapsulated and each packet re-encoded independently.

## `extract` — capture → raw ASTERIX

```sh
rusterix extract capture.pcapng --out feed.bin
rusterix extract capture.pcap --out asterix.bin --udp-port 8600
```

De-encapsulates a pcap/pcapng into a raw, concatenated ASTERIX block stream (a
raw ASTERIX input is copied through unchanged). Honors `--udp-port`. A truncated
capture writes the salvaged prefix, warns, and exits `2`.

## `meta` — category layout

```sh
rusterix meta cat048
```

Prints the item layout (FRN → token/description) for a category from the
metadata registry.

## Interactive TUI keys

Press `?` in the TUI for this list.

| Key | Action |
| --- | --- |
| `q` | Quit. |
| `p` | Pause/resume display (ingest continues). |
| `j`/`k`, `↑`/`↓` | Move in the focused pane. |
| `PgUp`/`PgDn`, `^u`/`^d` | Page / half-page jump. |
| mouse wheel | Scroll the pane under the cursor. |
| click | Select row/item; click the selected row to dive. |
| `tab`/`enter` | Dive Records → Detail. |
| `esc` | Back to Records / close the prompt. |
| `G`/`End` | Jump to newest and follow. |
| `g`/`Home` | Jump to oldest. |
| `v` | Cycle detail view (split / semantic / hex). |
| `L` | Cycle layout (stacked / side). |
| `[` / `]` | Switch detail tab (Inspect / Errors / Stats). |
| `/` | Open the filter prompt. |
| `f` / `n` / `N` | Find next match / repeat forward / back. |
| `:` | Go to a record by global index. |
| `s` / `e` | Save the selected block / export the visible records. |
| `E` / `C` | Jump to the Errors / Stats tab. |
| `?` | Help. |

## Filtering

The `/` prompt filters the records table live as you type. The mini-language
supports cheap structural predicates and lazy semantic ones:

- Equality / presence: `cat=48`, `sac=17`, `frn=1`, bare `I040` (item present).
- Comparisons & ranges: `fl>=350`, `rho<100`, `tod=30..31`.
- Generic field access: `I040.RHO>100` or bare `RHO>100`.
- Text & hex: `text=<substr>` (over the semantic render), `hex=<substr>` (over
  the record's raw bytes).
- Boolean logic: `and` / `or` / `not` and parentheses.

In the prompt, `↑`/`↓` recall history and `←`/`→`/Home/End/Backspace edit the
line. `f`/`n`/`N` reuse the filter engine to search without filtering the view.

## pcap / pcapng notes

- Both classic pcap and pcapng are auto-detected by magic number.
- Decoded layers: Ethernet (incl. stacked VLAN tags), raw IP, BSD loopback, and
  Linux "cooked" (SLL/SLL2), over IPv4/IPv6, carrying UDP.
- Non-UDP packets, IP fragments, and unsupported link types are **counted and
  skipped**, never fatal; `--udp-port` further restricts by destination port.
- A truncated/corrupt capture yields the salvaged prefix plus a `truncated`
  flag and a non-zero exit.

## Supported categories

See the [workspace README](../../README.md#supported-categories) for the list of
supported ASTERIX categories.
