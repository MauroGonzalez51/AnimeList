use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Context;
use directories::BaseDirs;

use crate::cli::deps::Deps;
use crate::cli::parser::{SetupArgs, StudioCommands};

const ICON_NAME: &str = "animelist";
const ICON_PNG: &[u8] = include_bytes!("../../../../studio/src-tauri/icons/icon.png");

pub fn handle(command: Option<StudioCommands>, deps: &Deps) -> anyhow::Result<()> {
    match command {
        None => deps.studio.launch(),
        Some(StudioCommands::Setup(args)) => {
            let data_dir = BaseDirs::new()
                .context("cannot resolve user data directory")?
                .data_dir()
                .to_path_buf();
            let exe = std::env::current_exe().context("cannot resolve current executable")?;
            setup(&args, &data_dir, &exe)
        }
    }
}

fn setup(args: &SetupArgs, data_dir: &Path, exe: &Path) -> anyhow::Result<()> {
    let both = !args.desktop && !args.icon;
    let mut files: Vec<(PathBuf, Vec<u8>)> = Vec::new();

    if both || args.desktop {
        files.push((
            data_dir
                .join("applications")
                .join(format!("{ICON_NAME}.desktop")),
            desktop_entry(exe)?.into_bytes(),
        ));
    }

    if both || args.icon {
        files.push((
            data_dir
                .join("icons/hicolor/512x512/apps")
                .join(format!("{ICON_NAME}.png")),
            ICON_PNG.to_vec(),
        ));
    }

    for (path, content) in &files {
        if !args.force && fs::read(path).is_ok_and(|existing| existing != *content) {
            anyhow::bail!(
                "{} exists with different content; use --force",
                path.display()
            );
        }
    }

    for (path, content) in &files {
        install(path, content, args.dry_run)?;
    }

    Ok(())
}

fn install(path: &Path, content: &[u8], dry_run: bool) -> anyhow::Result<()> {
    if fs::read(path).is_ok_and(|existing| existing == content) {
        println!("unchanged {}", path.display());
        return Ok(());
    }

    if dry_run {
        println!("would write {}", path.display());
        return Ok(());
    }

    let parent = path.parent().context("path has no parent")?;
    fs::create_dir_all(parent).with_context(|| format!("cannot create {}", parent.display()))?;
    fs::write(path, content).with_context(|| format!("cannot write {}", path.display()))?;
    println!("wrote {}", path.display());
    Ok(())
}

fn desktop_entry(exe: &Path) -> anyhow::Result<String> {
    let exe = exe.to_str().context("executable path is not valid UTF-8")?;

    anyhow::ensure!(
        !exe.contains(|c: char| c.is_control()),
        "executable path contains control characters"
    );

    let escaped = exe
        .replace('\\', "\\\\\\\\")
        .replace('"', "\\\"")
        .replace('$', "\\\\$")
        .replace('`', "\\\\`");

    Ok(format!(
        "[Desktop Entry]\nType=Application\nName=AnimeList Studio\nComment=Manage your anime list\nExec=\"{escaped}\" studio\nIcon={ICON_NAME}\nTerminal=false\nCategories=AudioVideo;Video;\n"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(desktop: bool, icon: bool, force: bool, dry_run: bool) -> SetupArgs {
        SetupArgs {
            desktop,
            icon,
            force,
            dry_run,
        }
    }

    fn tmp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("animelist-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn desktop_entry_uses_absolute_exec_and_icon_name() {
        let out = desktop_entry(Path::new("/home/u/.cargo/bin/animelist")).unwrap();
        assert!(out.contains("Exec=\"/home/u/.cargo/bin/animelist\" studio\n"));
        assert!(out.contains("Icon=animelist\n"));
    }

    #[test]
    fn desktop_entry_escapes_quotes() {
        let out = desktop_entry(Path::new("/a\"b/animelist")).unwrap();
        assert!(out.contains("Exec=\"/a\\\"b/animelist\" studio"));
    }

    #[test]
    fn setup_installs_both_by_default() {
        let dir = tmp("both");
        setup(
            &args(false, false, false, false),
            &dir,
            Path::new("/bin/animelist"),
        )
        .unwrap();
        assert!(dir.join("applications/animelist.desktop").is_file());
        assert!(
            dir.join("icons/hicolor/512x512/apps/animelist.png")
                .is_file()
        );
    }

    #[test]
    fn setup_flag_limits_to_one_file() {
        let dir = tmp("one");
        setup(
            &args(false, true, false, false),
            &dir,
            Path::new("/bin/animelist"),
        )
        .unwrap();
        assert!(!dir.join("applications/animelist.desktop").exists());
        assert!(
            dir.join("icons/hicolor/512x512/apps/animelist.png")
                .is_file()
        );
    }

    #[test]
    fn setup_refuses_overwrite_without_force() {
        let dir = tmp("force");
        setup(&args(true, false, false, false), &dir, Path::new("/bin/a")).unwrap();
        assert!(setup(&args(true, false, false, false), &dir, Path::new("/bin/b")).is_err());
        setup(&args(true, false, true, false), &dir, Path::new("/bin/b")).unwrap();
    }

    #[test]
    fn setup_dry_run_writes_nothing() {
        let dir = tmp("dry");
        setup(&args(false, false, false, true), &dir, Path::new("/bin/a")).unwrap();
        assert!(!dir.exists());
    }
}
