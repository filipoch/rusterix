//! Ratatui rendering. Pure projection of [`AppState`]; never decodes.

use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Margin, Rect};
use ratatui::style::{Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    BarChart, Block, Borders, Cell, Clear, Gauge, HighlightSpacing, Paragraph, Row, Scrollbar,
    ScrollbarOrientation, ScrollbarState, Sparkline, Table, TableState, Tabs,
};

use crate::tui::hex;
use crate::tui::semantic::{self, SemanticEngine};
use crate::tui::state::{
    AppState, DetailTab, DetailView, Focus, LayoutMode, Overlay, PromptKind, RecordHandle,
    SourceKind,
};
use crate::tui::theme;
use rusterix::meta::SemanticField;

/// Draws the whole UI, arranging panes per the active layout.
pub fn draw(frame: &mut Frame, state: &AppState, engine: Option<&SemanticEngine>) {
    // A thin meter row appears while a file streams in (load gauge) or for live
    // UDP (records/s sparkline).
    let show_meter = match state.source {
        SourceKind::File => state.loading,
        SourceKind::Udp => true,
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(if show_meter {
            vec![
                Constraint::Length(3),
                Constraint::Length(1),
                Constraint::Min(6),
                Constraint::Length(1),
            ]
        } else {
            vec![
                Constraint::Length(3),
                Constraint::Min(6),
                Constraint::Length(1),
            ]
        })
        .split(frame.area());

    draw_status(frame, chunks[0], state);
    let (body, footer) = if show_meter {
        draw_meter(frame, chunks[1], state);
        (chunks[2], chunks[3])
    } else {
        (chunks[1], chunks[2])
    };
    // The detail area's internal split direction depends on its shape: wide and
    // short → side by side; narrow and tall → stacked.
    let (detail_area, detail_horizontal) = match state.layout {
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
    // Record the detail region for mouse hit-testing.
    state.detail_area.set(detail_area);
    draw_detail(frame, detail_area, state, engine, detail_horizontal);

    draw_footer(frame, footer, state);

    if let Some(overlay) = state.overlay {
        draw_overlay(frame, state, overlay);
    }
}

/// Draws the thin meter row: a load gauge while a file streams, or a records/s
/// sparkline for live UDP.
fn draw_meter(frame: &mut Frame, area: Rect, state: &AppState) {
    match state.source {
        SourceKind::File => {
            let ratio = match state.file_total {
                Some(total) if total > 0 => (state.live_bytes as f64 / total as f64).min(1.0),
                _ => 0.0,
            };
            // For a capture, the kept-datagram count is more meaningful than the
            // ASTERIX byte total (most file bytes are packet/link headers).
            let detail = match state.pcap {
                Some(pcap) => format!("{} pkts → {} dgrams", pcap.packets, state.live_datagrams),
                None => format!(
                    "{} / {}",
                    human_bytes(state.live_bytes),
                    state.file_total.map(human_bytes).unwrap_or_default(),
                ),
            };
            let gauge = Gauge::default()
                .gauge_style(Style::default().fg(theme::ACCENT))
                .ratio(ratio)
                .label(format!("loading {:.0}%  ({detail})", ratio * 100.0));
            frame.render_widget(gauge, area);
        }
        SourceKind::Udp => {
            let data: Vec<u64> = state.rate_ring.iter().copied().collect();
            let last = data.last().copied().unwrap_or(0);
            let cols = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Length(16), Constraint::Min(0)])
                .split(area);
            frame.render_widget(
                Paragraph::new(format!("rec/s {last:<8}").fg(theme::DIM)),
                cols[0],
            );
            let spark = Sparkline::default()
                .data(&data)
                .style(Style::default().fg(theme::ACCENT));
            frame.render_widget(spark, cols[1]);
        }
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

    // Compact category summary: spell out one or two; otherwise count them
    // (the full per-category breakdown lives in the Stats tab).
    let cat_summary = match state.category_stats.len() {
        0 => "no data".to_string(),
        1..=2 => state
            .category_stats
            .iter()
            .map(|(cat, s)| match s.binding {
                Some(b) => format!("CAT{cat:03}→v{}", b.edition),
                None => format!("CAT{cat:03}→?"),
            })
            .collect::<Vec<_>>()
            .join("  "),
        n => format!("{n} categories"),
    };

    let position = match (state.selected_row(), state.total_records()) {
        (Some(row), total) => format!("{}/{total}", row + 1),
        (None, total) => format!("-/{total}"),
    };

    // Build a styled status line.
    let mut spans = vec![
        state.source_label.clone().bold(),
        " | ".fg(theme::DIM),
        cat_summary.into(),
        format!(" | rec {position} | dropped: {} | ", state.dropped).fg(theme::DIM),
        Span::styled(format!("{mode} {follow}"), theme::mode_style(state.paused)),
    ];
    // Retained-buffer gauge, shown only when a byte cap is in force.
    if let Some(max) = state.max_bytes {
        spans.push(
            format!(
                " | buf {}/{}",
                human_bytes(state.retained_bytes),
                human_bytes(max as u64)
            )
            .fg(theme::DIM),
        );
    }
    // Byte/datagram totals (the load %/rate live in the meter row below).
    match state.source {
        SourceKind::Udp => spans.push(
            format!(
                " | {} dgrams, {}",
                state.live_datagrams,
                human_bytes(state.live_bytes)
            )
            .into(),
        ),
        SourceKind::File => {
            // For a capture, surface the de-encapsulation tally (packets seen,
            // datagrams kept, packets skipped) and flag a truncated capture.
            if let Some(pcap) = state.pcap {
                let mut segment =
                    format!(" | {} pkts → {} dgrams", pcap.packets, state.live_datagrams);
                if pcap.skipped() > 0 {
                    segment.push_str(&format!(", {} skipped", pcap.skipped()));
                }
                spans.push(segment.fg(theme::DIM));
                if pcap.truncated {
                    spans.push(" truncated".fg(theme::ERROR));
                }
            }
        }
    }
    if !state.errors.is_empty() {
        spans.push(format!(" | {} errors (E)", state.errors.len()).fg(theme::ERROR));
    }
    if !state.filter.is_empty() {
        spans.push(format!(" | filter: {}", state.filter.raw).fg(theme::ACCENT));
    }
    if let Some(msg) = &state.message {
        spans.push(" | ".fg(theme::DIM));
        spans.push(msg.clone().into());
    }

    let para = Paragraph::new(Line::from(spans)).block(
        Block::default()
            .borders(Borders::ALL)
            .title("Status".bold()),
    );
    frame.render_widget(para, area);
}

fn draw_records(frame: &mut Frame, area: Rect, state: &AppState) {
    state.records_area.set(area);
    let selected_row = state.selected_row();
    let focused = state.focus == Focus::Records;

    // Window to the viewport: build rows only for what's on screen, not the
    // whole (potentially 100k-row) set. Borders take 2 rows, header 1.
    let view_h = area.height.saturating_sub(3) as usize;
    let total = state.visible.len();
    let sel = selected_row.unwrap_or(0);
    // Stable viewport: keep the previous offset and only scroll when the
    // selection leaves it, so the selected row doesn't jump around and a click
    // lands on the same record on a second press.
    let mut offset = state.records_offset.get().min(total.saturating_sub(view_h));
    if sel < offset {
        offset = sel;
    } else if view_h > 0 && sel >= offset + view_h {
        offset = sel + 1 - view_h;
    }
    state.records_offset.set(offset);
    let end = (offset + view_h).min(total);

    let rows: Vec<Row> = state
        .visible
        .iter()
        .skip(offset)
        .take(end.saturating_sub(offset))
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
                Cell::from(
                    h.block
                        .category
                        .to_string()
                        .fg(theme::category_color(h.block.category)),
                ),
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
    let range = if total > 0 {
        format!(" {}/{} ", sel + 1, total)
    } else {
        String::new()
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
    .column_spacing(1)
    .header(Row::new(vec!["#", "cat", "itm", "sac/sic", "tod", "frns"]).bold())
    .row_highlight_style(theme::selected(focused))
    .highlight_symbol(if focused { "▶ " } else { "  " })
    .highlight_spacing(HighlightSpacing::Always)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(theme::pane_border(focused))
            .title(title)
            .title_bottom(Line::from(range).right_aligned()),
    );

    // Selection is relative to the windowed slice.
    let mut ts = TableState::default();
    ts.select(selected_row.map(|row| row.saturating_sub(offset)));
    frame.render_stateful_widget(table, area, &mut ts);

    if total > view_h {
        render_scrollbar(frame, area, sel, total);
    }
}

/// Draws the detail area: a tab bar (Inspect / Errors / Stats) plus the
/// selected tab's content.
fn draw_detail(
    frame: &mut Frame,
    area: Rect,
    state: &AppState,
    engine: Option<&SemanticEngine>,
    horizontal: bool,
) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(0)])
        .split(area);
    draw_tab_bar(frame, rows[0], state);
    let content = rows[1];

    match state.detail_tab {
        DetailTab::Inspect => draw_inspect(frame, content, state, engine, horizontal),
        DetailTab::Errors => {
            // Clear stale inspect geometry so clicks don't mis-resolve.
            state.semantic_area.set(Rect::default());
            state.semantic_total_lines.set(0);
            state.hex_area.set(Rect::default());
            let focused = state.focus == Focus::Detail;
            draw_pane(frame, content, "Errors", focused, error_lines(state));
        }
        DetailTab::Stats => {
            state.semantic_area.set(Rect::default());
            state.semantic_total_lines.set(0);
            state.hex_area.set(Rect::default());
            draw_stats(frame, content, state);
        }
    }
}

/// Draws the detail tab bar.
fn draw_tab_bar(frame: &mut Frame, area: Rect, state: &AppState) {
    let titles = ["Inspect", "Errors", "Stats"];
    let tabs = Tabs::new(titles)
        .select(state.detail_tab.index())
        .highlight_style(
            Style::default()
                .fg(theme::ACCENT)
                .add_modifier(Modifier::BOLD),
        )
        .divider("│");
    frame.render_widget(tabs, area);
}

/// The Inspect tab: semantic tree and/or hex, per the detail view.
fn draw_inspect(
    frame: &mut Frame,
    area: Rect,
    state: &AppState,
    engine: Option<&SemanticEngine>,
    horizontal: bool,
) {
    let focused = state.focus == Focus::Detail;
    let Some(handle) = state.selected_handle() else {
        let para = Paragraph::new("no record selected".fg(theme::DIM))
            .block(Block::default().borders(Borders::ALL).title("Detail"));
        frame.render_widget(para, area);
        return;
    };

    // A pane that is not drawn this frame must not keep last frame's rectangle:
    // mouse hit-testing and the page keys both ask whether the pointer is over a
    // pane, and a stale rect answers yes for a pane that is no longer there.
    match state.detail {
        DetailView::Hex => {
            state.semantic_area.set(Rect::default());
            state.semantic_total_lines.set(0);
            draw_hex(frame, area, handle, state, focused);
        }
        DetailView::Semantic => {
            state.hex_area.set(Rect::default());
            draw_semantic(frame, area, handle, state, engine, focused);
        }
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
            draw_hex(frame, halves[1], handle, state, focused);
        }
    }
}

/// The Stats tab: a per-category breakdown (binding, records, errors) above a
/// record-count bar chart.
fn draw_stats(frame: &mut Frame, area: Rect, state: &AppState) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(theme::pane_border(state.focus == Focus::Detail))
        .title("Stats — categories");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if state.category_stats.is_empty() {
        frame.render_widget(Paragraph::new("no data".fg(theme::DIM)), inner);
        return;
    }

    let ncats = state.category_stats.len() as u16;
    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(ncats), Constraint::Min(3)])
        .split(inner);

    // Per-category list: binding, records, errors (color-coded by category).
    let lines: Vec<Line> = state
        .category_stats
        .iter()
        .map(|(cat, s)| {
            let label = match s.binding {
                Some(b) => format!("CAT{cat:03}→v{}", b.edition),
                None => format!("CAT{cat:03}→?"),
            };
            let mut spans = vec![
                label.fg(theme::category_color(*cat)).bold(),
                format!("  {} rec", s.records).into(),
            ];
            if s.errors > 0 {
                spans.push(format!("  {} err", s.errors).fg(theme::ERROR));
            }
            Line::from(spans)
        })
        .collect();
    frame.render_widget(Paragraph::new(lines), parts[0]);

    let labels: Vec<(String, u64)> = state
        .category_stats
        .iter()
        .map(|(cat, s)| (format!("CAT{cat:03}"), s.records))
        .collect();
    let data: Vec<(&str, u64)> = labels.iter().map(|(l, v)| (l.as_str(), *v)).collect();
    let chart = BarChart::default()
        .data(&data)
        .bar_width(9)
        .bar_gap(2)
        .bar_style(Style::default().fg(theme::ACCENT))
        .value_style(
            Style::default()
                .fg(ratatui::style::Color::Black)
                .bg(theme::ACCENT),
        );
    frame.render_widget(chart, parts[1]);
}

/// Draws the hex pane and records its geometry for click→item mapping.
fn draw_hex(frame: &mut Frame, area: Rect, handle: &RecordHandle, state: &AppState, focused: bool) {
    let start = handle
        .meta()
        .items
        .iter()
        .map(|i| i.off as usize)
        .min()
        .unwrap_or(0);
    state.hex_area.set(area);
    state.hex_start.set(start);
    draw_pane(frame, area, "Hex", focused, hex_view(handle, state));
}

/// Draws the semantic tree, auto-scrolling so the inspected item stays visible
/// and applying whatever the user has scrolled past that.
fn draw_semantic(
    frame: &mut Frame,
    area: Rect,
    handle: &RecordHandle,
    state: &AppState,
    engine: Option<&SemanticEngine>,
    focused: bool,
) {
    let (lines, selected_line, line_items) = semantic_tree(handle, state, engine);
    let inner = area.height.saturating_sub(2) as usize;
    let auto_scroll = match selected_line {
        Some(line) if inner > 0 && line >= inner => line - inner + 1,
        _ => 0,
    };
    // The auto-scroll only guarantees the item's header is on screen. A
    // repetitive item can be far taller than the pane, so once the user scrolls
    // the pane themselves their position takes over until the selection moves.
    let max_scroll = lines.len().saturating_sub(inner);
    let scroll = state
        .semantic_user_scroll()
        .unwrap_or(auto_scroll)
        .min(max_scroll);
    // Record geometry + line→item map so a click can select the item under it.
    state.semantic_area.set(area);
    state.semantic_scroll.set(scroll);
    state.semantic_total_lines.set(lines.len());
    *state.semantic_line_items.borrow_mut() = line_items;
    draw_scrolled(frame, area, "Semantic", focused, lines, scroll);
}

/// Renders `lines` into a bordered pane with no scroll (short content).
fn draw_pane(frame: &mut Frame, area: Rect, title: &str, focused: bool, lines: Vec<Line<'static>>) {
    draw_scrolled(frame, area, title, focused, lines, 0);
}

/// Renders `lines` into a bordered, titled pane scrolled by `scroll` rows, with
/// a scrollbar when the content overflows.
fn draw_scrolled(
    frame: &mut Frame,
    area: Rect,
    title: &str,
    focused: bool,
    lines: Vec<Line<'static>>,
    scroll: usize,
) {
    let total = lines.len();
    let inner = area.height.saturating_sub(2) as usize;
    // Drop the scrolled-past lines rather than handing the offset to
    // `Paragraph::scroll`, whose offset is a `u16`: a repetitive item can render
    // well past 65535 lines, where that offset wraps and the pane shows an
    // unrelated part of the tree while click hit-testing still uses the true
    // scroll. Slicing also keeps rendering proportional to the viewport.
    let visible = lines
        .into_iter()
        .skip(scroll)
        .take(inner)
        .collect::<Vec<_>>();
    let para = Paragraph::new(visible).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(theme::pane_border(focused))
            .title(title.to_string()),
    );
    frame.render_widget(para, area);

    if total > inner {
        // The scrollbar reports a scroll position, so it is told how many
        // distinct positions there are, not how many lines exist.
        render_scrollbar(frame, area, scroll, total - inner + 1);
    }
}

/// Renders a vertical scrollbar inside `area`'s right border.
///
/// `positions` is the number of distinct places the pane can sit at, and
/// `position` is the current one. Arrow heads are deliberately omitted: they
/// would eat two track rows, and the click/drag hit-tests in `event.rs` map the
/// full track linearly onto the position range, so the drawn thumb would sit
/// two rows away from the pointer and could never reach the end.
fn render_scrollbar(frame: &mut Frame, area: Rect, position: usize, positions: usize) {
    let mut sb_state = ScrollbarState::new(positions)
        .position(position)
        // One row per position, so the thumb tracks the pointer linearly.
        .viewport_content_length(1);
    let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight);
    frame.render_stateful_widget(
        scrollbar,
        area.inner(Margin {
            vertical: 1,
            horizontal: 0,
        }),
        &mut sb_state,
    );
}

/// Builds the semantic tree for the selected record: one header per item (FRN,
/// token, description, byte length) with its decoded fields nested beneath.
/// Items are shown in FRN (wire) order so the tree lines up with the hex
/// offsets. The inspected item is highlighted.
fn semantic_tree(
    handle: &RecordHandle,
    state: &AppState,
    engine: Option<&SemanticEngine>,
) -> (Vec<Line<'static>>, Option<usize>, Vec<Option<usize>>) {
    let meta = handle.meta();
    if meta.items.is_empty() {
        return (
            vec!["record has no items".fg(theme::DIM).into()],
            None,
            vec![None],
        );
    }

    let resources = engine.and_then(|e| e.resources(handle.block.binding));
    let record = engine.and_then(|e| semantic::record_for(e, &handle.block, handle.record_idx));
    let select_active = state.focus == Focus::Detail;

    let mut lines = Vec::new();
    // Parallel to `lines`: which item index each line belongs to (for clicks).
    let mut line_items: Vec<Option<usize>> = Vec::new();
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
        line_items.push(Some(idx));

        if let (Some(token), Some(record)) = (token, record)
            && let Some(fields) = record.items.get(token)
        {
            shown_tokens.push(token.clone());
            push_field_lines(&mut lines, &mut line_items, fields, Some(idx), selected);
        }
    }

    // Surface any decoded items that didn't map to a structural FRN (e.g. nested
    // constructs) so no decoded data is silently dropped. These aren't
    // selectable items, so they map to None.
    if let Some(record) = record {
        for (token, fields) in &record.items {
            if shown_tokens.iter().any(|t| t == token) {
                continue;
            }
            lines.push(Line::from(token.clone().fg(theme::ACCENT).bold()));
            line_items.push(None);
            push_field_lines(&mut lines, &mut line_items, fields, None, false);
        }
    }

    (lines, selected_line, line_items)
}

/// An item header line: `FRN n  TOKEN  Description  (lenB)`.
fn item_header(
    frn: u16,
    len: u16,
    token: Option<&str>,
    desc: Option<&str>,
    selected: bool,
) -> Line<'static> {
    let mut spans = vec![format!("FRN {frn:<3}").fg(theme::KEY)];
    if let Some(token) = token {
        spans.push(format!(" {token:<5}").fg(theme::ACCENT).bold());
    }
    if let Some(desc) = desc {
        spans.push(format!(" {desc}").into());
    }
    spans.push(format!("  ({len}B)").fg(theme::DIM));

    let line = Line::from(spans);
    if selected { line.reversed() } else { line }
}

/// An `[n]` marker introducing one element of a repetitive item.
fn element_header(element: u32, highlight: bool) -> Line<'static> {
    let line = Line::from(vec![
        "    ".into(),
        format!("[{element}]").fg(theme::ACCENT),
    ]);
    if highlight { line.reversed() } else { line }
}

/// Appends an item's fields, grouping repetitive items element by element.
fn push_field_lines(
    lines: &mut Vec<Line<'static>>,
    line_items: &mut Vec<Option<usize>>,
    fields: &[SemanticField],
    owner: Option<usize>,
    highlight: bool,
) {
    let mut current_element = None;
    for field in fields {
        if field.element.is_some() && field.element != current_element {
            current_element = field.element;
            lines.push(element_header(field.element.unwrap_or(0), highlight));
            line_items.push(owner);
        }
        lines.push(field_line(
            &field.field,
            &semantic::format_field_value(&field.value),
            highlight,
        ));
        line_items.push(owner);
    }
}

/// A `field: value` line nested under an item.
fn field_line(field: &str, value: &str, highlight: bool) -> Line<'static> {
    let value_span = if highlight {
        value.to_string().fg(theme::KEY).bold()
    } else {
        value.to_string().white()
    };
    Line::from(vec![
        "    ".into(),
        field.to_string().fg(theme::DIM),
        ": ".into(),
        value_span,
    ])
}

/// Hex of the selected record. When the detail is focused, the inspected item's
/// bytes are highlighted.
fn hex_view(handle: &RecordHandle, state: &AppState) -> Vec<Line<'static>> {
    let meta = handle.meta();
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

/// Draws the centered help overlay over the UI.
fn draw_overlay(frame: &mut Frame, _state: &AppState, overlay: Overlay) {
    let (title, lines) = match overlay {
        Overlay::Help => ("Help — keys (any key closes)", help_lines()),
    };
    let area = frame
        .area()
        .centered(Constraint::Percentage(72), Constraint::Percentage(72));
    frame.render_widget(Clear, area);
    let para = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme::ACCENT))
            .title(title.bold()),
    );
    frame.render_widget(para, area);
}

fn help_lines() -> Vec<Line<'static>> {
    const KEYS: [(&str, &str); 20] = [
        ("q", "quit"),
        ("p", "pause/resume (ingest continues)"),
        ("j / k, ↑ / ↓", "move in the focused pane"),
        (
            "PgUp/PgDn, ^u/^d",
            "page records / scroll Semantic by lines",
        ),
        ("mouse wheel", "scroll the pane under the cursor"),
        ("click", "select row / item; click selected row to dive"),
        ("tab / enter", "dive Records → Detail"),
        ("esc", "back to Records / close prompt"),
        ("G / End", "jump to newest, follow"),
        ("g / Home", "jump to oldest"),
        ("v", "cycle detail view (split / semantic / hex)"),
        ("L", "cycle layout (stacked / side)"),
        ("[ / ]", "switch detail tab (Inspect/Errors/Stats)"),
        (
            "/",
            "filter: and/or/not, cat= sac= fl>=350 I040.RHO<50 text=",
        ),
        (
            "  ↑/↓  ←/→",
            "in prompt: history · move cursor (live as you type)",
        ),
        ("f / n / N", "find next match / repeat fwd / back"),
        (":", "goto record by # (global index)"),
        ("s / S / e", "save block / save visible .bin / export text"),
        ("E / C", "Errors tab / Stats tab"),
        ("?", "this help"),
    ];
    KEYS.iter()
        .map(|(key, desc)| {
            Line::from(vec![
                format!("  {key:<14}").fg(theme::KEY).bold(),
                (*desc).into(),
            ])
        })
        .collect()
}

fn error_lines(state: &AppState) -> Vec<Line<'static>> {
    if state.errors.is_empty() {
        return vec!["  no decode errors".fg(theme::DIM).into()];
    }
    state
        .errors
        .iter()
        .rev()
        .take(500)
        .map(|row| {
            Line::from(vec![
                format!("  blk#{} CAT{:03}  ", row.global_block_idx, row.category).fg(theme::ERROR),
                row.message.clone().into(),
            ])
        })
        .collect()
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

fn draw_footer(frame: &mut Frame, area: Rect, state: &AppState) {
    // When a prompt is open, the footer becomes the input line.
    if let Some(prompt) = &state.prompt {
        let chars: Vec<char> = prompt.input.chars().collect();
        let cursor = prompt.cursor.min(chars.len());
        let at_end = cursor == chars.len();

        // Ghost suffix = the first match's remainder (only when not cycling).
        let ghost: Option<String> = state.completion.as_ref().and_then(|c| {
            if c.cycle_idx.is_some() {
                return None;
            }
            let word_len = cursor.saturating_sub(c.start);
            c.matches
                .first()
                .map(|m| m.chars().skip(word_len).collect::<String>())
                .filter(|s| !s.is_empty())
        });

        let mut spans = vec![format!("{}> ", prompt.kind.label()).fg(theme::KEY).bold()];
        if at_end {
            // Whole input, then the cursor on the ghost (dim) or a blank.
            spans.push(chars.iter().collect::<String>().into());
            match ghost.as_deref() {
                Some(suffix) => {
                    let mut g = suffix.chars();
                    let first = g.next().unwrap();
                    spans.push(first.to_string().reversed().dim());
                    spans.push(g.collect::<String>().dim());
                }
                None => spans.push(" ".reversed()),
            }
        } else {
            // Cursor mid-line: highlight the char under it.
            spans.push(chars[..cursor].iter().collect::<String>().into());
            spans.push(chars[cursor].to_string().reversed());
            spans.push(chars[cursor + 1..].iter().collect::<String>().into());
        }

        // A per-kind status/hint after the input.
        let status = match prompt.kind {
            PromptKind::Filter => match crate::tui::filter::Filter::parse(&prompt.input) {
                Ok(f) if f.is_empty() => "  (all)".fg(theme::DIM),
                Ok(_) => format!("  ({} matched)", state.visible_count()).fg(theme::OK),
                Err(_) => "  (invalid)".fg(theme::ERROR),
            },
            PromptKind::Search => match crate::tui::filter::Filter::parse(&prompt.input) {
                Ok(_) => "  (enter → next · n/N repeat)".fg(theme::DIM),
                Err(_) => "  (invalid)".fg(theme::ERROR),
            },
            PromptKind::Goto => "  (record # → enter)".fg(theme::DIM),
        };
        spans.push(status);
        // When several candidates match, hint that Tab cycles them.
        if let Some(c) = &state.completion
            && c.matches.len() > 1
        {
            spans.push(format!("  [{} ⇥]", c.matches.len()).fg(theme::ACCENT));
        }
        spans.push("   (tab complete · esc cancel · ↑↓ history)".fg(theme::DIM));

        frame.render_widget(Paragraph::new(Line::from(spans)), area);
        return;
    }

    let footer = "q quit | j/k move | tab dive | / filter | f find | n/N next | : goto | v view | L layout | [ ] tabs | s save | S save all | e export | ? help";
    frame.render_widget(Paragraph::new(footer.fg(theme::DIM)), area);
}
