//! Enforces the dependency rule: inner layers never import framework or I/O crates.

use std::{fs, path::Path};

const INNER_LAYERS: [&str; 3] = ["domain", "ports", "application"];
const FORBIDDEN: [&str; 5] = ["tauri", "directories", "toml::", "std::process", "std::fs"];

fn rust_files(directory: &Path, files: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, files);
            continue;
        }
        if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
}

fn violations(source: &str) -> Vec<String> {
    let production = source.split("#[cfg(test)]").next().unwrap_or(source);

    production
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .flat_map(|line| {
            FORBIDDEN
                .iter()
                .filter(|pattern| line.contains(*pattern))
                .map(|pattern| format!("`{pattern}` in `{}`", line.trim()))
                .collect::<Vec<_>>()
        })
        .collect()
}

#[test]
fn inner_layers_do_not_depend_on_frameworks_or_io() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut problems = Vec::new();

    for layer in INNER_LAYERS {
        let mut files = Vec::new();
        rust_files(&root.join(layer), &mut files);
        assert!(!files.is_empty(), "no files found in {layer}");

        for file in files {
            let source = fs::read_to_string(&file).unwrap();
            for violation in violations(&source) {
                problems.push(format!("{}: {violation}", file.display()));
            }
        }
    }

    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn detects_forbidden_imports() {
    assert_eq!(violations("use tauri::State;").len(), 1);
    assert_eq!(violations("use std::process::Command;").len(), 1);
    assert!(violations("// tauri is fine in comments").is_empty());
    assert!(violations("use serde::Serialize;\n#[cfg(test)]\nuse toml::x;").is_empty());
}
