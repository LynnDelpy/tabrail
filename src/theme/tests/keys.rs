//! The keys the code asks the palette for are keys of every theme: the literals of `fg("..")` and `hex("..")` in the sources, the status kinds and the marks' keys.
use crate::look::class::{mark, Class::{Done, Failed, Idle, NeedsYou, Working}};
use crate::theme::KEYS;
use std::{fs, path::Path};

fn sources(dir: &Path, out: &mut Vec<String>) {
    for e in fs::read_dir(dir).unwrap().flatten() {
        let (p, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
        if p.is_dir() && name != "tests" {
            sources(&p, out);
        } else if name.ends_with(".rs") && name != "tests.rs" {
            out.push(fs::read_to_string(&p).unwrap());
        }
    }
}

/// A key the palette is asked for is a key of every theme, or `fail` (`wait`'s red).
fn known(key: &str) -> bool {
    KEYS.contains(&key) || key == "fail"
}

#[test]
fn every_literal_key_in_the_sources_is_a_key_of_every_theme() {
    let (mut files, mut seen) = (Vec::new(), Vec::new());
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    for text in &files {
        for call in ["fg(\"", "hex(\""] {
            seen.extend(text.match_indices(call).filter(|(at, _)| !text[..*at].ends_with(|c: char| c.is_alphanumeric() || c == '_')).filter_map(|(at, _)| text[at + call.len()..].split_once('"').map(|(k, _)| k.to_string())));
        }
    }
    assert!(seen.len() > 30, "the scan reads the sources: {}", seen.len());
    for key in &seen {
        assert!(known(key), "fg/hex asks for {key:?}, which no theme names");
    }
}

#[test]
fn the_status_kinds_and_every_marks_key_are_keys_of_every_theme() {
    for kind in ["busy", "wait", "done", "fail", "dim"] {
        assert!(known(kind), "{kind}");
    }
    for class in [NeedsYou, Failed, Working, Done, Idle] {
        for shapes in [false, true] {
            let key = mark(class, shapes).1;
            assert!(KEYS.contains(&key), "{key}: the marks use a key of the themes, `fail` is not one");
        }
    }
    assert_eq!(mark(Failed, false).1, "failed");
}
