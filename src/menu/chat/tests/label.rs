//! menu/chat.rs: what the default entry says while the repo's origin is not known, and after.
use super::{file, pane};
use crate::{menu::chat::items, model::tabs};

#[test]
fn default_says_what_it_resolves_to_only_once_the_origin_is_known_and_is_ticked_as_ever() {
    let ts = tabs(&[pane("@1", "%5", "claude", true, ["", "once"], "")]);
    let f = file("project git@h:org-a/repo-a allowed blocked\n", "label");
    let m = |known: Option<Option<&str>>| items(&ts, &f, &mut |_| known.map(|u| u.map(String::from)), false)["@1"].gate.clone();
    let (before, repo, none) = (m(None), m(Some(Some("git@h:org-a/repo-a"))), m(Some(None)));
    assert!(before.contains("'✓ Push default' 4 {") && before.contains("'  Merge default' 8 {") && !before.contains("default ("), "never a guess: {before}");
    assert!(repo.contains("'✓ Push default (allowed)' 4 {") && repo.contains("'  Merge default (blocked)' 8 {") && none.contains("'✓ Push default (blocked)' 4 {"), "{repo} {none}");
}
