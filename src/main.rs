#![forbid(unsafe_code)]
//! sigmaos-craft-vector — SigmaOS Craft vector graphics launcher.
//!
//! Detects the best available backing application for the component
//! and launches it, or reports status. Candidates (first available
//! wins): inkscape pencil2d librecad

use clap::{Parser, Subcommand};
use std::env;
use std::path::PathBuf;
use std::process::{exit, Command};

const CANDIDATES: &[&str] = &["inkscape", "pencil2d", "librecad"];

#[derive(Parser)]
#[command(
    name = "sigmaos-craft-vector",
    about = "Craft vector graphics for SigmaOS"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List candidate applications and which are installed
    List,
    /// Launch the first available application (or a named one)
    Launch { app: Option<String> },
    /// Show detection status
    Status,
}

fn which(prog: &str) -> Option<PathBuf> {
    for dir in env::split_paths(&env::var_os("PATH")?) {
        let cand = dir.join(prog);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn pick(requested: Option<&str>) -> Option<PathBuf> {
    if let Some(name) = requested {
        return which(name);
    }
    CANDIDATES.iter().find_map(|c| which(c))
}

fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List => {
            for c in CANDIDATES {
                match which(c) {
                    Some(p) => println!("  = {c} ({})", p.display()),
                    None => println!("  - {c}"),
                }
            }
        }
        Commands::Status => match pick(None) {
            Some(p) => println!("sigmaos-craft-vector: ready — using {}", p.display()),
            None => {
                eprintln!(
                    "sigmaos-craft-vector: no backing application found; install one of: {}",
                    CANDIDATES.join(", ")
                );
                exit(1);
            }
        },
        Commands::Launch { app } => {
            let args: Vec<String> = env::args().skip_while(|a| a != "--").skip(1).collect();
            match pick(app.as_deref()) {
                Some(p) => match Command::new(&p).args(&args).status() {
                    Ok(s) => exit(s.code().unwrap_or(1)),
                    Err(e) => {
                        eprintln!(
                            "sigmaos-craft-vector: failed to launch {}: {e}",
                            p.display()
                        );
                        exit(1);
                    }
                },
                None => {
                    eprintln!("sigmaos-craft-vector: application not found");
                    exit(1);
                }
            }
        }
    }
}
