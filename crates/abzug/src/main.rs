//! `klappe-abzug`: copies a memory card to two or more folders with checksums.
//!
//! ```text
//! klappe-abzug --quelle <card folder> --ziel <folder> --ziel <folder> [--ziel …]
//!              [--vorlage "{datum}/{karte}/{pfad}"] [--karte <name>]
//!              [--proxys daneben|ordner]
//!              [--projekt <Klappe project folder>] [--nur-ein-ziel ja|nein]
//! ```

use clap::{Parser, ValueEnum};
use klappe_abzug::{run, Config, FileState, Progress, ProxyPlace, SingleTarget, Template};
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

const MIB: u64 = 1 << 20;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum OneTarget {
    Ja,
    Nein,
}

/// Where a camera's MP4 or MOV beside its raw clip lands.
#[derive(Debug, Clone, Copy, ValueEnum)]
enum Proxies {
    /// Beside the raw clip, as on the card.
    Daneben,
    /// In a folder `Proxy` beside the raw clip, where DaVinci Resolve looks for it.
    Ordner,
}

#[derive(Debug, Parser)]
#[command(
    name = "klappe-abzug",
    version,
    about = "Copy a memory card to several folders and verify the copies"
)]
struct Cli {
    /// The card (a folder); nothing on it is changed.
    #[arg(long)]
    quelle: PathBuf,
    /// A target folder; give at least two.
    #[arg(long)]
    ziel: Vec<PathBuf>,
    /// Folder template below a target: {datum} {karte} {pfad} {datei}.
    #[arg(long, default_value = klappe_abzug::DEFAULT_TEMPLATE)]
    vorlage: String,
    /// Where camera proxies land.
    #[arg(long, value_enum, default_value = "daneben")]
    proxys: Proxies,
    /// The card's label; the source folder's name by default.
    #[arg(long)]
    karte: Option<String>,
    /// A Klappe project folder: reports to unterwegs/abzug/<device>.yaml.
    #[arg(long)]
    projekt: Option<PathBuf>,
    /// Allow a single target (no second copy).
    #[arg(long, value_enum, default_value = "nein")]
    nur_ein_ziel: OneTarget,
}

fn show(progress: &Progress) {
    let line = match progress {
        Progress::Copy {
            file,
            files,
            name,
            bytes_done,
            bytes_total,
            bytes_per_s,
        } => format!(
            "copy {file}/{files} {name}  {} / {} MiB  {} MiB/s",
            bytes_done / MIB,
            bytes_total / MIB,
            bytes_per_s / MIB
        ),
        Progress::Verify { file, files, name } => format!("verify {file}/{files} {name}"),
    };
    // `\r` keeps the line in place; the escape clears what a longer line left behind.
    let _ = write!(std::io::stderr(), "\r\x1b[2K{line}");
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let template = match Template::parse(&cli.vorlage) {
        Ok(template) => template,
        Err(err) => {
            eprintln!("klappe-abzug: {err}");
            return ExitCode::FAILURE;
        }
    };
    let cfg = Config {
        source: cli.quelle,
        targets: cli.ziel,
        template,
        proxies: match cli.proxys {
            Proxies::Daneben => ProxyPlace::Beside,
            Proxies::Ordner => ProxyPlace::Subfolder,
        },
        card: cli.karte,
        project: cli.projekt,
        single_target: match cli.nur_ein_ziel {
            OneTarget::Ja => SingleTarget::Allow,
            OneTarget::Nein => SingleTarget::Refuse,
        },
    };
    let result = run(&cfg, &mut show);
    eprintln!();
    let sum = match result {
        Ok(sum) => sum,
        Err(err) => {
            eprintln!("klappe-abzug: {err}");
            return ExitCode::FAILURE;
        }
    };
    // Copies count per target: 2 files to 2 targets are 4 copies.
    println!(
        "{} files, {} bytes, {} targets: {} copies written, {} already there, {} conflicts, {} failed",
        sum.files,
        sum.bytes,
        cfg.targets.len(),
        sum.copied,
        sum.skipped,
        sum.conflicts,
        sum.failures
    );
    if let Some(kept) = &sum.replaced_device {
        eprintln!(
            "klappe-abzug: the device id was unusable; made a new one, the old file is kept as {}",
            kept.display()
        );
    }
    for problem in &sum.problems {
        println!("{problem}");
    }
    for manifest in &sum.manifests {
        println!("manifest: {}", manifest.display());
    }
    if let Some(report) = &sum.project_report {
        println!("project report: {}", report.display());
    }
    if sum.state == FileState::Ok {
        return ExitCode::SUCCESS;
    }
    ExitCode::FAILURE
}
