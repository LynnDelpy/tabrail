//! The subscription's text (chats.rs): tmux evaluates it for every window of the session once a second, so the cheap test comes first. Measured on a throwaway server with 75 windows of 4 panes
//! (the tmux server's CPU): a bare `@*` subscription costs 0.05% of a core, the first text here (`m/r:` on `@claude` in every window, a regex per pane in a `#{P:}` loop, a clients loop in every
//! window) 0.93% over no subscription, this one 0.12% with no chat, 0.15% with 10 chats (0.22% with 30). `#{&&:}` and `#{||:}` expand both sides and `#{?}` only the branch it takes; a `m/r:` compiles its regex at every look and a
//! `#{P:}` builds a format per pane (the sidebar, the reader bar and a corner included). So a window with no `@claude` is `WINDOW|0|||||` after one option lookup; a chat's state is compared and never sent
//! as the hook wrote it (tmux writes a value raw: a newline in an option would end the line and a `%exit` after it the hub's reader); a pane loop tests its option before the regex; and `@notify_done` is
//! looked at only in a done chat, the one place `quiet` is read.
use super::SUB;

/// In view: the window is its session's current one and a client that is no control client (the hub is one, and `session_attached` counts it) is attached to that session; only that one window asks
/// the clients. In a `#{L:}` loop `client_session` is the client's and `session_name` still the window's (tmux passes the loop the outer session): a `session_id` there would be the window's on both sides.
pub const VIEW: &str = "#{?#{window_active},#{?#{!=:#{L:#{?#{&&:#{!:#{client_control_mode}},#{==:#{client_session},#{session_name}}},c,}},},1,0},0}";
const CLAUDE: &str = "#{?#{==:#{@claude},waiting},waiting,#{?#{==:#{@claude},done},done,x}}";
const WAIT: &str = "#{P:#{?#{@gate_wait},#{?#{m/r:^([1-9][0-9]*|merge);[^[:cntrl:]]+$,#{@gate_wait}},w,},}}"; // as model/wait.rs reads it
const QUIET: &str = "#{?#{==:#{@claude},done},#{P:#{?#{==:#{@notify_done},off},q,}},}";
const FORMAT: &str = "#{?#{@claude},#{window_id}|VIEW|CLAUDE|WAIT|QUIET|#{?#{==:#{@finished},1},1,}|#{window_name},#{window_id}|0|||||}";

/// The command that starts the subscription of the hub's own session (a control client's subscription is for the session it is attached to).
pub fn subscribe() -> String {
    let format = FORMAT.replace("VIEW", VIEW).replace("CLAUDE", CLAUDE).replace("WAIT", WAIT).replace("QUIET", QUIET);
    format!("refresh-client -B '{SUB}:@*:{format}'")
}
