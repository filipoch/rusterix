//! Hex dump rendering with an optional highlight range.

use std::ops::Range;

use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

pub const BYTES_PER_ROW: usize = 16;
/// Columns before the first hex pair: 6-digit address + two spaces.
pub const ROW_PREFIX: usize = 8;
/// Columns per byte in the hex column (`hh ` → 3).
pub const BYTE_STRIDE: usize = 3;

/// Plain, unstyled hex dump. Stable output, kept for tests and as a future
/// plain-text export fallback.
#[allow(dead_code)]
///
/// Each row is `OOOOOO  hh hh ..  |ascii|`, base address `base`.
pub fn hex_dump(data: &[u8], base: usize) -> String {
    let mut out = String::new();
    for (row, chunk) in data.chunks(BYTES_PER_ROW).enumerate() {
        let addr = base + row * BYTES_PER_ROW;
        out.push_str(&format!("{addr:06X}  "));
        for col in 0..BYTES_PER_ROW {
            if let Some(b) = chunk.get(col) {
                out.push_str(&format!("{b:02X} "));
            } else {
                out.push_str("   ");
            }
        }
        out.push(' ');
        out.push('|');
        for b in chunk {
            out.push(if b.is_ascii_graphic() || *b == b' ' {
                *b as char
            } else {
                '.'
            });
        }
        out.push('|');
        out.push('\n');
    }
    out
}

/// Styled hex dump where bytes whose index falls in `highlight` (relative to
/// `data`) are emphasized.
pub fn hex_lines(data: &[u8], base: usize, highlight: Range<usize>) -> Vec<Line<'static>> {
    let hi = Style::default().add_modifier(Modifier::REVERSED | Modifier::BOLD);
    let normal = Style::default();

    let mut lines = Vec::new();
    for (row, chunk) in data.chunks(BYTES_PER_ROW).enumerate() {
        let row_start = row * BYTES_PER_ROW;
        let addr = base + row_start;
        let mut spans = vec![Span::raw(format!("{addr:06X}  "))];

        for col in 0..BYTES_PER_ROW {
            let idx = row_start + col;
            if let Some(b) = chunk.get(col) {
                let style = if highlight.contains(&idx) { hi } else { normal };
                spans.push(Span::styled(format!("{b:02X} "), style));
            } else {
                spans.push(Span::raw("   "));
            }
        }

        spans.push(Span::raw(" |"));
        for (col, b) in chunk.iter().enumerate() {
            let idx = row_start + col;
            let ch = if b.is_ascii_graphic() || *b == b' ' {
                *b as char
            } else {
                '.'
            };
            let style = if highlight.contains(&idx) { hi } else { normal };
            spans.push(Span::styled(ch.to_string(), style));
        }
        spans.push(Span::raw("|"));

        lines.push(Line::from(spans));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_dump() {
        let data: Vec<u8> = (0..18).collect();
        let dump = hex_dump(&data, 0);
        let expected = "\
000000  00 01 02 03 04 05 06 07 08 09 0A 0B 0C 0D 0E 0F  |................|
000010  10 11                                            |..|
";
        assert_eq!(dump, expected);
    }

    #[test]
    fn ascii_column_shows_printable() {
        let dump = hex_dump(b"AB\x00z", 0);
        assert!(dump.trim_end().ends_with("|AB.z|"));
    }
}
