//! Ratatui rendering. Pure projection of [`AppState`]; never decodes.

use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Clear, Paragraph, Row, Table, TableState};

use crate::tui::hex;
use crate::tui::semantic::{self, SemanticEngine};
use crate::tui::state::{
    AppState, DetailView, Focus, LayoutMode, Overlay, RecordHandle, SourceKind,
};

/// Draws the whole UI, arranging panes per the active layout.
pub fn draw(frame: &mut Frame, state: &AppState, engine: Option<&SemanticEngine>) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(6),
            Constraint::Length(1),
        ])
        .split(frame.area());

    draw_status(frame, chunks[0], state);

    let body = chunks[1];
    // The detail area's internal split direction depends on its shape: wide and
    // short → side by side; narrow and tall → stacked.
    let detail_horizontal = match state.layout {
        LayoutMode::Stacked => {
            let split = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
                .split(body);
            draw_records(frame, split[0], state);
            (split[1], true)
        }
        LayoutMode::Side => {
            let split = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(58), Constraint::Percentage(42)])
                .split(body);
            draw_records(frame, split[0], state);
            (split[1], false)
        }
    };
    draw_detail(
        frame,
        detail_horizontal.0,
        state,
        engine,
        detail_horizontal.1,
    );

    draw_footer(frame, chunks[2], state);

    if let Some(overlay) = state.overlay {
        draw_overlay(frame, state, overlay);
    }
}

fn draw_status(frame: &mut Frame, area: Rect, state: &AppState) {
    let mode = if state.paused {
        "PAUSED"
    } else {
        match state.source {
            SourceKind::Udp => "LIVE",
            SourceKind::File => "FILE",
        }
    };
    let follow = if state.follow { "follow" } else { "inspect" };

    // Per-category counters folded into the status line (replaces a pane).
    let cats: Vec<String> = state
        .category_stats
        .values()
        .map(|s| {
            let edition = s.binding.edition;
            let mut t = format!("CAT{:03}→v{edition} {} rec", s.binding.category, s.records);
            if s.errors > 0 {
                t.push_str(&format!(", {} err", s.errors));
            }
            t
        })
        .collect();

    let position = match (state.selected_row(), state.total_records()) {
        (Some(row), total) => format!("{}/{total}", row + 1),
        (None, total) => format!("-/{total}"),
    };
    let mut line = format!(
        "{} | {} | rec {position} | dropped: {} | {mode} {follow}",
        state.source_label,
        if cats.is_empty() {
            "no data".to_string()
        } else {
            cats.join("  ")
        },
        state.dropped,
    );
    match state.source {
        SourceKind::Udp => line.push_str(&format!(
            " | {} dgrams, {}",
            state.live_datagrams,
            human_bytes(state.live_bytes)
        )),
        SourceKind::File if state.loading => {
            line.push_str(&format!(" | loading… {}", human_bytes(state.live_bytes)));
        }
        SourceKind::File => {}
    }
    if !state.errors.is_empty() {
        line.push_str(&format!(" | {} errors (E)", state.errors.len()));
    }
    if !state.filter.is_empty() {
        line.push_str(&format!(" | filter: {}", state.filter.raw));
    }
    if let Some(msg) = &state.message {
        line.push_str(" | ");
        line.push_str(msg);
    }

    let para = Paragraph::new(line).block(Block::default().borders(Borders::ALL).title("Status"));
    frame.render_widget(para, area);
}

fn draw_records(frame: &mut Frame, area: Rect, state: &AppState) {
    let selected_row = state.selected_row();
    let focused = state.focus == Focus::Records;

    // Window to the viewport: build rows only for what's visible on screen, not
    // for the whole (potentially 100k-row) set. Borders take 2 rows, header 1.
    let view_h = area.height.saturating_sub(3) as usize;
    let total = state.visible.len();
    let sel = selected_row.unwrap_or(0);
    let offset = sel
        .saturating_sub(view_h.saturating_sub(1))
        .min(total.saturating_sub(view_h));
    let end = (offset + view_h).min(total);

    let rows: Vec<Row> = state
        .visible
        .iter()
        .skip(offset)
        .take(end - offset)
        .map(|h| {
            let meta = h.meta();
            let summary = &meta.summary;
            let src = match (summary.sac, summary.sic) {
                (Some(sac), Some(sic)) => format!("{sac}/{sic}"),
                _ => "-".to_string(),
            };
            let tod = summary
                .time_of_day
                .map(|t| format!("{t:.3}"))
                .unwrap_or_else(|| "-".to_string());
            let frns: Vec<String> = meta.items.iter().map(|i| i.frn.to_string()).collect();
            Row::new(vec![
                Cell::from(h.global_idx.to_string()),
                Cell::from(h.block.category.to_string()),
                Cell::from(meta.items.len().to_string()),
                Cell::from(src),
                Cell::from(tod),
                Cell::from(frns.join(",")),
            ])
        })
        .collect();

    let title = if state.visible_count() == state.total_records() {
        format!("Records ({})", state.total_records())
    } else if state.filter.is_empty() {
        // Counts diverge while paused (ring keeps filling, view is frozen).
        format!(
            "Records ({} shown / {} held)",
            state.visible_count(),
            state.total_records()
        )
    } else {
        format!(
            "Records ({} / {} matched)",
            state.visible_count(),
            state.total_records()
        )
    };
    let table = Table::new(
        rows,
        [
            Constraint::Length(10),
            Constraint::Length(4),
            Constraint::Length(4),
            Constraint::Length(9),
            Constraint::Length(11),
            Constraint::Min(10),
        ],
    )
    .header(
        Row::new(vec!["#", "cat", "itm", "sac/sic", "tod", "frns"])
            .style(Style::default().add_modifier(Modifier::BOLD)),
    )
    .row_highlight_style(highlight_style(focused))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(pane_border(focused))
            .title(title),
    );

    // Selection is relative to the windowed slice.
    let mut ts = TableState::default();
    ts.select(selected_row.map(|row| row.saturating_sub(offset)));
    frame.render_stateful_widget(table, area, &mut ts);
}

/// Draws the detail area: the semantic tree and/or hex, per the detail view.
fn draw_detail(
    frame: &mut Frame,
    area: Rect,
    state: &AppState,
    engine: Option<&SemanticEngine>,
    horizontal: bool,
) {
    let focused = state.focus == Focus::Detail;
    let Some(handle) = state.selected_handle() else {
        let para = Paragraph::new("no record selected")
            .block(Block::default().borders(Borders::ALL).title("Detail"));
        frame.render_widget(para, area);
        return;
    };

    match state.detail {
        DetailView::Hex => draw_pane(frame, area, "Hex", focused, hex_view(handle, state), 0),
        DetailView::Semantic => draw_semantic(frame, area, handle, state, engine, focused),
        DetailView::Split => {
            let dir = if horizontal {
                Direction::Horizontal
            } else {
                Direction::Vertical
            };
            let halves = Layout::default()
                .direction(dir)
                .constraints([Constraint::Percentage(58), Constraint::Percentage(42)])
                .split(area);
            draw_semantic(frame, halves[0], handle, state, engine, focused);
            draw_pane(frame, halves[1], "Hex", focused, hex_view(handle, state), 0);
        }
    }
}

/// Draws the semantic tree, auto-scrolling so the inspected item stays visible.
fn draw_semantic(
    frame: &mut Frame,
    area: Rect,
    handle: &RecordHandle,
    state: &AppState,
    engine: Option<&SemanticEngine>,
    focused: bool,
) {
    let (lines, selected_line) = semantic_tree(handle, state, engine);
    // Keep the selected item's header within the pane's inner height.
    let inner = area.height.saturating_sub(2) as usize;
    let scroll = match selected_line {
        Some(line) if inner > 0 && line >= inner => (line - inner + 1) as u16,
        _ => 0,
    };
    draw_pane(frame, area, "Semantic", focused, lines, scroll);
}

/// Renders `lines` into a bordered, titled pane (highlighting the border when
/// the detail area is focused), vertically scrolled by `scroll` rows.
fn draw_pane(
    frame: &mut Frame,
    area: Rect,
    title: &str,
    focused: bool,
    lines: Vec<Line<'static>>,
    scroll: u16,
) {
    let para = Paragraph::new(lines).scroll((scroll, 0)).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(pane_border(focused))
            .title(title.to_string()),
    );
    frame.render_widget(para, area);
}

/// Builds the semantic tree for the selected record: one header per item (FRN,
/// token, description, byte length) with its decoded fields nested beneath.
/// This subsumes the old item list. Items are shown in FRN (wire) order so the
/// tree lines up with the hex offsets. The inspected item is highlighted.
fn semantic_tree(
    handle: &RecordHandle,
    state: &AppState,
    engine: Option<&SemanticEngine>,
) -> (Vec<Line<'static>>, Option<usize>) {
    let meta = handle.meta();
    if meta.items.is_empty() {
        return (vec![dim_line("record has no items")], None);
    }

    let resources = engine.and_then(|e| e.resources(handle.block.binding));
    let record = engine.and_then(|e| semantic::record_for(e, &handle.block, handle.record_idx));
    let select_active = state.focus == Focus::Detail;

    let mut lines = Vec::new();
    let mut shown_tokens = Vec::new();
    let mut selected_line = None;

    for (idx, item) in meta.items.iter().enumerate() {
        let selected = select_active && idx == state.selected_item;
        if selected {
            selected_line = Some(lines.len());
        }
        let token = resources.as_ref().and_then(|r| r.tokens.get(&item.frn));
        let desc = resources.as_ref().and_then(|r| r.labels.get(&item.frn));

        lines.push(item_header(
            item.frn,
            item.len,
            token.map(String::as_str),
            desc.map(String::as_str),
            selected,
        ));

        if let (Some(token), Some(record)) = (token, record) {
            shown_tokens.push(token.clone());
            if let Some(fields) = record.items.get(token) {
                for field in fields {
                    lines.push(field_line(
                        &field.field,
                        &semantic::format_field_value(&field.value),
                        selected,
                    ));
                }
            }
        }
    }

    // Surface any decoded items that didn't map to a structural FRN (e.g.
    // nested constructs) so no decoded data is silently dropped.
    if let Some(record) = record {
        for (token, fields) in &record.items {
            if shown_tokens.iter().any(|t| t == token) {
                continue;
            }
            lines.push(item_header_token(token, false));
            for field in fields {
                lines.push(field_line(
                    &field.field,
                    &semantic::format_field_value(&field.value),
                    false,
                ));
            }
        }
    }

    (lines, selected_line)
}

/// An item header line: `FRN n  TOKEN  Description  (lenB)`.
fn item_header(
    frn: u16,
    len: u16,
    token: Option<&str>,
    desc: Option<&str>,
    selected: bool,
) -> Line<'static> {
    let mut spans = vec![Span::styled(
        format!("FRN {frn:<3}"),
        Style::default().fg(Color::Yellow),
    )];
    if let Some(token) = token {
        spans.push(Span::styled(
            format!(" {token:<5}"),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ));
    }
    if let Some(desc) = desc {
        spans.push(Span::raw(format!(" {desc}")));
    }
    spans.push(Span::styled(
        format!("  ({len}B)"),
        Style::default().fg(Color::DarkGray),
    ));

    let line = Line::from(spans);
    if selected {
        line.style(Style::default().add_modifier(Modifier::REVERSED))
    } else {
        line
    }
}

/// An item header for a decoded token with no structural FRN.
fn item_header_token(token: &str, selected: bool) -> Line<'static> {
    let line = Line::from(Span::styled(
        token.to_string(),
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    ));
    if selected {
        line.style(Style::default().add_modifier(Modifier::REVERSED))
    } else {
        line
    }
}

/// A `field: value` line nested under an item.
fn field_line(field: &str, value: &str, highlight: bool) -> Line<'static> {
    let value_style = if highlight {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    Line::from(vec![
        Span::raw("    "),
        Span::styled(field.to_string(), Style::default().fg(Color::DarkGray)),
        Span::raw(": "),
        Span::styled(value.to_string(), value_style),
    ])
}

/// Hex of the selected record. When the detail is focused, the inspected item's
/// bytes are highlighted.
fn hex_view(handle: &RecordHandle, state: &AppState) -> Vec<Line<'static>> {
    let meta = handle.meta();
    // Record byte span = min offset .. max end across its items.
    let start = meta.items.iter().map(|i| i.off as usize).min().unwrap_or(0);
    let end = meta
        .items
        .iter()
        .map(|i| i.off as usize + i.len as usize)
        .max()
        .unwrap_or(start);
    let record_bytes = &handle.block.bytes[start..end];

    let highlight = if state.focus == Focus::Detail {
        match meta.items.get(state.selected_item).copied() {
            Some(item) => {
                let hs = item.off as usize - start;
                hs..hs + item.len as usize
            }
            None => 0..0,
        }
    } else {
        0..0
    };

    hex::hex_lines(record_bytes, start, highlight)
}

/// Draws a centered modal overlay (help or error log) over the UI.
fn draw_overlay(frame: &mut Frame, state: &AppState, overlay: Overlay) {
    let (title, lines) = match overlay {
        Overlay::Help => ("Help — keys (any key closes)", help_lines()),
        Overlay::Errors => ("Decode errors (any key closes)", error_lines(state)),
    };
    let area = centered_rect(70, 70, frame.area());
    frame.render_widget(Clear, area);
    let para = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan))
            .title(title),
    );
    frame.render_widget(para, area);
}

fn help_lines() -> Vec<Line<'static>> {
    const KEYS: [(&str, &str); 13] = [
        ("q", "quit"),
        ("p", "pause/resume (ingest continues)"),
        ("j / k, ↑ / ↓", "move in the focused pane"),
        ("tab / enter", "dive Records → Detail"),
        ("esc", "back to Records / close prompt"),
        ("G / End", "jump to newest, follow"),
        ("g / Home", "jump to oldest"),
        ("v", "cycle detail view (split / semantic / hex)"),
        ("L", "cycle layout (stacked / side)"),
        ("/", "filter prompt (cat=, frn=, sac=, sic=, text=)"),
        ("s", "save selected raw block"),
        ("e", "export visible records"),
        ("? / E", "this help / error log"),
    ];
    KEYS.iter()
        .map(|(key, desc)| {
            Line::from(vec![
                Span::styled(
                    format!("  {key:<14}"),
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(*desc),
            ])
        })
        .collect()
}

fn error_lines(state: &AppState) -> Vec<Line<'static>> {
    if state.errors.is_empty() {
        return vec![dim_line("  no decode errors")];
    }
    // Show the most recent errors first.
    state
        .errors
        .iter()
        .rev()
        .take(200)
        .map(|row| {
            Line::from(vec![
                Span::styled(
                    format!("  blk#{} CAT{:03}  ", row.global_block_idx, row.category),
                    Style::default().fg(Color::Red),
                ),
                Span::raw(row.message.clone()),
            ])
        })
        .collect()
}

/// A rect centered in `area`, sized as a percentage of it.
fn centered_rect(pct_x: u16, pct_y: u16, area: Rect) -> Rect {
    let v = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - pct_y) / 2),
            Constraint::Percentage(pct_y),
            Constraint::Percentage((100 - pct_y) / 2),
        ])
        .split(area);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - pct_x) / 2),
            Constraint::Percentage(pct_x),
            Constraint::Percentage((100 - pct_x) / 2),
        ])
        .split(v[1])[1]
}

/// Compact human-readable byte count (e.g. `1.2 MB`).
fn human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

fn dim_line(text: &str) -> Line<'static> {
    Line::from(Span::styled(
        text.to_string(),
        Style::default().fg(Color::DarkGray),
    ))
}

fn draw_footer(frame: &mut Frame, area: Rect, state: &AppState) {
    // When a prompt is open, the footer becomes the input line.
    if let Some(prompt) = &state.prompt {
        let line = Line::from(vec![
            Span::styled(
                format!("{}> ", prompt.label),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(prompt.input.clone()),
            Span::styled("_", Style::default().add_modifier(Modifier::SLOW_BLINK)),
            Span::styled(
                "   (enter apply · esc cancel)",
                Style::default().fg(Color::DarkGray),
            ),
        ]);
        frame.render_widget(Paragraph::new(line), area);
        return;
    }

    let footer = "q quit | p pause | j/k move | tab dive | G newest | v view | L layout | / filter | s save | e export | E errors | ? help";
    let para = Paragraph::new(footer).style(Style::default().fg(Color::DarkGray));
    frame.render_widget(para, area);
}

fn pane_border(focused: bool) -> Style {
    if focused {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default()
    }
}

fn highlight_style(focused: bool) -> Style {
    if focused {
        Style::default()
            .bg(Color::Cyan)
            .fg(Color::Black)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().add_modifier(Modifier::REVERSED)
    }
}
