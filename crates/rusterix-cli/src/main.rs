//! `rusterix` command-line entry point.

mod asterix;
mod cli;
mod decode;
mod error;
mod source;
mod tui;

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
        Command::Udp(cmd) => {
            println!(
                "udp: addr={} interface={} cat={:?} binding={:?} max_records={}",
                cmd.addr, cmd.interface, cmd.decode.cat, cmd.decode.binding, cmd.max_records,
            );
            Err(CliError::NotImplemented("udp TUI"))
        }
        Command::Decode(cmd) => decode::run(cmd),
        Command::Meta(_) => Err(CliError::NotImplemented("meta")),
        Command::Rewrite(_) => Err(CliError::NotImplemented("rewrite")),
        Command::Validate(_) => Err(CliError::NotImplemented("validate")),
    }
}
