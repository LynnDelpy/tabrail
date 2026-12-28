use super::*;

#[test]
fn replies_of_the_hubs_own_command_whatever_their_number_are_dropped_up_to_its_marker_and_shift_nobody_else() {
    let (mut st, (a, a_end)) = (state(), sidebar());
    let ia = st.join(a);
    st.command(ia, "x");
    st.own("if -F 1 \"refresh-client -A '%3:continue'\""); // an if whose condition holds: two replies, then the marker's
    st.command(ia, "y");
    st.reply(&["x".to_string()]);
    st.reply(&[]);
    st.reply(&[]);
    st.reply(&["tabrail-sync".to_string()]);
    st.reply(&["y".to_string()]);
    assert_eq!(got(&a_end, 4), ["r x", "e", "r y", "e"]);
}

#[test]
fn an_error_reply_of_the_hubs_own_command_is_dropped_like_any_other() {
    let (mut st, (a, a_end)) = (state(), sidebar());
    let ia = st.join(a);
    st.own("refresh-client -A '%999:continue'");
    st.command(ia, "y");
    st.reply(&["can't find pane: %999".to_string()]); // what %error carries
    st.reply(&["tabrail-sync".to_string()]);
    st.reply(&["y".to_string()]);
    assert_eq!(got(&a_end, 2), ["r y", "e"]);
}

#[test]
fn the_hubs_own_command_and_its_marker_are_written_together() {
    let mut cat = Command::new("cat").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("cat");
    let (stdin, stdout) = (cat.stdin.take().expect("piped"), cat.stdout.take().expect("piped"));
    State::new(stdin).own("set -pu -t '%3' @progress");
    let lines: Vec<String> = BufReader::new(stdout).lines().take(2).map_while(Result::ok).collect();
    assert_eq!(lines, ["set -pu -t '%3' @progress", "display-message -p tabrail-sync"]);
}

#[test]
fn a_refused_subscription_is_dropped_with_the_rest_and_the_hub_runs_on_without_one() {
    let (mut st, (a, a_end)) = (state(), sidebar());
    let ia = st.join(a);
    st.own(&crate::hub::chats::subscribe()); // tmux before 3.2 answers `unknown flag -B` as an %error
    st.command(ia, "y");
    st.reply(&["command refresh-client: unknown flag -B".to_string()]);
    st.reply(&["tabrail-sync".to_string()]);
    st.reply(&["y".to_string()]);
    assert_eq!(got(&a_end, 2), ["r y", "e"]);
}
