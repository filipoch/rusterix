#!/usr/bin/env python3
"""
Build a deterministic ASTERIX benchmark corpus from one or more SQLite plot DBs.

The script extracts raw ASTERIX frames from `raw_data.data` for rows referenced
by `data.data_id` where `data.asx_cat == <category>`. It assumes the frame of
interest starts at byte 0 of each selected `raw_data` blob.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import sqlite3
import sys
from pathlib import Path
from typing import Iterable


SCRIPT_VERSION = 1


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Extract deterministic ASTERIX category corpus from plot DBs."
    )
    parser.add_argument(
        "inputs",
        nargs="*",
        help="Input .db files and/or directories containing .db files.",
    )
    parser.add_argument(
        "--glob",
        dest="globs",
        action="append",
        default=[],
        help="Additional glob pattern(s) to include input DB files.",
    )
    parser.add_argument(
        "--recursive",
        action="store_true",
        help="When inputs include directories, scan recursively for *.db.",
    )
    parser.add_argument(
        "--category",
        type=int,
        default=48,
        help="ASTERIX category to extract (default: 48).",
    )
    parser.add_argument(
        "--output",
        required=True,
        help="Output binary file path (concatenated extracted frames).",
    )
    parser.add_argument(
        "--manifest",
        help="Output manifest JSON path (default: <output>.manifest.json).",
    )
    parser.add_argument(
        "--max-frames",
        type=int,
        default=0,
        help="Stop after writing this many frames globally (0 = no limit).",
    )
    parser.add_argument(
        "--max-frames-per-db",
        type=int,
        default=0,
        help="Stop after writing this many frames per DB (0 = no limit).",
    )
    parser.add_argument(
        "--deduplicate",
        action="store_true",
        help="Drop duplicate frames globally by BLAKE2b-128 digest.",
    )
    parser.add_argument(
        "--no-input-hash",
        action="store_true",
        help="Do not compute SHA256 for input DB files in manifest.",
    )
    return parser.parse_args()


def iter_db_files(path: Path, recursive: bool) -> Iterable[Path]:
    if path.is_file():
        if path.suffix.lower() == ".db":
            yield path.resolve()
        return

    if path.is_dir():
        pattern = "**/*.db" if recursive else "*.db"
        for candidate in path.glob(pattern):
            if candidate.is_file():
                yield candidate.resolve()


def resolve_inputs(inputs: list[str], globs: list[str], recursive: bool) -> list[Path]:
    selected: set[Path] = set()

    for raw in inputs:
        p = Path(raw).expanduser()
        if not p.exists():
            raise FileNotFoundError(f"Input path does not exist: {raw}")
        for db in iter_db_files(p, recursive):
            selected.add(db)

    for pattern in globs:
        matches = list(Path().glob(pattern))
        if not matches:
            raise FileNotFoundError(f"Glob matched no files: {pattern}")
        for m in matches:
            if m.is_file() and m.suffix.lower() == ".db":
                selected.add(m.resolve())

    result = sorted(selected)
    if not result:
        raise ValueError("No input .db files found.")
    return result


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def out_sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def connect_ro(db_path: Path) -> sqlite3.Connection:
    uri = f"file:{db_path.as_posix()}?mode=ro"
    conn = sqlite3.connect(uri, uri=True)
    conn.execute("PRAGMA temp_store=MEMORY;")
    return conn


def extract_one_db(
    db_path: Path,
    category: int,
    out_fh,
    remaining_global: int,
    max_per_db: int,
    deduplicate: bool,
    seen_digests: set[bytes],
) -> tuple[dict, int]:
    stats = {
        "db_path": db_path.as_posix(),
        "rows_scanned": 0,
        "frames_written": 0,
        "bytes_written": 0,
        "skipped_too_short": 0,
        "skipped_invalid_len": 0,
        "skipped_truncated": 0,
        "skipped_wrong_prefix_category": 0,
        "skipped_duplicate": 0,
    }

    conn = connect_ro(db_path)
    cur = conn.cursor()
    query = """
        SELECT r.id, r.data
        FROM raw_data r
        JOIN (
            SELECT DISTINCT data_id
            FROM data
            WHERE asx_cat = ?
            ORDER BY data_id
        ) picked ON picked.data_id = r.id
        ORDER BY r.id
    """

    for _, blob in cur.execute(query, (category,)):
        if remaining_global == 0:
            break
        if max_per_db > 0 and stats["frames_written"] >= max_per_db:
            break

        stats["rows_scanned"] += 1
        if blob is None or len(blob) < 3:
            stats["skipped_too_short"] += 1
            continue

        prefix_cat = blob[0]
        frame_len = (blob[1] << 8) | blob[2]

        if frame_len < 3:
            stats["skipped_invalid_len"] += 1
            continue
        if frame_len > len(blob):
            stats["skipped_truncated"] += 1
            continue
        if prefix_cat != category:
            stats["skipped_wrong_prefix_category"] += 1
            continue

        frame = blob[:frame_len]
        if deduplicate:
            digest = hashlib.blake2b(frame, digest_size=16).digest()
            if digest in seen_digests:
                stats["skipped_duplicate"] += 1
                continue
            seen_digests.add(digest)

        out_fh.write(frame)
        stats["frames_written"] += 1
        stats["bytes_written"] += frame_len
        if remaining_global > 0:
            remaining_global -= 1

    conn.close()
    return stats, remaining_global


def main() -> int:
    args = parse_args()
    try:
        db_files = resolve_inputs(args.inputs, args.globs, args.recursive)
    except Exception as exc:
        print(f"input error: {exc}", file=sys.stderr)
        return 2

    out_path = Path(args.output).expanduser().resolve()
    manifest_path = (
        Path(args.manifest).expanduser().resolve()
        if args.manifest
        else Path(str(out_path) + ".manifest.json")
    )
    out_path.parent.mkdir(parents=True, exist_ok=True)
    manifest_path.parent.mkdir(parents=True, exist_ok=True)

    print(f"inputs={len(db_files)} category={args.category}", file=sys.stderr)
    for p in db_files:
        print(f"  - {p}", file=sys.stderr)

    remaining_global = args.max_frames if args.max_frames > 0 else -1
    seen_digests: set[bytes] = set()
    per_db = []
    total_frames = 0
    total_bytes = 0

    with out_path.open("wb") as out_fh:
        for db in db_files:
            stats, remaining_global = extract_one_db(
                db_path=db,
                category=args.category,
                out_fh=out_fh,
                remaining_global=remaining_global,
                max_per_db=args.max_frames_per_db,
                deduplicate=args.deduplicate,
                seen_digests=seen_digests,
            )
            if not args.no_input_hash:
                stats["db_sha256"] = sha256_file(db)
            per_db.append(stats)
            total_frames += stats["frames_written"]
            total_bytes += stats["bytes_written"]

            print(
                "db="
                f"{db.name} scanned={stats['rows_scanned']} "
                f"written={stats['frames_written']} bytes={stats['bytes_written']}",
                file=sys.stderr,
            )

            if remaining_global == 0:
                break

    manifest = {
        "script": "scripts/extract_asterix_bench.py",
        "script_version": SCRIPT_VERSION,
        "category": args.category,
        "deduplicate": bool(args.deduplicate),
        "max_frames": args.max_frames,
        "max_frames_per_db": args.max_frames_per_db,
        "input_count": len(db_files),
        "output_file": out_path.as_posix(),
        "output_sha256": out_sha256(out_path),
        "total_frames": total_frames,
        "total_bytes": total_bytes,
        "inputs": per_db,
    }

    manifest_path.write_text(
        json.dumps(manifest, ensure_ascii=True, indent=2, sort_keys=True) + "\n",
        encoding="utf-8",
    )

    print(f"output={out_path}", file=sys.stderr)
    print(f"manifest={manifest_path}", file=sys.stderr)
    print(f"frames={total_frames} bytes={total_bytes}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
