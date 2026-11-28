//! Each layer of the crate uses only itself and the layers before it.
//!
//! Rust lets the modules of one crate refer to each other in any direction, so this test
//! enforces the order that `lib.rs` documents: every `crate::` path in a layer's files must
//! start with that layer or an earlier one.

use std::fs;
use std::path::{Path, PathBuf};

/// The layers, in order.
const LAYERS: [&str; 5] = ["foundation", "laws", "state", "processes", "simulation"];

/// Test-only helpers that any layer's tests may use.
const TEST_SUPPORT: &str = "test_support";

#[test]
fn every_layer_uses_only_itself_and_the_layers_before_it() {
    for (rank, layer) in LAYERS.iter().enumerate() {
        for file in rust_files(&source().join(layer)) {
            let text = fs::read_to_string(&file).expect("source files are readable");
            for used in crate_paths(&text) {
                assert!(
                    LAYERS[..=rank].contains(&used) || used == TEST_SUPPORT,
                    "{} uses `crate::{used}`, which is neither {layer} nor a layer before it",
                    file.display()
                );
            }
        }
    }
}

#[test]
fn the_crate_holds_only_its_root_and_its_layers() {
    let mut entries: Vec<String> = fs::read_dir(source())
        .expect("the source folder is readable")
        .map(|entry| entry.expect("entries are readable").file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .collect();
    entries.sort();
    let mut expected: Vec<String> = LAYERS.iter().map(|&layer| layer.to_owned()).collect();
    expected.extend(["lib.rs".to_owned(), format!("{TEST_SUPPORT}.rs")]);
    expected.sort();
    assert_eq!(entries, expected);
}

/// The crate's source folder.
fn source() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

/// Every Rust file under `folder`, including subfolders.
fn rust_files(folder: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).expect("layer folders are readable") {
        let path = entry.expect("entries are readable").path();
        if path.is_dir() {
            files.extend(rust_files(&path));
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    files
}

/// The first segment of every `crate::` path in `text`, such as `state` in
/// `crate::state::world::World`.
fn crate_paths(text: &str) -> impl Iterator<Item = &str> {
    text.match_indices("crate::").map(|(start, prefix)| {
        let rest = &text[start + prefix.len()..];
        let end = rest
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(rest.len());
        &rest[..end]
    })
}
