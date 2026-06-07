//! `rusterix` command-line entry point.

mod asterix;
mod cli;
mod decode;
mod error;
mod extract;
mod meta_cmd;
mod pcap;
mod rewrite;
mod source;
mod stats;
mod tui;
mod validate;

use clap::Parser;

use crate::cli::{Cli, Command};
use crate::error::{CliResult, EXIT_ERROR, EXIT_OK};

fn main() {
    let cli = Cli::parse();
    let code = match run(cli) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {err}");
            EXIT_ERROR
        }
    };
    std::process::exit(code);
}

/// Dispatches to the chosen command, returning its process exit code. Commands
/// that can report "bad input" (`decode`, `validate`) return the code directly;
/// the rest map success to [`EXIT_OK`] and surface failures as a [`CliError`].
fn run(cli: Cli) -> CliResult<i32> {
    match cli.command {
        Command::File(cmd) => tui::run_file(cmd).map(|()| EXIT_OK),
        Command::Udp(cmd) => tui::run_udp(cmd).map(|()| EXIT_OK),
        Command::Decode(cmd) => decode::run(cmd),
        Command::Meta(cmd) => meta_cmd::run(cmd).map(|()| EXIT_OK),
        Command::Rewrite(cmd) => rewrite::run(cmd),
        Command::Validate(cmd) => validate::run(cmd),
        Command::Extract(cmd) => extract::run(cmd),
    }
}
