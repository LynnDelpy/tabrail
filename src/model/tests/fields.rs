//! model.rs: the fields of a `list-panes` line: the last one (`@notify_done`) when its value holds a TAB, and the room a Tab keeps for them.
use super::{one, pane};
use crate::model::{tabs, DONE, FIELDS};

#[test]
fn a_tab_in_the_last_option_is_one_more_field_and_the_switch_then_reads_on() {
    let line = pane("1", "%1", true, "claude", &[(DONE, "off")]);
    assert_eq!(one(&[line.clone()]).chat().unwrap().done, "off");
    let longer = tabs(&[format!("{line}\tx")]);
    assert_eq!(longer[0].chat().unwrap().done, "", "off<TAB>x is not off (the hub's format compares the whole value)");
}

#[test]
fn a_tab_keeps_room_for_its_fields_and_no_more() {
    // collect() doubled the vector past 32 fields (33 held 64 slots, +2 MiB of PSS at 75 tabs in the perf harness)
    assert_eq!(one(&[pane("1", "%1", true, "zsh", &[])]).f.capacity(), FIELDS.len());
}
