use std::fs;
use std::path::Path;

use anyhow::Context;
use directories::BaseDirs;

use crate::cli::deps::Deps;
use crate::cli::paths::resolve;
use crate::cli::parser::{SetupArgs, StudioCommands};

const ICON_NAME: &str = "animelist";
const DESKTOP_TEMPLATE: &str = include_str!("../../../assets/animelist.desktop.tmpl");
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
    let (icon_path, icon_ref) = match &args.icon {
        Some(custom) => {
            let path = resolve(custom)?;
            let reference = path.to_str().context("icon path is not valid UTF-8")?.to_owned();
            (path, reference)
        }
        None => (
            data_dir
                .join("icons/hicolor/512x512/apps")
                .join(format!("{ICON_NAME}.png")),
            ICON_NAME.to_owned(),
        ),
    };
    let desktop_path = match &args.desktop {
        Some(custom) => resolve(custom)?,
        None => data_dir
            .join("applications")
            .join(format!("{ICON_NAME}.desktop")),
    };

    let files = [
        (desktop_path, desktop_entry(exe, &icon_ref)?.into_bytes()),
        (icon_path, ICON_PNG.to_vec()),
    ];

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

fn desktop_entry(exe: &Path, icon: &str) -> anyhow::Result<String> {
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

    Ok(DESKTOP_TEMPLATE
        .replace("{{icon}}", icon)
        .replace("{{exec}}", &escaped))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn args(desktop: Option<PathBuf>, icon: Option<PathBuf>, force: bool, dry_run: bool) -> SetupArgs {
        SetupArgs { desktop, icon, force, dry_run }
    }

    fn tmp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("animelist-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn desktop_entry_uses_absolute_exec_and_icon() {
        let out = desktop_entry(Path::new("/home/u/.cargo/bin/animelist"), "animelist").unwrap();
        assert!(out.contains("Exec=\"/home/u/.cargo/bin/animelist\" studio\n"));
        assert!(out.contains("Icon=animelist\n"));
    }

    #[test]
    fn desktop_entry_escapes_quotes() {
        let out = desktop_entry(Path::new("/a\"b/animelist"), "animelist").unwrap();
        assert!(out.contains("Exec=\"/a\\\"b/animelist\" studio"));
    }

    #[test]
    fn setup_writes_both_at_default_paths() {
        let dir = tmp("both");
        setup(&args(None, None, false, false), &dir, Path::new("/bin/animelist")).unwrap();
        assert!(dir.join("applications/animelist.desktop").is_file());
        assert!(dir.join("icons/hicolor/512x512/apps/animelist.png").is_file());
    }

    #[test]
    fn setup_custom_desktop_path_still_writes_icon_default() {
        let dir = tmp("custom-desktop");
        let desktop = dir.join("out/my.desktop");
        setup(&args(Some(desktop.clone()), None, false, false), &dir, Path::new("/bin/a")).unwrap();
        assert!(desktop.is_file());
        assert!(!dir.join("applications/animelist.desktop").exists());
        assert!(dir.join("icons/hicolor/512x512/apps/animelist.png").is_file());
    }

    #[test]
    fn setup_custom_icon_path_is_referenced_in_desktop() {
        let dir = tmp("custom-icon");
        let icon = dir.join("out/i.png");
        setup(&args(None, Some(icon.clone()), false, false), &dir, Path::new("/bin/a")).unwrap();
        assert!(icon.is_file());
        let desktop = fs::read_to_string(dir.join("applications/animelist.desktop")).unwrap();
        assert!(desktop.contains(&format!("Icon={}\n", icon.display())));
    }

    #[test]
    fn setup_refuses_overwrite_without_force() {
        let dir = tmp("force");
        setup(&args(None, None, false, false), &dir, Path::new("/bin/a")).unwrap();
        assert!(setup(&args(None, None, false, false), &dir, Path::new("/bin/b")).is_err());
        setup(&args(None, None, true, false), &dir, Path::new("/bin/b")).unwrap();
    }

    #[test]
    fn setup_dry_run_writes_nothing() {
        let dir = tmp("dry");
        setup(&args(None, None, false, true), &dir, Path::new("/bin/a")).unwrap();
        assert!(!dir.exists());
    }
}
