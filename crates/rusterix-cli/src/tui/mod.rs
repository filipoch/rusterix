//! Terminal UI for the file and live modes.

mod app;
mod decode;
mod event;
mod export;
mod filter;
mod hex;
mod live;
mod semantic;
mod state;
mod theme;
mod ui;

use crate::asterix::{self, CodecCache};
use crate::cli::{FileCommand, UdpCommand};
use crate::error::{CliError, CliResult};
use crate::pcap;
use crate::source;
use crate::tui::decode::CategoryResolver;
use crate::tui::live::LiveSource;
use crate::tui::state::{AppState, PcapLive, SourceKind};

/// Streams a capture file into the TUI via a background reader thread, so large
/// files open instantly and stream in.
///
/// A pcap/pcapng capture (auto-detected by magic number) is de-encapsulated into
/// per-packet ASTERIX datagrams; a raw ASTERIX file is framed directly.
pub fn run_file(cmd: FileCommand) -> CliResult<()> {
    let resolver = resolver_for(&cmd.decode)?;
    let mut file = std::fs::File::open(&cmd.path).map_err(|source| CliError::Io {
        path: cmd.path.clone(),
        source,
    })?;

    let pcap_kind = detect_pcap(&mut file, &cmd.path)?;

    let (live, label, file_total, pcap) = match pcap_kind {
        Some(_) => {
            // The capture is de-encapsulated and replayed datagram-by-datagram on
            // the reader thread, which counts raw file bytes for the load gauge.
            let total = std::fs::metadata(&cmd.path).ok().map(|m| m.len());
            let live = LiveSource::spawn_pcap(file, cmd.pcap.udp_port, resolver);
            (
                live,
                format!("{} (pcap)", cmd.path.display()),
                total,
                Some(PcapLive::default()),
            )
        }
        None => {
            let live = LiveSource::spawn_file(file, resolver);
            let total = std::fs::metadata(&cmd.path).ok().map(|m| m.len());
            (live, cmd.path.display().to_string(), total, None)
        }
    };

    let mut state = AppState::new(label, cmd.max_records, cmd.max_buffer_size.map(|b| b.0));
    state.source = SourceKind::File;
    state.file_total = file_total;
    state.pcap = pcap;
    let engine = build_engine(&mut state);

    app::run(state, engine, Some(live)).map_err(CliError::Terminal)
}

/// Peeks a file's first bytes to classify it as a capture, then rewinds so the
/// reader sees the whole stream from the start.
fn detect_pcap(
    file: &mut std::fs::File,
    path: &std::path::Path,
) -> CliResult<Option<pcap::PcapKind>> {
    use std::io::{Read, Seek, SeekFrom};
    let mut magic = [0u8; 4];
    let n = file.read(&mut magic).map_err(|source| CliError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    file.seek(SeekFrom::Start(0))
        .map_err(|e| CliError::Other(format!("failed to rewind capture: {e}")))?;
    Ok(pcap::detect(&magic[..n]))
}

/// Binds a UDP source and launches the TUI with a background reader thread.
pub fn run_udp(cmd: UdpCommand) -> CliResult<()> {
    let resolver = resolver_for(&cmd.decode)?;
    let socket = source::bind_udp(&cmd.addr, &cmd.interface)?;
    let live = LiveSource::spawn_udp(socket, resolver);

    let multicast = source::is_multicast(&cmd.addr).unwrap_or(false);
    let label = if multicast {
        format!("udp {} (mcast via {})", cmd.addr, cmd.interface)
    } else {
        format!("udp {}", cmd.addr)
    };

    let mut state = AppState::new(label, cmd.max_records, cmd.max_buffer_size.map(|b| b.0));
    state.source = SourceKind::Udp;
    let engine = build_engine(&mut state);

    app::run(state, engine, Some(live)).map_err(CliError::Terminal)
}

/// Builds the per-block codec resolver from the decode options.
fn resolver_for(opts: &crate::cli::DecodeOpts) -> CliResult<CategoryResolver> {
    Ok(match asterix::resolve_fixed_codec(opts)? {
        Some(codec) => CategoryResolver::Fixed(codec),
        None => CategoryResolver::Auto(CodecCache::new()),
    })
}

/// Builds the semantic engine, recording a fallback message on failure.
fn build_engine(state: &mut AppState) -> Option<semantic::SemanticEngine> {
    match semantic::SemanticEngine::new() {
        Ok(engine) => Some(engine),
        Err(err) => {
            state.message = Some(format!("{err} (hex only)"));
            None
        }
    }
}
