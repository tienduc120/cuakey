//! `cargo xtask`: the repository's single command surface (AGENTS.md). The gates, the agent guard, and the generator
//! come from rust-base by version (ADR-0019).

mod compare_openkey;
mod msix;

use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "cargo xtask",
    about = "The repository's single command surface: gates, guard, and generator."
)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    #[command(flatten)]
    Gates(gates::Command),
    /// Pack the release build into the Microsoft Store package in target/msix; --register tries it on this PC instead.
    Msix {
        /// The executable to pack; the release build when left out.
        #[arg(long)]
        exe: Option<PathBuf>,
        /// Register the staged package with Windows (Developer Mode) instead of packing it.
        #[arg(long)]
        register: bool,
    },
    /// Compare typing with `OpenKey` as a black box; arguments after `--` go to the comparison tool.
    CompareOpenkey {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    // xtask lives one level below the repository root; this holds wherever the command is run from.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
    let mut out = io::stdout().lock();
    let result = match cli.command {
        Cmd::Gates(command) => return command.run(env!("CARGO_MANIFEST_DIR")),
        Cmd::Msix { exe, register } => msix::run(&root, exe.as_deref(), register, &mut out),
        Cmd::CompareOpenkey { args } => compare_openkey::run(&root, &args),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            // If stderr is gone there is no one left to tell; the exit code still says it failed.
            writeln!(io::stderr(), "xtask: {e:#}").unwrap_or_default();
            ExitCode::FAILURE
        }
    }
}
