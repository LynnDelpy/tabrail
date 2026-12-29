//! menu/chat/done.rs and chat.rs: the memory the stored texts of a row take.
use super::{chats, file, tab};
use crate::{draw::Row, menu::chat::extend};

#[test]
fn the_text_a_row_keeps_has_room_for_what_it_holds_and_no_more() {
    // `Files::write` keeps one text per row of the sidebar's window: amortized growth by a push that crosses a power of two doubled each Claude row's (probed in the perf harness: +2 MiB of PSS at 75 tabs).
    // Two bases: `reserve` grows to the larger of double the capacity and what is needed, so it differs from `reserve_exact` only where double is the larger: a base of 1200 (2402 against under 2000), not one of 724 (1450 against about 1500, which the entries' tails alone pass)
    for len in [724, 1200] {
        let mut base = String::with_capacity(len + 1);
        base.push_str(&"y".repeat(len));
        base.push('\n');
        for wait in ["", "2;/r/repo"] {
            let c = chats(&tab(&[("%5", "claude", "", true)], "", wait), &file("", &format!("done-cap{len}{}", wait.len())), true);
            for height in [22, 23, 24, 25, 46] {
                let out = extend(base.clone(), Some(&Row::Tab("@1".into())), &c, height);
                assert!(out.capacity() <= out.len() + 8, "{len} {wait:?} at {height}: {} bytes in {}", out.len(), out.capacity());
            }
        }
    }
}
