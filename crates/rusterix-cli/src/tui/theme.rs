//! Central palette and shared styles, so the look is consistent and tweakable
//! in one place.

use ratatui::style::{Color, Modifier, Style};

/// Primary accent (focused borders, item headers).
pub const ACCENT: Color = Color::Cyan;
/// Keys / FRNs / emphasis.
pub const KEY: Color = Color::Yellow;
/// De-emphasized text (field names, hints, byte lengths).
pub const DIM: Color = Color::DarkGray;
/// Errors and failure counts.
pub const ERROR: Color = Color::Red;
/// Success / affirmative status.
pub const OK: Color = Color::Green;

/// Border style for a pane, brighter when focused.
pub fn pane_border(focused: bool) -> Style {
    if focused {
        Style::default().fg(ACCENT)
    } else {
        Style::default().fg(DIM)
    }
}

/// Row/line highlight for the selected entry in a pane.
pub fn selected(focused: bool) -> Style {
    if focused {
        Style::default()
            .bg(ACCENT)
            .fg(Color::Black)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().add_modifier(Modifier::REVERSED)
    }
}

/// Style for the live/file/paused mode indicator in the status bar.
pub fn mode_style(paused: bool) -> Style {
    if paused {
        Style::default().fg(KEY).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(OK).add_modifier(Modifier::BOLD)
    }
}

/// A stable, readable color for an ASTERIX category, so rows/labels can be
/// color-coded by CAT in mixed feeds.
pub fn category_color(category: u8) -> Color {
    // Reds are intentionally excluded so category colors never read as errors.
    const PALETTE: [Color; 6] = [
        Color::Cyan,
        Color::Green,
        Color::Magenta,
        Color::Blue,
        Color::LightCyan,
        Color::LightYellow,
    ];
    PALETTE[(category as usize) % PALETTE.len()]
}
