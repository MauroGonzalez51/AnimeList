use std::path::{Path, PathBuf};

use anyhow::Context;

/// Expands a leading `~` and makes the path absolute against the current directory.
pub fn resolve(path: &Path) -> anyhow::Result<PathBuf> {
    let text = path.to_str().context("path is not valid UTF-8")?;
    std::path::absolute(shellexpand::tilde(text).as_ref())
        .with_context(|| format!("cannot resolve {}", path.display()))
}

#[cfg(test)]
mod tests {
    use directories::BaseDirs;

    use super::*;

    #[test]
    fn expands_tilde() {
        let home = BaseDirs::new().unwrap().home_dir().to_path_buf();
        assert_eq!(resolve(Path::new("~/x.desktop")).unwrap(), home.join("x.desktop"));
    }

    #[test]
    fn makes_relative_paths_absolute() {
        assert!(resolve(Path::new("x/y")).unwrap().is_absolute());
    }
}
