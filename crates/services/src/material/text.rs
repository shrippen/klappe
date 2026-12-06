//! The words for roles, tasks, reasons and the hint for a missing program.

use klappe_material::{Part, Reason, Role, Task};
use klappe_store::Tool;

use crate::catalog::Language;

/// What `sudo pacman -S`, `apt install` and `brew install` take for each program.
struct Packages {
    arch: &'static str,
    debian: &'static str,
    brew: &'static str,
}

const EXIFTOOL_PACKAGES: Packages = Packages {
    arch: "perl-image-exiftool",
    debian: "libimage-exiftool-perl",
    brew: "exiftool",
};
const FFPROBE_PACKAGES: Packages = Packages {
    arch: "ffmpeg",
    debian: "ffmpeg",
    brew: "ffmpeg",
};

/// A role's name: its own when the project gave it one, else the catalogue's.
pub fn role_name(language: Language, role: &Role) -> String {
    match &role.name {
        Some(name) => name.clone(),
        None => language.text(&format!("material.role.{}", role.id)),
    }
}

pub fn task_name(language: Language, task: &Task) -> String {
    match &task.name {
        Some(name) => name.clone(),
        None => language.text(&format!("material.task.{}", task.id)),
    }
}

/// Why Klappe suggests something.
pub fn reason_text(language: Language, reason: &Reason) -> String {
    match reason {
        Reason::FolderName(name) => language
            .text("material.reason.folderName")
            .replace("{name}", name),
        Reason::SoundFileName => language.text("material.reason.soundFileName"),
        Reason::SameKind => language.text("material.reason.sameKind"),
        Reason::TimeOverlap => language.text("material.reason.timeOverlap"),
    }
}

/// The hint for a program that is not installed: what gets thinner and how to install it.
pub fn missing_tool_text(language: Language, tool: Tool) -> String {
    let (key, packages) = match tool {
        Tool::Exiftool => ("material.missing.exiftool", EXIFTOOL_PACKAGES),
        Tool::Ffprobe => ("material.missing.ffprobe", FFPROBE_PACKAGES),
    };

    language
        .text("material.missingTool")
        .replace("{program}", tool.program())
        .replace("{what}", &language.text(key))
        .replace("{arch}", packages.arch)
        .replace("{debian}", packages.debian)
        .replace("{brew}", packages.brew)
}

/// What a file is within its recording: `Original`, `Chapter 2`.
pub fn part_text(language: Language, part: Part) -> String {
    let key = match part {
        Part::Original => "material.part.original",
        Part::Proxy => "material.part.proxy",
        Part::Sidecar => "material.part.sidecar",
        Part::Frame => "material.part.frame",
        Part::Piece(n) => {
            return language
                .text("material.part.piece")
                .replace("{n}", &n.to_string())
        }
    };

    language.text(key)
}
