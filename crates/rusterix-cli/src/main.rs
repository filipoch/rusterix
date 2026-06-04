//! `rusterix` command-line entry point.

mod asterix;
mod cli;
mod decode;
mod error;
mod meta_cmd;
mod source;
mod tui;
mod validate;

use clap::Parser;

use crate::cli::{Cli, Command};
use crate::error::{CliError, CliResult};

fn main() {
    let cli = Cli::parse();
    if let Err(err) = run(cli) {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> CliResult<()> {
    match cli.command {
        Command::File(cmd) => tui::run_file(cmd),
        Command::Udp(cmd) => tui::run_udp(cmd),
        Command::Decode(cmd) => decode::run(cmd),
        Command::Meta(cmd) => meta_cmd::run(cmd),
        Command::Rewrite(_) => Err(CliError::NotImplemented("rewrite")),
        Command::Validate(cmd) => validate::run(cmd),
    }
}
