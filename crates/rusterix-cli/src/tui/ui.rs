//! Ratatui rendering. Pure projection of [`AppState`]; never decodes.

use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, Cell, List, ListItem, ListState, Paragraph, Row, Table, TableState,
};

use crate::tui::hex;
use crate::tui::semantic::{self, SemanticEngine};
use crate::tui::state::{AppState, DetailView, Focus, RecordHandle};

/// Draws the whole UI.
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

    // Master (left) / detail (right) split, both full height.
    let main = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(58), Constraint::Percentage(42)])
        .split(chunks[1]);

    // Left column: records (most of the height) + a compact categories pane.
    let cat_rows = state.category_stats.len().max(1) as u16;
    let cat_height = (cat_rows + 3).clamp(4, 9);
    let left = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(cat_height)])
        .split(main[0]);
    draw_records(frame, left[0], state);
    draw_categories(frame, left[1], state);

    // Right column: item list on top, detail/semantic filling the rest.
    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(main[1]);
    draw_items(frame, right[0], state, engine);
    draw_detail(frame, right[1], state, engine);

    draw_footer(frame, chunks[2], state);
}

fn draw_status(frame: &mut Frame, area: Rect, state: &AppState) {
    let mode = if state.paused { "PAUSED" } else { "LIVE" };
    let follow = if state.follow { "follow" } else { "inspect" };

    let bindings: Vec<String> = state
        .category_stats
        .values()
        .map(|s| {
            let edition = s.binding.edition;
            if s.errors > 0 {
                format!("CAT{:03}→v{edition} ({} err)", s.binding.category, s.errors)
            } else {
                format!("CAT{:03}→v{edition}", s.binding.category)
            }
        })
        .collect();

    let position = match (state.selected_row(), state.total_records()) {
        (Some(row), total) => format!("{}/{total}", row + 1),
        (None, total) => format!("-/{total}"),
    };
    let mut line = format!(
        "{} | {} | rec {position} | dropped: {} | {mode} {follow}",
        state.source_label,
        if bindings.is_empty() {
            "no data".to_string()
        } else {
            bindings.join("  ")
        },
        state.dropped,
    );
    if let Some(msg) = &state.message {
        line.push_str(" | ");
        line.push_str(msg);
    }

    let para = Paragraph::new(line).block(Block::default().borders(Borders::ALL).title("Status"));
    frame.render_widget(para, area);
}

fn draw_categories(frame: &mut Frame, area: Rect, state: &AppState) {
    let rows: Vec<Row> = state
        .category_stats
        .values()
        .map(|s| {
            Row::new(vec![
                Cell::from(format!("CAT{:03}", s.binding.category)),
                Cell::from(s.records.to_string()),
                Cell::from(s.errors.to_string()),
            ])
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Length(7),
            Constraint::Length(9),
            Constraint::Length(6),
        ],
    )
    .header(
        Row::new(vec!["cat", "records", "err"])
            .style(Style::default().add_modifier(Modifier::BOLD)),
    )
    .block(Block::default().borders(Borders::ALL).title("Categories"));

    frame.render_widget(table, area);
}

fn draw_records(frame: &mut Frame, area: Rect, state: &AppState) {
    let selected_row = state.selected_row();
    let focused = state.focus == Focus::Records;

    let rows: Vec<Row> = state
        .records
        .iter()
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

    let title = format!("Records ({})", state.total_records());
    let border_style = pane_border(focused);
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
            .border_style(border_style)
            .title(title),
    );

    let mut ts = TableState::default();
    ts.select(selected_row);
    frame.render_stateful_widget(table, area, &mut ts);
}

fn draw_items(frame: &mut Frame, area: Rect, state: &AppState, engine: Option<&SemanticEngine>) {
    let focused = state.focus == Focus::Items;
    let handle = state.selected_handle();

    let labels = handle.and_then(|h| engine.and_then(|e| e.resources(h.block.binding)));

    let items: Vec<ListItem> = match handle {
        Some(h) => h
            .meta()
            .items
            .iter()
            .map(|item| {
                // Mark REF-profile items; CAT items are the common case and need
                // no prefix.
                let prefix = match item.profile {
                    rusterix::decode::ProfileId::Ref => "REF ",
                    rusterix::decode::ProfileId::Cat => "",
                };
                let label = labels
                    .as_ref()
                    .and_then(|r| r.labels.get(&item.frn))
                    .map(String::as_str)
                    .unwrap_or("?");
                ListItem::new(Line::from(vec![
                    Span::styled(
                        format!("{prefix}FRN {:<3}", item.frn),
                        Style::default().fg(Color::Yellow),
                    ),
                    Span::raw(format!(" {label}")),
                    Span::styled(
                        format!("  ({}B)", item.len),
                        Style::default().fg(Color::DarkGray),
                    ),
                ]))
            })
            .collect(),
        None => Vec::new(),
    };

    let list = List::new(items)
        .highlight_style(highlight_style(focused))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(pane_border(focused))
                .title("Items"),
        );

    let mut ls = ListState::default();
    if handle.is_some() {
        ls.select(Some(state.selected_item));
    }
    frame.render_stateful_widget(list, area, &mut ls);
}

fn draw_detail(frame: &mut Frame, area: Rect, state: &AppState, engine: Option<&SemanticEngine>) {
    let Some(handle) = state.selected_handle() else {
        let para = Paragraph::new("no record selected")
            .block(Block::default().borders(Borders::ALL).title("Detail"));
        frame.render_widget(para, area);
        return;
    };

    match state.detail {
        DetailView::Hex => {
            draw_pane(frame, area, "Detail / Hex", hex_view(handle, state));
        }
        DetailView::Semantic => {
            let lines = semantic_view(handle, state, engine).unwrap_or_else(|| {
                with_note("no semantic decode — showing hex", hex_view(handle, state))
            });
            draw_pane(frame, area, "Detail / Semantic", lines);
        }
        DetailView::Split => {
            // Semantic on the left, hex on the right; selected item is
            // cross-highlighted in both.
            let halves = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
                .split(area);
            let semantic = semantic_view(handle, state, engine)
                .unwrap_or_else(|| vec![dim_line("no semantic decode")]);
            draw_pane(frame, halves[0], "Semantic", semantic);
            draw_pane(frame, halves[1], "Hex", hex_view(handle, state));
        }
    }
}

/// Renders `lines` into a bordered, titled pane.
fn draw_pane(frame: &mut Frame, area: Rect, title: &str, lines: Vec<Line<'static>>) {
    let para = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .title(title.to_string()),
    );
    frame.render_widget(para, area);
}

/// The token (e.g. `I010`) of the currently inspected item, when focus is on
/// the item list — used to cross-highlight its fields in the semantic view.
fn highlighted_token(
    handle: &RecordHandle,
    state: &AppState,
    engine: Option<&SemanticEngine>,
) -> Option<String> {
    if state.focus != Focus::Items {
        return None;
    }
    let frn = handle.meta().items.get(state.selected_item)?.frn;
    let res = engine?.resources(handle.block.binding)?;
    res.tokens.get(&frn).cloned()
}

/// Hex of the selected record with the selected item highlighted.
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

    let highlight = match meta.items.get(state.selected_item).copied() {
        Some(item) => {
            let hs = item.off as usize - start;
            hs..hs + item.len as usize
        }
        None => 0..0,
    };

    hex::hex_lines(record_bytes, start, highlight)
}

/// Semantic text of the selected record, or `None` if unavailable. The fields
/// of the inspected item (when focus is on the item list) are emphasized.
fn semantic_view(
    handle: &RecordHandle,
    state: &AppState,
    engine: Option<&SemanticEngine>,
) -> Option<Vec<Line<'static>>> {
    let engine = engine?;
    let block = engine.semantic_block(&handle.block)?;
    let record = block
        .records()
        .iter()
        .find(|r| r.record_idx == handle.record_idx)?;

    let token = highlighted_token(handle, state, Some(engine));
    Some(
        semantic::render_record(record, token.as_deref())
            .into_iter()
            .map(|rl| {
                let hl = rl.highlight;
                match rl.line {
                    semantic::SemanticLine::Item(item) => {
                        let style = Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD);
                        let style = if hl {
                            style.add_modifier(Modifier::REVERSED)
                        } else {
                            style
                        };
                        Line::from(Span::styled(item, style))
                    }
                    semantic::SemanticLine::Field(field, value) => {
                        let value_style = if hl {
                            Style::default()
                                .fg(Color::Yellow)
                                .add_modifier(Modifier::BOLD)
                        } else {
                            Style::default().fg(Color::White)
                        };
                        Line::from(vec![
                            Span::raw("  "),
                            Span::styled(field, Style::default().fg(Color::DarkGray)),
                            Span::raw(": "),
                            Span::styled(value, value_style),
                        ])
                    }
                    semantic::SemanticLine::Note(note) => dim_line(&note),
                }
            })
            .collect(),
    )
}

fn dim_line(text: &str) -> Line<'static> {
    Line::from(Span::styled(
        text.to_string(),
        Style::default().fg(Color::DarkGray),
    ))
}

fn with_note(note: &str, mut lines: Vec<Line<'static>>) -> Vec<Line<'static>> {
    lines.insert(0, dim_line(note));
    lines
}

fn draw_footer(frame: &mut Frame, area: Rect, _state: &AppState) {
    let footer =
        "q quit | p pause | j/k move | tab dive | esc back | G newest | v view | / filter | ? help";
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
