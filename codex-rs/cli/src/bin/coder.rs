use anyhow::Context;
use std::path::PathBuf;
use std::process::Command;

fn codex_sibling_path() -> anyhow::Result<PathBuf> {
    let exe = std::env::current_exe().context("failed to read current executable path")?;
    let ext = exe
        .extension()
        .map(|ext| format!(".{}", ext.to_string_lossy()));
    let filename = match ext {
        Some(ext) => format!("codex{ext}"),
        None => "codex".to_string(),
    };
    Ok(exe.with_file_name(filename))
}

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args_os();
    let _ = args.next();

    let codex_candidate = codex_sibling_path()?;
    let mut cmd = if codex_candidate.is_file() {
        Command::new(codex_candidate)
    } else {
        Command::new("codex")
    };
    cmd.args(args);

    let status = cmd.status().context("failed to execute codex binary")?;
    std::process::exit(status.code().unwrap_or(1));
}
