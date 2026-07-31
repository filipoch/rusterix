//! Application state and the locked storage model.
//!
//! This is the part the plan marks "must not be refactored later":
//!
//! - Block bytes are stored once, shared across the block's records via
//!   `Arc<[u8]>`.
//! - Items store offsets ([`ItemRef`]), never copied bytes.
//! - The semantic decode is cached at the block level in a `OnceLock` (filled
//!   only when a record in the block is inspected). `OnceLock` (not `OnceCell`)
//!   keeps `BlockEntry: Sync` so `Arc<BlockEntry>` can cross the reader→UI
//!   channel in live mode.
//! - Selection is keyed by a stable `global_idx`, immune to ring eviction.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, OnceLock};

use ratatui::layout::Rect;
use rusterix::binding::Binding;
use rusterix::decode::ProfileId;
use rusterix::meta::{FieldValue, SemanticBlock};

use crate::tui::filter::{Filter, FilterCtx};
use crate::tui::semantic::{self, SemanticEngine};

/// Upper bound on retained prompt history, so a long session can't grow it
/// without limit. The oldest entries are dropped once exceeded.
const FILTER_HISTORY_CAP: usize = 100;

/// A reference to one decoded item within a block, by offset (no copied bytes).
#[derive(Debug, Clone, Copy)]
pub struct ItemRef {
    pub profile: ProfileId,
    pub frn: u16,
    pub off: u32,
    pub len: u16,
}

impl ItemRef {
    /// Slices this item's raw bytes out of its block.
    pub fn slice<'b>(&self, block: &'b [u8]) -> &'b [u8] {
        let start = self.off as usize;
        let end = start + self.len as usize;
        &block[start..end]
    }
}

/// A few hand-extracted fields for the records table, filled during the
/// structural pass without invoking the field engine.
#[derive(Debug, Default, Clone, Copy)]
pub struct SummaryFields {
    pub sac: Option<u8>,
    pub sic: Option<u8>,
    /// Time of day in seconds, if the category exposes it in a known FRN.
    pub time_of_day: Option<f64>,
}

/// Per-record structural metadata: cheap, carries no decoded payload.
#[derive(Debug, Clone)]
pub struct RecordMeta {
    pub items: Vec<ItemRef>,
    pub summary: SummaryFields,
}

/// One ASTERIX block: decoded structurally once on ingest; decoded
/// semantically lazily and cached here.
#[derive(Debug)]
pub struct BlockEntry {
    pub global_block_idx: u64,
    pub bytes: Arc<[u8]>,
    pub category: u8,
    pub binding: Binding,
    pub records: Vec<RecordMeta>,
    /// Filled only when a record in this block is inspected.
    pub semantic: OnceLock<SemanticBlock>,
}

/// A table row: stable identity plus a pointer back into its block. Cheap.
#[derive(Debug, Clone)]
pub struct RecordHandle {
    pub global_idx: u64,
    pub block: Arc<BlockEntry>,
    pub record_idx: usize,
}

impl RecordHandle {
    pub fn meta(&self) -> &RecordMeta {
        &self.block.records[self.record_idx]
    }
}

/// Per-category running counters shown in the status/category panes.
#[derive(Debug, Clone)]
pub struct CategoryStats {
    /// `None` until a block of this category decodes — e.g. a category seen only
    /// via errors (unsupported CAT, or corruption before any good block).
    pub binding: Option<Binding>,
    pub records: u64,
    pub errors: u64,
}

/// A decode error row for the error log.
#[derive(Debug, Clone)]
pub struct DecodeErrorRow {
    pub global_block_idx: u64,
    pub category: u8,
    pub message: String,
}

/// Which pane currently has focus (two-level master→detail).
///
/// `Detail` focuses the semantic tree, which doubles as the item navigator:
/// moving the cursor there selects an item and cross-highlights its bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Records,
    Detail,
}

/// What the detail area shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailView {
    /// Raw hex only.
    Hex,
    /// Semantic tree only.
    Semantic,
    /// Semantic tree and hex together.
    Split,
}

impl DetailView {
    /// Cycles through the views in a stable order.
    pub fn next(self) -> Self {
        match self {
            DetailView::Split => DetailView::Semantic,
            DetailView::Semantic => DetailView::Hex,
            DetailView::Hex => DetailView::Split,
        }
    }
}

/// What an open prompt does on Enter. All three share the same one-line editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptKind {
    /// Narrow the visible set to a filter expression.
    Filter,
    /// Move the selection to the next record matching a filter expression.
    Search,
    /// Jump the selection to a record by its global index.
    Goto,
}

impl PromptKind {
    pub fn label(self) -> &'static str {
        match self {
            PromptKind::Filter => "filter",
            PromptKind::Search => "search",
            PromptKind::Goto => "goto",
        }
    }
}

/// An active text-entry prompt (filter / search / goto), sharing one editor.
#[derive(Debug, Clone)]
pub struct Prompt {
    pub kind: PromptKind,
    pub input: String,
    /// Cursor position as a character index into `input`.
    pub cursor: usize,
    /// Filter text when the prompt opened, restored on Esc.
    pub original: String,
    /// Position while browsing history (`None` = editing the live draft).
    pub history_idx: Option<usize>,
    /// The in-progress text saved when history browsing began.
    pub draft: String,
}

impl Prompt {
    pub fn new(kind: PromptKind, input: String) -> Self {
        let cursor = input.chars().count();
        Self {
            kind,
            original: input.clone(),
            draft: input.clone(),
            input,
            cursor,
            history_idx: None,
        }
    }

    fn byte_at(&self, char_idx: usize) -> usize {
        self.input
            .char_indices()
            .nth(char_idx)
            .map(|(b, _)| b)
            .unwrap_or(self.input.len())
    }

    fn char_len(&self) -> usize {
        self.input.chars().count()
    }

    pub fn insert(&mut self, c: char) {
        let b = self.byte_at(self.cursor);
        self.input.insert(b, c);
        self.cursor += 1;
        self.history_idx = None;
    }

    pub fn backspace(&mut self) {
        if self.cursor > 0 {
            let b = self.byte_at(self.cursor - 1);
            self.input.remove(b);
            self.cursor -= 1;
            self.history_idx = None;
        }
    }

    pub fn delete(&mut self) {
        if self.cursor < self.char_len() {
            let b = self.byte_at(self.cursor);
            self.input.remove(b);
            self.history_idx = None;
        }
    }

    pub fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn right(&mut self) {
        self.cursor = (self.cursor + 1).min(self.char_len());
    }

    pub fn home(&mut self) {
        self.cursor = 0;
    }

    pub fn end(&mut self) {
        self.cursor = self.char_len();
    }

    /// Sets the input (e.g. from history) and moves the cursor to the end.
    fn set_input(&mut self, text: String) {
        self.input = text;
        self.cursor = self.char_len();
    }

    /// Replaces the characters in `start..cursor` with `new`, leaving the cursor
    /// at the end of the inserted text (used to apply a completion).
    pub fn replace_word(&mut self, start: usize, new: &str) {
        let chars: Vec<char> = self.input.chars().collect();
        let end = self.cursor.min(chars.len());
        let start = start.min(end);
        let mut s: String = chars[..start].iter().collect();
        s.push_str(new);
        s.extend(&chars[end..]);
        self.input = s;
        self.cursor = start + new.chars().count();
        self.history_idx = None;
    }
}

/// Completion candidates for the word at the prompt cursor. `cycle_idx` is
/// `Some` while Tab is actively cycling through them.
#[derive(Debug, Clone)]
pub struct Completion {
    /// Character index where the completed word begins.
    pub start: usize,
    /// Matching candidates, sorted.
    pub matches: Vec<String>,
    pub cycle_idx: Option<usize>,
}

/// A deferred action performed by the app loop (which holds the semantic
/// engine), requested from key handling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingAction {
    /// Save the selected record's raw block to a file.
    SaveBlock,
    /// Save the visible (filtered) raw blocks to a binary file.
    SaveVisibleBlocks,
    /// Export the visible (filtered) records to a text file.
    ExportVisible,
}

/// Where this session's records come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceKind {
    File,
    Udp,
}

/// pcap/pcapng de-encapsulation tally for the status display, mirrored from the
/// reader thread. Present only when the `file` source is a capture.
#[derive(Debug, Default, Clone, Copy)]
pub struct PcapLive {
    pub packets: u64,
    pub non_udp: u64,
    pub other_port: u64,
    pub unsupported_link: u64,
    pub truncated: bool,
}

impl PcapLive {
    /// Packets dropped for any reason (not ASTERIX-over-UDP / filtered port).
    pub fn skipped(&self) -> u64 {
        self.non_udp + self.other_port + self.unsupported_link
    }
}

/// A modal overlay drawn over the main UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Overlay {
    Help,
}

/// Which view the detail area shows, selected by a tab bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailTab {
    Inspect,
    Errors,
    Stats,
}

impl DetailTab {
    pub const ALL: [DetailTab; 3] = [DetailTab::Inspect, DetailTab::Errors, DetailTab::Stats];

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|t| *t == self).unwrap_or(0)
    }

    pub fn next(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

/// Overall pane arrangement, cycled by the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutMode {
    /// Records on top, detail on the bottom (Wireshark-style).
    Stacked,
    /// Records on the left, detail on the right.
    Side,
}

impl LayoutMode {
    pub fn next(self) -> Self {
        match self {
            LayoutMode::Stacked => LayoutMode::Side,
            LayoutMode::Side => LayoutMode::Stacked,
        }
    }
}

/// The full application state.
pub struct AppState {
    pub source_label: String,
    /// Freeze display updates (ingest continues into the ring).
    pub paused: bool,
    /// Tail newest (true) vs. inspect a fixed position (false).
    pub follow: bool,
    /// Stable identity of the selected record; survives ring eviction.
    pub selected_global: u64,
    /// Selected item index within the focused record.
    pub selected_item: usize,
    pub focus: Focus,
    pub detail: DetailView,
    pub detail_tab: DetailTab,
    pub layout: LayoutMode,
    pub blocks: VecDeque<Arc<BlockEntry>>,
    /// Full ring of records; `visible` is the filtered projection shown.
    pub records: VecDeque<RecordHandle>,
    /// Filtered, displayed subset of `records` (all records when no filter).
    pub visible: Vec<RecordHandle>,
    pub filter: Filter,
    /// `refilter` must run before the next draw (filter or records changed).
    pub refilter_needed: bool,
    /// Active text prompt, if any.
    pub prompt: Option<Prompt>,
    /// The prompt's input changed and a debounced live re-apply is pending.
    pub prompt_dirty: bool,
    /// Completion candidates for the word at the prompt cursor (Tab cycles them).
    pub completion: Option<Completion>,
    /// Recently committed prompt expressions (oldest first), for history recall.
    pub filter_history: Vec<String>,
    /// The last committed search expression, for `n`/`N` repeat.
    pub last_search: Option<Filter>,
    /// A pending search step to run in the app loop (true = forward).
    pub pending_search: Option<bool>,
    /// A deferred save/export action to run on the next loop turn.
    pub pending_action: Option<PendingAction>,
    /// Active modal overlay, if any.
    pub overlay: Option<Overlay>,
    pub category_stats: BTreeMap<u8, CategoryStats>,
    pub errors: VecDeque<DecodeErrorRow>,
    pub max_records: usize,
    /// Optional cap on retained raw block bytes; eviction honors whichever of
    /// this and `max_records` binds first. `None` means no byte cap.
    pub max_bytes: Option<usize>,
    /// Running sum of `block.bytes.len()` for the blocks currently retained.
    pub retained_bytes: u64,
    /// Records dropped from the front of the ring (surfaced in the status bar).
    pub dropped: u64,
    /// Live byte/datagram counters (channel-fed sources).
    pub live_bytes: u64,
    pub live_datagrams: u64,
    /// Total capture size in bytes (file mode), for the load gauge.
    pub file_total: Option<u64>,
    /// pcap de-encapsulation tally, when the file source is a capture.
    pub pcap: Option<PcapLive>,
    /// Cumulative records ingested (monotonic; for the rate sparkline).
    pub total_ingested: u64,
    /// Records-per-second over recent seconds (newest at the back).
    pub rate_ring: VecDeque<u64>,
    /// Where records come from (affects status display).
    pub source: SourceKind,
    /// True while a file reader is still streaming (cleared at EOF).
    pub loading: bool,
    /// Set when the user requests quit.
    pub should_quit: bool,
    /// Transient status message for the message line.
    pub message: Option<String>,
    /// Last-drawn pane rectangles, recorded each frame for mouse hit-testing.
    pub records_area: Cell<Rect>,
    pub detail_area: Cell<Rect>,
    /// First visible record index in the records viewport (for click→row).
    pub records_offset: Cell<usize>,
    /// Semantic pane geometry and per-line→item map, for click→item.
    pub semantic_area: Cell<Rect>,
    pub semantic_scroll: Cell<usize>,
    /// Absolute first visible line once the user has scrolled the pane, taking
    /// over from the auto-scroll that keeps the inspected item's header visible.
    /// A repetitive item can render taller than the pane, so its body is only
    /// reachable this way.
    pub semantic_scroll_override: usize,
    /// The selection `semantic_scroll_override` was taken against, or `None`
    /// while the user has not scrolled. Any change to the record or item means
    /// the pane now shows different content, so the override is dropped rather
    /// than carried into it — checked where the override is read, so no
    /// navigation path has to remember to clear it.
    pub semantic_scroll_anchor: Option<(u64, usize)>,
    /// Rendered line count of the semantic pane, recorded each frame so scroll
    /// input can be clamped without re-rendering.
    pub semantic_total_lines: Cell<usize>,
    /// For each rendered semantic line, the item index it belongs to (if any).
    ///
    /// Indexed by absolute line, so a click maps through
    /// [`AppState::semantic_scroll`] rather than through the offset.
    pub semantic_line_items: RefCell<Vec<Option<usize>>>,
    /// Hex pane geometry and the block offset of its first byte, for click→item.
    pub hex_area: Cell<Rect>,
    pub hex_start: Cell<usize>,
}

impl AppState {
    /// Whether the Semantic pane was drawn last frame. Every draw path that does
    /// not render it zeroes its rectangle, so an empty rect means the pane is
    /// not on screen and input must not be routed to it — the Hex-only view and
    /// the Errors/Stats tabs still navigate items.
    pub fn semantic_pane_visible(&self) -> bool {
        let area = self.semantic_area.get();
        area.width > 0 && area.height > 0
    }

    /// The user's own scroll position for the semantic pane, or `None` once the
    /// selection has moved on from what it was taken against — in which case the
    /// auto-scroll is back in charge.
    pub fn semantic_user_scroll(&self) -> Option<usize> {
        (self.semantic_scroll_anchor == Some((self.selected_global, self.selected_item)))
            .then_some(self.semantic_scroll_override)
    }

    pub fn new(source_label: String, max_records: usize, max_bytes: Option<usize>) -> Self {
        Self {
            source_label,
            paused: false,
            follow: true,
            selected_global: 0,
            selected_item: 0,
            focus: Focus::Records,
            detail: DetailView::Split,
            detail_tab: DetailTab::Inspect,
            layout: LayoutMode::Stacked,
            blocks: VecDeque::new(),
            records: VecDeque::new(),
            visible: Vec::new(),
            filter: Filter::default(),
            refilter_needed: true,
            prompt: None,
            prompt_dirty: false,
            completion: None,
            filter_history: Vec::new(),
            last_search: None,
            pending_search: None,
            pending_action: None,
            overlay: None,
            category_stats: BTreeMap::new(),
            errors: VecDeque::new(),
            max_records: max_records.max(1),
            max_bytes,
            retained_bytes: 0,
            dropped: 0,
            live_bytes: 0,
            live_datagrams: 0,
            file_total: None,
            pcap: None,
            total_ingested: 0,
            rate_ring: VecDeque::new(),
            source: SourceKind::File,
            loading: false,
            should_quit: false,
            message: None,
            records_area: Cell::new(Rect::default()),
            detail_area: Cell::new(Rect::default()),
            records_offset: Cell::new(0),
            semantic_area: Cell::new(Rect::default()),
            semantic_scroll: Cell::new(0),
            semantic_scroll_override: 0,
            semantic_scroll_anchor: None,
            semantic_total_lines: Cell::new(0),
            semantic_line_items: RefCell::new(Vec::new()),
            hex_area: Cell::new(Rect::default()),
            hex_start: Cell::new(0),
        }
    }

    /// Appends one decoded block and its records, evicting the oldest records
    /// (and unreferenced blocks) to honor `max_records` and `max_bytes`.
    pub fn push_block(&mut self, block: Arc<BlockEntry>) {
        // A content-free block (e.g. a bare 3-byte header) carries no records to
        // display. Drop it here: no record handle would ever reference it, so it
        // could never be released from the front of the ring and would pile up
        // in `blocks`/`retained_bytes` unbounded, silently eating the byte cap.
        if block.records.is_empty() {
            return;
        }
        let stats = self
            .category_stats
            .entry(block.category)
            .or_insert_with(|| CategoryStats {
                binding: Some(block.binding),
                records: 0,
                errors: 0,
            });
        // Upgrade the binding if the entry was first created by an error row.
        stats.binding = Some(block.binding);
        stats.records += block.records.len() as u64;
        self.total_ingested += block.records.len() as u64;

        for record_idx in 0..block.records.len() {
            let global_idx = self.records.back().map_or(0, |h| h.global_idx + 1);
            self.records.push_back(RecordHandle {
                global_idx,
                block: Arc::clone(&block),
                record_idx,
            });
        }
        self.retained_bytes += block.bytes.len() as u64;
        self.blocks.push_back(block);
        self.evict();
        self.refilter_needed = true;

        // When paused, ingest still fills the ring but the display (selection,
        // follow) stays frozen until resumed.
        if self.follow
            && !self.paused
            && let Some(last) = self.records.back()
        {
            self.selected_global = last.global_idx;
        }
    }

    /// Parses `text` and makes it the active filter, scheduling a refilter.
    /// Returns a parse error without changing the filter on failure.
    pub fn set_filter_text(&mut self, text: &str) -> Result<(), String> {
        let filter = Filter::parse(text)?;
        self.filter = filter;
        self.refilter_needed = true;
        Ok(())
    }

    /// Computes the completion candidates for the word at the prompt cursor.
    /// `None` when there's no prompt, the cursor isn't at the end, or nothing
    /// matches. The returned `Completion` is not yet cycling.
    pub fn recompute_completion(&self, engine: Option<&SemanticEngine>) -> Option<Completion> {
        let prompt = self.prompt.as_ref()?;
        if prompt.kind == PromptKind::Goto {
            return None; // goto takes a number, not an identifier
        }
        let word = trailing_word(&prompt.input, prompt.cursor)?;
        let lower = word.to_lowercase();

        let mut matches: Vec<String> = self
            .completion_candidates(engine)
            .into_iter()
            .filter(|c| {
                let cl = c.to_lowercase();
                cl.starts_with(&lower) && cl != lower
            })
            .collect();
        matches.sort();
        matches.dedup();
        if matches.is_empty() {
            return None;
        }
        Some(Completion {
            start: prompt.cursor - word.chars().count(),
            matches,
            cycle_idx: None,
        })
    }

    /// All completion candidates: filter keywords/selectors plus item tokens for
    /// the categories seen and field names of the selected record.
    fn completion_candidates(&self, engine: Option<&SemanticEngine>) -> Vec<String> {
        let mut out: Vec<String> = [
            "and", "or", "not", "cat", "frn", "sac", "sic", "tod", "hex", "text",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();

        if let Some(engine) = engine {
            // Item tokens (I010, I040, …) for every decoded category.
            for stats in self.category_stats.values() {
                if let Some(binding) = stats.binding
                    && let Some(res) = engine.resources(binding)
                {
                    out.extend(res.tokens.values().cloned());
                }
            }
            // Field names and ITEM.FIELD forms from a sample record. Source it
            // from the unfiltered ring (not `visible`) so candidates don't
            // vanish while an in-progress filter narrows the view to nothing.
            let sample = self
                .records
                .iter()
                .find(|h| h.global_idx == self.selected_global)
                .or_else(|| self.records.back());
            if let Some(handle) = sample
                && let Some(record) = semantic::record_for(engine, &handle.block, handle.record_idx)
            {
                for (item, fields) in &record.items {
                    for field in fields {
                        out.push(field.field.clone());
                        out.push(format!("{item}.{}", field.field));
                    }
                }
            }
        }

        out.sort();
        out.dedup();
        out
    }

    /// Jumps the selection to the record with the given global index, if it is
    /// in the visible set. Returns whether the jump landed.
    pub fn goto_global(&mut self, global_idx: u64) -> bool {
        if self.visible.iter().any(|h| h.global_idx == global_idx) {
            self.selected_global = global_idx;
            self.follow = false;
            true
        } else {
            false
        }
    }

    /// Moves the selection to the next/previous visible record matching
    /// `last_search`, wrapping around. Returns whether a match was found.
    pub fn run_search(&mut self, engine: Option<&SemanticEngine>, forward: bool) -> bool {
        let Some(filter) = self.last_search.clone() else {
            return false;
        };
        let n = self.visible.len();
        if n == 0 {
            return false;
        }
        let start = self.selected_row().unwrap_or(0);
        // Scan the other n-1 rows in order, wrapping.
        for step in 1..=n {
            let idx = if forward {
                (start + step) % n
            } else {
                (start + n - step) % n
            };
            let handle = &self.visible[idx];
            let ctx = RecordCtx { handle, engine };
            if filter.matches(&ctx) {
                self.selected_global = handle.global_idx;
                self.follow = false;
                return true;
            }
        }
        false
    }

    /// Records a successfully applied filter in history (de-duping repeats).
    pub fn remember_filter(&mut self, text: &str) {
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        if self.filter_history.last().map(String::as_str) != Some(text) {
            self.filter_history.push(text.to_string());
            // Drop the oldest entries past the cap (only on commit, so no prompt
            // is browsing history at this point — indices can't desync).
            if self.filter_history.len() > FILTER_HISTORY_CAP {
                let overflow = self.filter_history.len() - FILTER_HISTORY_CAP;
                self.filter_history.drain(..overflow);
            }
        }
    }

    /// Replaces the prompt input with the previous history entry.
    pub fn history_prev(&mut self) {
        let len = self.filter_history.len();
        if len == 0 {
            return;
        }
        if let Some(prompt) = self.prompt.as_mut() {
            // Goto takes a number, not a filter expression: don't recall history.
            if prompt.kind == PromptKind::Goto {
                return;
            }
            let idx = match prompt.history_idx {
                None => {
                    prompt.draft = prompt.input.clone();
                    len - 1
                }
                Some(i) => i.saturating_sub(1),
            };
            prompt.history_idx = Some(idx);
            prompt.set_input(self.filter_history[idx].clone());
        }
    }

    /// Replaces the prompt input with the next history entry (or the draft).
    pub fn history_next(&mut self) {
        if let Some(prompt) = self.prompt.as_mut()
            && prompt.kind != PromptKind::Goto
            && let Some(i) = prompt.history_idx
        {
            if i + 1 < self.filter_history.len() {
                prompt.history_idx = Some(i + 1);
                prompt.set_input(self.filter_history[i + 1].clone());
            } else {
                prompt.history_idx = None;
                let draft = prompt.draft.clone();
                prompt.set_input(draft);
            }
        }
    }

    /// Recomputes `visible` by applying the current filter to `records`.
    ///
    /// Each record is evaluated through a [`RecordCtx`] that exposes cheap
    /// structural data eagerly and the semantic decode lazily, so a decode only
    /// happens when a semantic predicate is actually reached. Selection is
    /// clamped to a still-visible row.
    pub fn refilter(&mut self, engine: Option<&SemanticEngine>) {
        self.refilter_needed = false;

        if self.filter.is_empty() {
            self.visible = self.records.iter().cloned().collect();
        } else {
            let mut visible = Vec::new();
            for handle in &self.records {
                let ctx = RecordCtx { handle, engine };
                if self.filter.matches(&ctx) {
                    visible.push(handle.clone());
                }
            }
            self.visible = visible;
        }

        self.clamp_selection();
    }

    /// Keeps the selection on a visible row after the visible set changes.
    fn clamp_selection(&mut self) {
        if self.visible.is_empty() {
            return;
        }
        if self.follow {
            self.selected_global = self.visible.last().unwrap().global_idx;
        } else if !self
            .visible
            .iter()
            .any(|h| h.global_idx == self.selected_global)
        {
            self.selected_global = self.visible.first().unwrap().global_idx;
        }
    }

    /// Records a decode error for a block.
    pub fn push_error(&mut self, row: DecodeErrorRow) {
        // Create the entry if needed so a category seen only via errors (e.g. an
        // unsupported CAT) still appears in the Stats tab with its error count.
        self.category_stats
            .entry(row.category)
            .or_insert_with(|| CategoryStats {
                binding: None,
                records: 0,
                errors: 0,
            })
            .errors += 1;
        self.errors.push_back(row);
        while self.errors.len() > 1000 {
            self.errors.pop_front();
        }
    }

    /// Trims the ring to honor both caps, evicting oldest records until the
    /// record count is within `max_records` and the retained bytes are within
    /// `max_bytes` (whichever binds). Always keeps at least one record so the
    /// inspector has something to show, even if a single block exceeds the byte
    /// cap. Byte accounting is per-block, so the count only drops once the
    /// oldest block becomes fully unreferenced and is released.
    fn evict(&mut self) {
        while self.records.len() > 1
            && (self.records.len() > self.max_records || self.over_byte_budget())
        {
            self.records.pop_front();
            self.dropped += 1;
            // Releasing after each pop keeps `retained_bytes` current so the
            // byte-budget check on the next iteration sees freed blocks.
            self.release_unreferenced_blocks();
        }
    }

    /// Whether retained raw bytes exceed the optional byte cap.
    fn over_byte_budget(&self) -> bool {
        self.max_bytes
            .is_some_and(|max| self.retained_bytes > max as u64)
    }

    /// Releases blocks at the front no longer referenced by any record handle,
    /// decrementing the retained-byte counter as each is dropped.
    fn release_unreferenced_blocks(&mut self) {
        let oldest_block = self.records.front().map(|h| h.block.global_block_idx);
        while let Some(front) = self.blocks.front() {
            match oldest_block {
                Some(oldest) if front.global_block_idx >= oldest => break,
                None => break,
                _ => {
                    if let Some(dropped) = self.blocks.pop_front() {
                        self.retained_bytes -= dropped.bytes.len() as u64;
                    }
                }
            }
        }
    }

    /// The currently selected record handle, resolved from `selected_global`
    /// within the visible set.
    pub fn selected_handle(&self) -> Option<&RecordHandle> {
        self.visible
            .iter()
            .find(|h| h.global_idx == self.selected_global)
            .or_else(|| self.visible.last())
    }

    /// Position of the selection within the visible set.
    pub fn selected_row(&self) -> Option<usize> {
        let target = self.selected_handle()?.global_idx;
        self.visible.iter().position(|h| h.global_idx == target)
    }

    /// Number of visible (filtered) records.
    pub fn visible_count(&self) -> usize {
        self.visible.len()
    }

    /// Total number of records held (before filtering).
    pub fn total_records(&self) -> usize {
        self.records.len()
    }
}

/// The identifier word ending at `cursor` (a char index), or `None` if the
/// cursor isn't at the end of `input` or there's no word there. Identifier
/// chars are alphanumerics, `_`, and `.` (so `I040.RH` is one word).
fn trailing_word(input: &str, cursor: usize) -> Option<String> {
    let chars: Vec<char> = input.chars().collect();
    if cursor != chars.len() {
        return None; // only suggest at the end of the line
    }
    let is_ident = |c: &char| c.is_alphanumeric() || *c == '_' || *c == '.';
    let start = chars
        .iter()
        .rposition(|c| !is_ident(c))
        .map_or(0, |i| i + 1);
    let word: String = chars[start..].iter().collect();
    (!word.is_empty()).then_some(word)
}

/// Per-record filter evaluation context. Cheap accessors read `RecordMeta`;
/// semantic ones (`render_text`, `field`) lazily force the block's cached
/// semantic decode.
struct RecordCtx<'a> {
    handle: &'a RecordHandle,
    engine: Option<&'a SemanticEngine>,
}

/// Whether any value of `name` in `record` satisfies `test`, optionally scoped
/// to one item.
///
/// Both the item token and the field name match case-insensitively, because they
/// come from the user's filter text verbatim while the record is keyed by the
/// uppercase token — `i390.wtc=76` has to find what `I390.WTC=76` finds. Every
/// element of a repetitive item is a candidate, so a predicate matches on any of
/// them rather than on element 0 alone.
fn record_any_field(
    record: &rusterix::meta::SemanticRecord,
    item: Option<&str>,
    name: &str,
    test: &mut dyn FnMut(&FieldValue) -> bool,
) -> bool {
    let mut any_match = |fields: &[rusterix::meta::SemanticField]| {
        fields
            .iter()
            .any(|f| f.field.eq_ignore_ascii_case(name) && test(&f.value))
    };
    match item {
        Some(item) => record
            .items
            .iter()
            .filter(|(key, _)| key.eq_ignore_ascii_case(item))
            .any(|(_, fields)| any_match(fields)),
        None => record.items.values().any(|f| any_match(f)),
    }
}

impl RecordCtx<'_> {
    fn record(&self) -> Option<&rusterix::meta::SemanticRecord> {
        self.engine
            .and_then(|e| semantic::record_for(e, &self.handle.block, self.handle.record_idx))
    }
}

impl FilterCtx for RecordCtx<'_> {
    fn category(&self) -> u8 {
        self.handle.block.category
    }

    fn has_frn(&self, frn: u16) -> bool {
        self.handle.meta().items.iter().any(|i| i.frn == frn)
    }

    fn sac(&self) -> Option<f64> {
        self.handle.meta().summary.sac.map(f64::from)
    }

    fn sic(&self) -> Option<f64> {
        self.handle.meta().summary.sic.map(f64::from)
    }

    fn tod(&self) -> Option<f64> {
        self.handle.meta().summary.time_of_day
    }

    fn hex(&self) -> String {
        // Hex of the record's byte span (no separators), for `hex=` substring.
        let meta = self.handle.meta();
        let start = meta.items.iter().map(|i| i.off as usize).min().unwrap_or(0);
        let end = meta
            .items
            .iter()
            .map(|i| i.off as usize + i.len as usize)
            .max()
            .unwrap_or(start);
        let bytes = &self.handle.block.bytes[start..end];
        let mut s = String::with_capacity(bytes.len() * 2);
        for b in bytes {
            use std::fmt::Write as _;
            let _ = write!(s, "{b:02x}");
        }
        s
    }

    fn render_text(&self) -> Option<String> {
        self.record()
            .map(|r| semantic::record_text(r).to_lowercase())
    }

    fn any_field(
        &self,
        item: Option<&str>,
        name: &str,
        test: &mut dyn FnMut(&FieldValue) -> bool,
    ) -> bool {
        let Some(record) = self.record() else {
            return false;
        };
        record_any_field(record, item, name, test)
    }

    fn has_item(&self, name: &str) -> bool {
        self.record()
            .is_some_and(|r| r.items.keys().any(|k| k.eq_ignore_ascii_case(name)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a block of `record_count` records over `byte_len` raw bytes.
    fn block(global_block_idx: u64, record_count: usize, byte_len: usize) -> Arc<BlockEntry> {
        Arc::new(BlockEntry {
            global_block_idx,
            bytes: Arc::from(vec![0u8; byte_len]),
            category: 48,
            binding: Binding::cat(48, 1, 32),
            records: (0..record_count)
                .map(|_| RecordMeta {
                    items: Vec::new(),
                    summary: SummaryFields::default(),
                })
                .collect(),
            semantic: OnceLock::new(),
        })
    }

    #[test]
    fn push_error_creates_category_entry_for_unsupported_cat() {
        // A stream of only unsupported categories should still show a Stats-tab
        // entry with its error count (binding unknown until a block decodes).
        let mut state = AppState::new("test".to_string(), 100, None);
        state.push_error(DecodeErrorRow {
            global_block_idx: 0,
            category: 200,
            message: "no codec for category".to_string(),
        });
        let stats = state
            .category_stats
            .get(&200)
            .expect("entry created on error");
        assert_eq!(stats.errors, 1);
        assert!(stats.binding.is_none());
    }

    #[test]
    fn evicts_by_record_count_when_no_byte_cap() {
        let mut state = AppState::new("t".to_string(), 2, None);
        for i in 0..5 {
            state.push_block(block(i, 1, 10));
        }
        assert_eq!(state.records.len(), 2);
        assert_eq!(state.dropped, 3);
        // Only the blocks still referenced by the ring are retained.
        assert_eq!(state.blocks.len(), 2);
        assert_eq!(state.retained_bytes, 20);
    }

    #[test]
    fn evicts_by_byte_cap_before_record_cap() {
        // Record cap is generous (100); the 25-byte budget binds first. Each
        // block is one record over 10 bytes, so at most 2 fit (20 <= 25 < 30).
        let mut state = AppState::new("t".to_string(), 100, Some(25));
        for i in 0..5 {
            state.push_block(block(i, 1, 10));
        }
        assert_eq!(state.records.len(), 2);
        assert_eq!(state.retained_bytes, 20);
        assert!(!state.over_byte_budget());
    }

    #[test]
    fn byte_eviction_drops_whole_blocks_not_partial_records() {
        // Two records share each 10-byte block; the byte counter only drops when
        // a block becomes fully unreferenced, so the ring trims in block units.
        let mut state = AppState::new("t".to_string(), 100, Some(25));
        for i in 0..4 {
            state.push_block(block(i, 2, 10));
        }
        // 8 records across 4 blocks = 40 bytes; trimmed to <=25 means 2 blocks
        // (20 bytes, 4 records).
        assert_eq!(state.blocks.len(), 2);
        assert_eq!(state.records.len(), 4);
        assert_eq!(state.retained_bytes, 20);
    }

    #[test]
    fn skips_content_free_blocks() {
        // A zero-record block (a bare header) must not enter the ring or the
        // byte budget: it would never be referenced by a record handle, never
        // be released, and would leak into `blocks`/`retained_bytes`.
        let mut state = AppState::new("t".to_string(), 100, Some(1024));
        state.push_block(block(0, 0, 3));
        assert_eq!(state.records.len(), 0);
        assert_eq!(state.blocks.len(), 0);
        assert_eq!(state.retained_bytes, 0);

        // Interleaved with real blocks, only the real one is retained/counted.
        state.push_block(block(1, 1, 10));
        state.push_block(block(2, 0, 3));
        assert_eq!(state.records.len(), 1);
        assert_eq!(state.blocks.len(), 1);
        assert_eq!(state.retained_bytes, 10);
    }

    #[test]
    fn keeps_at_least_one_record_when_block_exceeds_cap() {
        // A single block larger than the whole budget must not be evicted to
        // nothing — the inspector always shows the latest block.
        let mut state = AppState::new("t".to_string(), 100, Some(8));
        state.push_block(block(0, 1, 100));
        state.push_block(block(1, 1, 100));
        assert_eq!(state.records.len(), 1);
        assert_eq!(state.blocks.len(), 1);
        assert_eq!(state.retained_bytes, 100);
        // The retained record is the most recent one.
        assert_eq!(state.records.front().unwrap().block.global_block_idx, 1);
    }
}

#[cfg(test)]
mod filter_scope_tests {
    use super::*;
    use rusterix::meta::{SemanticField, SemanticRecord};
    use std::collections::BTreeMap;

    /// One compound item holding a plain field and three elements of a
    /// repetitive subitem.
    fn record() -> SemanticRecord {
        let mut items = BTreeMap::new();
        let mut fields = vec![SemanticField {
            field: "WTC".to_string(),
            value: FieldValue::Int(76),
            element: None,
        }];
        for (element, typ) in [(0u32, 3i64), (1, 5), (2, 1)] {
            fields.push(SemanticField {
                field: "TOD/TYP".to_string(),
                value: FieldValue::Int(typ),
                element: Some(element),
            });
        }
        items.insert("I390".to_string(), fields);
        SemanticRecord {
            record_idx: 0,
            items,
        }
    }

    fn matches(item: Option<&str>, name: &str, want: i64) -> bool {
        record_any_field(
            &record(),
            item,
            name,
            &mut |value| matches!(value, FieldValue::Int(found) if *found == want),
        )
    }

    /// The item token comes from the user's filter text, so its case cannot
    /// decide whether a scoped predicate matches anything at all.
    #[test]
    fn an_item_scope_matches_regardless_of_case() {
        for token in ["I390", "i390", "I390", "i390"] {
            assert!(matches(Some(token), "WTC", 76), "scoped by `{token}`");
        }
        assert!(!matches(Some("I391"), "WTC", 76), "a different item");
    }

    /// A scoped predicate still sees every element of a repetition inside that
    /// item, not just the first.
    #[test]
    fn an_item_scope_still_matches_on_any_element() {
        assert!(matches(Some("i390"), "tod/typ", 3), "first element");
        assert!(matches(Some("i390"), "tod/typ", 5), "middle element");
        assert!(matches(Some("i390"), "tod/typ", 1), "last element");
        assert!(!matches(Some("i390"), "tod/typ", 9), "no element");
        // Unscoped behaves the same.
        assert!(matches(None, "tod/typ", 5));
    }
}
