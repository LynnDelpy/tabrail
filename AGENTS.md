## tabrail (tmux sidebar)

A sidebar in the left pane of every tmux tab: all tabs grouped by project, Claude Code's state, timers,
mouse menus and dragging. Rust binary (`src/`) plus bash helpers and `tabrail.tmux`, which the user's
tmux.conf loads (it sources `tabrail-mouse.tmux`, and that `tabrail-mouse-mod.tmux`). `README.md` is the reference for behaviour and setup. BMAD planning output goes to
`_bmad-output/`.

## Building and testing

- `cargo build --release --offline`: standard library only, no crates (crates.io is not reachable
  without the proxy, and none are needed). After a build, `tabrail-tmux restart` restarts the sidebars.
- The tests are in `test/`, run from the repo root, one at a time: `./test/tabrail-reader-test`. A
  test reaches the scripts it drives through `$R` (the repo root) and its sibling test files through
  `$D`, both set by `test/tabrail-test-lib`. A new test file goes there too. A check of several conditions that must all
  hold is `checkp LABEL NAME COND [NAME COND]…` (the lib's): its FAIL names the parts that did not, with a value in a
  NAME where it helps; `check` with one `&&` chain says only that one of them did not (it cost a debugging round).
- Never test against the user's tmux (the default socket): it runs their work, Claude chats included.
  Use a throwaway server, `tmux -L test -f <conf>`, and show it inside a second one to see and drive it:
  `tmux -L outer -f /dev/null new -d "TMUX= tmux -L test attach"` (`-f /dev/null`: not the user's
  tmux.conf with its plugins), then `tmux -L outer capture-pane -p` reads the screen and
  `tmux -L outer send-keys -l $'\e[<0;5;3M'` sends a real mouse click (SGR: button 0 left, 2 right,
  32 drag; `M` press, `m` release; 64 and 65 the wheel up and down, a press only) through tmux's own bindings. `tabrail-reader-test` does it so.
  Menu files of a test server start with its pid, and so do its hub's socket and lock (`PID-hub-…`, the
  sidebars' one tmux connection per session, `src/hub.rs`): delete only those, never another server's.
- `tabrail-todo` writes the user's real todo list (`@tabrail_todo`, else `~/.local/state/tabrail/todo`),
  and in a Claude session (`CLAUDE_CODE_SESSION_ID` set) an add is an agent's item: while testing it,
  always set `XDG_STATE_HOME` to a temp dir and `TMUX` to a server of your own, as `tabrail-todo-test`
  does, and never run it bare. `tabrail-corner` reads that same list and adds a floating pane to every
  tab of the server `TMUX` names, and its `watch` outlives the command that started it: run it only
  against a throwaway server with `@tabrail_todo` set, as `tabrail-corner-test` does. Your own shell
  usually has `TMUX` set to the user's server, so a bare run of either lands there.
- A test isolates `CLAUDE_CONFIG_DIR` the way it isolates `XDG_STATE_HOME` (`test/tabrail-test-lib` does):
  a throwaway server reuses the very pane ids that the user's live Claude session records
  (`$CLAUDE_CONFIG_DIR/sessions`) name, so the user's running Claudes would steer the test's sidebars.
- Helper scripts called from a shell outside that server need `TMUX=<its socket>,0,0`, or they act on
  the user's tmux. That includes a socket that came out
  empty: `TMUX=",$pid,0"` (a `$(sock)` that failed, a lib that did not source) makes tmux fall back to the
  default socket, the user's server. A scratch script that drives a helper runs with `set -e` and checks
  `[[ -S $(sock) ]]` first (a `tabrail-tmux restart` once respawned the user's sidebars from a build tree). When a test server runs tabrail, kill its sidebars with it and never `pkill -f` by a
  pattern that also matches your own command line.

## Conventions

- Files under 100 lines; split by job (see README's Files table).
- tmux options the sidebar uses: pane `@sidebar` (this pane is a sidebar), `@reader` and `@reader_big`
  (the reader pane and whether it is grown; never `@sidebar`), `@corner` (a todo corner's floating
  pane, `tabrail-corner`; never `@sidebar`) and `@corner_big` (`big` or `detail`: that corner is
  grown, and whether its detail rows are open), `@progress` (what a pane reports of its progress, `STATE;PERCENT;EPOCH`, `tabrail-progress`: field 27 of `model::FIELDS`, parsed strictly into `Tab.progress`, drawn by `row.rs` and `progress.rs` as a glyph in front of the status; a pane option, display only: the sidebar never writes it, `tabrail-progress` and the hub do (below)), `@notify_done` (a Claude pane's done switch: `off` on any pane of a window silences the window's done note, never its needs-you; read by the hub's subscription through a `#{P:}` loop (`src/hub/chats.rs`), never written by tabrail until look story 5's menu entry: by hand `tmux set -p -t %N @notify_done off`), `@resume_claude` (the session id a restored pane's Claude resumes: `tabrail-claude-keep load`
  sets it between resurrect creating every pane and typing into them, `tabrail-claude-resume` reads it once and unsets it; a pane option, never the
  sidebar's window `@claude*` state), window
  `@group`, `@claude*`, `@finished`, `@sidebar_relayout`, `@corner_at` (the window and sidebar width
  its corner was fitted to), global `@sidebar_fold`, `@sidebar_scroll` (the list lines above the sidebar's window onto its list, `src/draw/view.rs`, read in the `display -p` every frame asks, shared by every tab's sidebar; written by a sidebar just shown whose current tab is out of view, `src/frame.rs`, and by the wheel over it, `src/turn/wheel.rs`, never by a redraw), `@sidebar_width`, `@sidebar_drag`,
  `@tabrail_out`, `@tabrail_groups`, `@tabrail_dir`, `@tabrail_reader` (the reader pane's command), `@tabrail_ci` (the CI panel's command, `src/ci.rs`) and `@tabrail_ci_every` (its seconds, 30), `@tabrail_git` (the git panel's command, `src/git.rs`) and `@tabrail_git_every` (its seconds, 120), `@tabrail_backup` (the backup panel's command, `src/backup.rs`) and `@tabrail_backup_every` (its seconds, 300), `@tabrail_ci_ctl` (the CI panel's control command: its words, then `detail`, `log`, `rerun` or `cancel` and the run's URL, as arguments of their own and never through a shell, read through the hub when a run is opened (`src/ci/open.rs`: `detail` and `log` are read jobs killed when the view is left) or a key `r` or `c` comes in (`src/ci/select/act.rs`: `rerun` and `cancel` run through `src/ctl.rs`, one at a time, in a session of its own, never killed by a hidden page)), `@tabrail_egress` (the connections panel's pair, `name:port` words, default `jump:5050 privoxy:8118`, `src/conn.rs`), `@tabrail_conn_ctl` (the command `u` and `d` on a connections row run as `CMD up|down NAME`, its words split on blanks and never through a shell, read through the hub at each key: `conn/select/act.rs`, `src/ctl.rs`),
  `@tabrail_reader_started`, `@tabrail_restore` (the pid of a running resurrect `restore.sh`, set by
  tabrail.tmux's pre-restore hook and cleared by its post hook: `tabrail-reader` idles while it names
  a live one), `@tabrail_todo` (the todo list's file, `tabrail-todo`), `@corner_hide`
  (prefix t hid the corners) and `@corner_on` (a corner belongs in every tab: what the resize and
  layout hooks check, with `@corner_at`, before they spawn anything), window `@dash` (the session's
  dashboard tab, `tabrail-dash`; the sidebar pins its row, `src/draw/pin.rs`: `Tab.dash`, its `group` empty because the window keeps `@group Default` for
  resurrect and Alt+0, drag code sees the row through `pin::unpin`) with its panels' pane options `@dash_panel` (`agents`, `ci`, `git`, `conn` or `backup`), `@dash_big` (this panel has the whole
  page: `PWxPH CW SH SW GW BW`, the layout's numbers for the way back (`SW` is an ignored slot, written 0: a value with a width there is from a build that had a sixth panel, and its bottom row's height and backup's width give way to the defaults; a value of four fields, from before the git panel, or of five, from before the backup panel, has the default for the width it lacks), `tabrail-dash-grow`; panels are resized, never zoomed, and a pane
  outside the dashboard tab or `@sidebar_width` is never touched) and
  `@dash_told` (the panel is sent ESC [ I and ESC [ O as it gains and loses the keyboard, ESC [ O on every
  change of the active pane it did not take: keep a program that acts on every key out of `TOLD` in `tabrail-dash`, as such a program would take the focus sequences for its own input).
  The agents panel is `tabrail --agents` (`src/agents.rs`; its row starts with the chat's mark, `src/look/class.rs`: `of(tab, now)` is one of five classes or none and reads `status::status`'s result, `@finished` (`unseen`: the window's, so a shell command of 10 s ending out of sight in any pane sets it, and the hub sets it where a chat's `@claude` goes to `done` on a window not in view: the notifications bullet below) and `@gate_wait`, and returns idle for a chat with no `@claude` before `status::status` runs (its `own()`, the shell's `⏱`, `✗` or `✓`, is not the chat's class: pinned with a split tab); `mark(class, shapes)` gives the glyph and the palette key, `failed` being the one key only a mark uses: `fail` is `wait`'s colour), the CI panel `tabrail --ci` (`src/ci.rs`), the git panel `tabrail --git` (`src/git.rs`: the CI panel's twin, options `@tabrail_git` and `@tabrail_git_every`, lines `kind id name ref state since [url [note]]`), the backup panel `tabrail --backup` (`src/backup.rs`: the git panel's twin, options `@tabrail_backup` and `@tabrail_backup_every` (300), the same line format with the kinds `backup` (the list), `item` (`item id name ref state since [url [note]]`, `ref` the `backup` row's id, one whose row is not there never listed, an id is one of its kind: `Row.item`, `Row.items` is what the table counts for a backup) and `stat`, states `failed`, `late`, `running`, `ok`; a row is the mark, the name, the state and the age, and what it covers and its note where the panel has twelve columns more, and Enter's note and URL are cut to the panel's width; Enter on a row with items opens its page in place (`src/backup/open.rs`: the row's line, then its items under a selection that is the list's own `Select`, `←` or Esc back, `turn.rs` the keys and lines), the list's last row says `Enter: the N problems` where nothing else wants it; nothing contacts a backup host: the command does, and the default source is vmConfig's; the CI, git and backup panels are copies of one another with their own names and defaults, so a fix to one belongs in the other two) and the connections panel `tabrail --conn` (`src/conn.rs`, whose scan reads `/proc` and `/sys` only: tabrail never runs `ssh`, not even `ssh -G`, which runs `Match exec`, and only a key runs a command, `@tabrail_conn_ctl`, below; `TABRAIL_SSH_CONFIG` and `TABRAIL_NET_DIR` move the config and the interfaces for a test, and `TABRAIL_CONN_MARK`, which `test/tabrail-test-lib` sets, limits the panel to processes whose command line has that word, which `tabrail-conn-fake` adds: her own ssh sessions are rows of no test): never `@sidebar`, never a `sleep` named as the binary. The CI command runs only while the page is shown (a hidden panel kills a running one with its children), and a panel loop that waits on a timer first looks whether a key came in during its own asks (`t.keys`), or the key waits the whole tick. The buffer
  `sidebar-refresh` is the "redraw now" signal. Keep these names: running sidebars find each other
  by them.
- The settings file, `$XDG_CONFIG_HOME/tabrail/settings` (else `~/.config/tabrail/settings`; README has the format), is tabrail's own and what a tmux restart
  keeps of the chat gate's settings (the per-chat values are pane options and do not). `tabrail --settings` (`src/settings.rs`: a mode of the one binary,
  run in a popup by `tabrail-settings`, which Alt+i in `tabrail-keys.tmux` and the empty-space menu's Settings… run) is its writer, and `tabrail-gate project` (bash)
  appends a `project` line to it, the one other writer; it is a process of
  its own with no hub, reads the machine once when it opens (`env.rs`: `jq` and `lazygit` on PATH, `tabrail-gate check` as a text in
  `$CLAUDE_CONFIG_DIR/settings.json`, the `@tabrail_*` options) and never edits settings.json or a git config. Its rows are the list in `rows.rs`: a feature
  adds a `Row` (`needs` names what it lacks: a row that needs something reads `off`, says so and takes no key; a `Kind::Choice` row has a list of its own, the first its default:
  `Status marks`, key `marks`, `dots` or `shapes`, read by `look::shapes` on each draw of the agents panel and by no bash reader; `Agents list`, key `agents`, a feature that is on unless the line says `off`, read by `look::agents(file, force)` once a frame by the sidebar (`draw/block.rs` `read`: only where a Claude tab exists, the file shared with the menus' read) and by no bash reader, and `TABRAIL_AGENTS=off` in the sidebar's environment forces it off, which `test/tabrail-test-lib` sets for every test). The theme rows (`Theme`, `Light theme`, `Dark theme`, `Auto switch`: keys `theme`, `light-theme`, `dark-theme`, `auto-theme`, `Kind::Choice` lists of `theme::THEMES`' names, Auto's `off`, `on`: a Feature would read on by default; each row's `note` says `after a restart`, as nothing but a restart reads them again, and a row's note must not contain another row's label, the shell test finds a row by it) are read by `theme.rs`, never by a bash reader. The `Notify` row (key `notify`, a `Kind::Choice` whose list `hub::notify::NAMES`, a test's, pins: `off`, `message`, `bell`, `desktop`, off by default; `needs notify-send` only for the value `desktop` (`rows::lacks`: the row stays switchable) is read by the hub at each change and by no bash reader) is the twelfth and last: the page is 28 lines and a border of 2 in the popup, `-h 30`, no slack. The popup is `-h 30` and `settings/tests/page.rs` reads that number from `tabrail-settings`: raise it there first when a row is added. Bash reads the file through
  `tabrail-settings-read` (`settings_get`, `settings_project`, the answer in `REPLY`, no fork: the hook runs before every Bash call) and the two readers must
  agree: the last line of a key wins, blanks and a CR at the ends are nothing, a value a key does not know is its default, and a line it does not know (a
  comment, a `project URL PUSH MERGE` line, a later key) is kept by every write, which reads the file again first and never writes one that is not UTF-8 or cannot be
  read (`test/tabrail-settings-test` compares the page and the bash reader on one file; a blank is a space, a tab or a CR in both, the bash loops set their own `IFS`).
  `test/tabrail-test-lib` exports `TABRAIL_SETTINGS` (the settings file's path, which wins over `XDG_CONFIG_HOME`, as `TABRAIL_SSH_CONFIG` moves the ssh config) at the test's own `$T/config/tabrail/settings` for every test, as every sidebar reads the file for its menus (never move `XDG_CONFIG_HOME` itself in the lib: the startup programs of a login shell that keep their config under it would run their first-time setup in every pane, and a test that reads a pane's command would see them); a test that opens the page or the gate also sets `XDG_CONFIG_HOME` itself, before the servers start (`tabrail-test-lib-settings`; an inline `XDG_CONFIG_HOME=` in a test to move the file is dead while `TABRAIL_SETTINGS` is exported: `env -u TABRAIL_SETTINGS` it, as the bash-reader cases of `tabrail-settings-test-more` do), and
  `CLAUDE_CONFIG_DIR`; a test that wants tmux to find no server points `TMUX_TMPDIR` at an existing empty folder (a missing one falls back to /tmp: the user's socket); a unit test gives `file::path` and `env::find_on` the variables and the PATH text, and never reads the environment.

- The agents block (`src/draw/block.rs`, `src/look/text.rs`): the sidebar's pinned top under the header and the dashboard's row (`AGENTS`, a line per chat and its note line, `+N more`, `PROJECTS`), at most a third of the
  pane and none under 20 rows, with `agents off` or with no Claude tab. **A line of it is a `Row`** (rows are per screen line: the menu files by `menu.rs write`, the hit tests, the drag code and the ghost read `Screen.rows`, never the text): an
  entry and its note are `Row::Agent(window)`, a heading and `+N more` `Row::Nothing`; a line drawn with no row is a line no click, menu or drag knows. The pinned count is `Screen.top` and the first row a dragged group's ghost may take is `Screen.below` (a block
  moves it under `PROJECTS`): read them from the screen, never recompute them from the tabs, as the block depends on the pane's height, the file and `now` (`view::cut_at` takes `top`, `ghost.rs bare` leaves the pinned lines alone). `draw::screen` keeps its eight
  parameters for the tests (no block); the frame calls `screen_with`, and `view::cut` and `pin::lines` are shims for the tests. A press on an entry holds a `Drag` of `Row::Agent` that never gets a ghost, a release on the same entry or its note is the click (`drag/agent.rs`:
  `select-window`, then `select-pane -Z` of `Tab::chat`'s pane, which is `jump_pane`'s for a tab of several panes and the Claude of a tab of one: its window may remember the sidebar as active), a release anywhere else on the block, or a drag of an entry, does nothing, and no ghost
  shows over a line. Its order is story 1's classes (not the agents panel's tiers); a waiting chat's time is `@claude_at` (never `@claude_since`, the turn's start); the text of a line is `look/text.rs`'s one function (the status text without its leading glyph). The class names the
  mark, so a change to `status.rs` or `look/class.rs` reaches the panel and the block alike. A test of the sidebar's rows runs with the block off (`TABRAIL_AGENTS=off`, `test/tabrail-test-lib-look`); `tabrail-agents-block-test` and a perf run with the block on unset it.

- The themes (`src/theme.rs`, `themes/`, `src/draw/colour.rs`): the colours are one set of ten `KEYS` (`failed` and `dark` included: a theme names them all, `theme/tests/files.rs` pins every value of every theme and `keys.rs` scans the sources for every literal `fg("..")`/`hex("..")`),
  a value six hex digits or `ansi:N` (the `terminal` theme: `rgb()` writes `38;5;N`, so **never build on a colour being hex**: `head::lit` splits a row on `\x1b[38;`, `colour()` of a tint stays hex). The five files are `include_str!`ed, no folder is looked for at run time; the one script with colours, `tabrail-pick`, reads `themes/catppuccin-mocha` and what `tabrail --theme` prints (a line is a comment only if it starts with `#`: a note after a value drops the line in Rust and not in bash). `theme::resolve` is
  pure (settings text as a closure, `TABRAIL_PALETTE`'s text, the background as a closure that runs only with Auto on): default theme, chosen theme, `theme.KEY` lines, `TABRAIL_PALETTE`, a name that is no theme uses its row's own default (the page shows that one), a bad hex is ignored, each with a warning and the rest applied. `theme::init(&mode)` runs once at the top of `main` for every mode that draws (not the hub, the settings page, the keys page: nothing there reads a colour), prints the warnings
  and sets `draw::colour`'s one table; a unit test never calls it and `hex()` resolves from `TABRAIL_PALETTE` and the default theme at its first lookup, the same function. `main.rs` is exactly 100 lines: a new call goes where a line was joined, not after it. Auto switch asks tmux's `#{client_theme}` (one `display -p`, only with Auto on; empty on a throwaway server: no terminal reports), then `COLORFGBG`, then dark: the test lib unsets
  `COLORFGBG` and `TABRAIL_PALETTE` (the user's terminal and colours would reach a throwaway server), and a test sets what it wants after sourcing it. The group tint (`groups.conf`) is no key and `tabrail-colour`'s swatches write `#cdd6f4` themselves (README, Not seen). A new key goes in `KEYS`, in all five files and in `old()` of the files test, which fails for a theme that lacks it.

- The notifications (`src/hub/chats.rs`, `notify.rs`, `desktop.rs`; README, Notifications): the hub (not a sidebar) subscribes to tmux with one `refresh-client -B 'tabrail-chat:@*:FORMAT'` (`State::own` at its start, and a tmux that refuses it leaves a hub that never notifies: `state/tests/own.rs`), and `out.rs` takes the `%subscription-changed tabrail-chat` lines as `Up::Chat`, never as a notification for the sidebars (a shown sidebar takes every one and would redraw for each change of a chat's state). A value is `WINDOW|VIEW|CLAUDE|WAIT|QUIET|FINISHED|NAME`
  (the name last: `splitn`, it may hold a `|`; a new field goes before it, in `FORMAT`, `parse` and the order test); `Chats::apply` is the one place that compares a window's old value with its new one, pure and tested row by row. **Pitfalls found by probing 3.8:** `session_attached` counts the hub's control client (use `window_active` and a `#{L:}` loop over the clients that are no control client); inside a `#{L:}` loop `session_id` is the window's, not the client's (compare `client_session` with `session_name`); `rename-window` expands `#(…)` itself (a test that wants a raw `#(` in a name writes `##(`); `next-window` and `last-window` run `after-select-window` (there is no `after-next-window`), `new-window` does not; `#{l:#{=30:window_name}}` keeps a name out of a command's text (`##{` unbalances a loop's braces); a BEL written into a pane's tty (`run -b … > #{pane_tty}`) is the pane's output, so tmux's `alert-bell` takes it, and one written to a client's tty races tmux's own output. `@gate_wait` is read in the format as the sidebar parses it (`model/wait.rs`: a regex), `@notify_done off` on any pane of the window silences its done note and never its needs-you (the option is read, never written by tabrail yet; look story 5 gives it a menu entry), `@finished` is written
  by the hub only for a window whose `@claude` is not empty and only where `done` is new and the window is not in view, and cleared only for such a window in view (a tab with no chat keeps the shell hook's), whatever `Notify` says. The message's `run -C` must never take `-b`: its generated `display-message` commands are answered before the hub's `tabrail-sync` marker only while it runs in the hub's own queue (probed with two clients and none; `tabrail-notify-test` pins that a sidebar still gets its replies after one). The delivery is `notify::plan` (pure: commands for tmux, a text for the desktop; the settings file is read only for a change that has a note), `desktop.rs` starts one `notify-send` by argv and a thread kills it at its limit (8 s; `TABRAIL_NOTIFY_WAIT`, 1 to 8, a test's). A test (`tabrail-notify-test`) puts its fake `notify-send` in a folder of its own first on PATH before the servers start (the hub inherits the server's environment), reads the message off the outer client's last line, counts bells with an `alert-bell` hook in the inner server and finds a server's hubs with `pgrep -f -- "--hub .*/$spid-hub-"`. The subscription costs the tmux server about a millisecond a second at 75 windows: the perf line's `idle=` is the tmux server's CPU, which the subscription loads, and `hub=` (`tabrail-perf-test-cpu`) the hub's.

- The chat gate (`tabrail-gate`, bash and `jq`: `check` is Claude Code's PreToolUse hook, `value`, `set`, `setup`, `project`; `tabrail-gate-resolve`, `-words`, `-self`, `-forms`, `-gh`, `-check` and `-prepush` are sourced
  files, and the git side's hook sources the resolution too) keeps a chat's values in the pane options `@gate_push` and `@gate_merge` (`blocked`, `once`, `allowed`; any other text reads as not set)
  on the chat's Claude pane, never `@claude*` or `@pclaude*`, and in the settings file (a project's line by `git remote get-url origin`, the global `push` and `merge`): the one function
  `gate_value` reads them in that order at every call. A merge's `once` is spent in the one tmux client call that reads it (`display -p … \; if -F … set -p … blocked`): set to `blocked`, never
  unset (unset falls back to a project line that may say `allowed`), and the format read inherits a window's or global `@gate_*`. The hook costs a call that holds no `push` or `merge` no
  tmux call and no fork (`check` reads its input in bash, the settings file with `read`), a push or merge one tmux call and one `git` (per kind and repo in the command; a pane that tmux cannot answer for is `blocked`, and `display` of a pane that is gone is no error, so the reply carries `#{pane_id}`); a refusal marks the chat's pane with what waits (`gate_wait` in `tabrail-gate-resolve`, called by `check` and by the git side's pre-push gate: one tmux call more, `set -p @gate_wait COUNT;REPO` and the `sidebar-refresh` signal in one call, after a `git rev-parse --show-toplevel` and for a push one `git rev-list --count HEAD --not --remotes`; a merge writes `merge;REPO`, a count of 0 unsets the option, and where git cannot count, there is no pane, or REPO ends in `;` (tmux reads that as the end of a command) or holds a control character (the reader would take it for none), nothing is written and the old mark stays; the count is of `HEAD`, whatever ref the push names, and nothing clears the option but the next refusal (a push that goes through leaves it), the review's recount (below), a tmux restart or the pane going; the two `git` calls are bounded to 2 s each by `timeout` (one that is slower writes nothing); never the refusal's status or its stderr); a merge that names its repo is judged by the project line whose URL ends in `/OWNER/REPO` (`settings_project_named`, bash only: the page's reader has no use for it, nor for `settings_any_project`, which the Ctrl+Space menu asks before it looks up a repo's origin), `check` refuses a command that changes the gate (`tabrail-gate-self`: a speed bump, no boundary). The sidebar's menu for a Claude tab (`src/menu/chat.rs`) reads the chat's own `@gate_push` and `@gate_merge` with the frame's one `list-panes` (`model::FIELDS` 29 and 30, and 31 `@gate_wait`, kept per Claude pane as a `Seat`, `Tab::chat` picking the pane: the only one, else `@claude_multi`'s, else the first, as `tabrail-jump`, `tabrail-gate-pick` and `tabrail-menu-chat` do: change the four together), the settings file as the frame read it (once a frame, `draw/block.rs` `read`, the block's as well; `Files::write` takes it) and the chat's repo origin from `menu/chat/origins.rs`: the frame reads what is kept and never forks or waits (a path with no answer or one over a minute old is looked up by `git` on a thread the frame starts, the due paths one after the other, and the sidebar's own loop gets one `Event::Note` if an answer is new or changed (a `git` that gives none in 2 seconds leaves the old answer, and at first none: `default` stays plain); never a tmux command from that thread, whose reply would be taken for a command's; until a path's first answer the entry says `default` with no parenthesis, never a guess; the sidebar idles at 0.6% CPU); `@gate_wait` is read the same way (`Tab.wait`, strictly by `src/model/wait.rs`: `COUNT;REPO` with a count above 0, or `merge;REPO`, anything else is none; a pane that no longer runs Claude is no `Seat`, so its mark is not shown), `row.rs` draws `⇡2` (`⇡+` from ten, `⇡` for a merge) in the `wait` colour in front of the status after the progress mark and before the count of panes and the program, only where the name keeps 8 characters (a tab with no option adds not a byte: the pinned tests of `row/tests.rs` and `agents/rows/tests.rs`), and the agents panel's row (`agents/rows.rs`) ends in the note `push blocked, 2 commits` / `merge blocked`, kept out of `widths()` and of the order of the rows; the review (`tabrail-gate review PANE CLIENT [WINDOW]`, `tabrail-gate-review`, sourced) is the mark's use: a marked tab's menu gets `Review (N)` after the eight (`menu/chat/review.rs`: key 9, 23 rows for it where the eight need 22, left out below; the entry is built only while a tab is marked, the `review` row is not `off` and `lazygit` is on PATH, which `menu/chat/lazygit.rs` asks the file system once a minute and never per frame: a `stat` per PATH folder on the frame, so a PATH with a dead mount would stall that frame once a minute, the one lookup of the menu that is not on a thread), Alt+r's chooser a ninth choice, the agents panel's `r` on a row whose `Entry.review` (the chat's pane, `Tab::chat`'s: not `Entry.pane`, which is empty for a one-pane tab) is set; the script re-reads and strictly parses `@gate_wait` itself, runs `env -u CLAUDECODE lazygit -p REPO` in a popup (words of their own, `-d` with `#` doubled: it is a format), recounts with `gate_wait` after the popup (a merge's mark becomes the count, 0 unsets) and says what is only not so (no client, no lazygit, off, gone, no mark) as a message with status 0; a chat's own `tabrail-gate review` is refused by `tabrail-gate-self`; `File::project` must agree with `settings_project` (`test/tabrail-gate-test-menu` compares the menu's `default (X)` with `tabrail-gate value`). `tabrail-gate set KIND unset` takes a pane's option away. The chooser (`tabrail-gate-pick --pick`) resolves `default` in two processes at once that it lets go after 0.4 s (a slow `git` leaves `default` plain), and `test/tabrail-gate-test-slow` (a `git` stand-in that sleeps 1.5 s) pins that neither the menu nor the chooser waits for it. `tabrail-perf-test` has no Claude tab unless `CLAUDES=N` (`test/tabrail-perf-test-claude`, sourced: the test is full) gives tabs 2 to N+1 one, so a change to the frame's menu path is measured with it set. With `TABRAIL_AGENTS=` (set, empty) in front the agents block is on in those sidebars (the lib turns it off for every test) and the outer grows by its lines (`rows` in `tabrail-perf-test-claude`: AGENTS, PROJECTS, a line per Claude, a note line each with `GATEWAIT`; a list taller than the outer scrolls and the setup never sees the last tab, "setup timed out" at 75 tabs). `GATEWAIT=1` gives each of those panes a mark as well (`@gate_wait` `2;REPO`), which the Review entry and the row's `⇡2` need to be on the measured path. The git side (`tabrail-gate-hooks/hook`, a link of it per hook name git runs, and `tabrail-gate-prepush`) is set by three `env` pairs in Claude's `settings.json` that `tabrail-gate setup` prints and never by a git config file: it runs the repo's own hook first and for `pre-push` then the gate for `CLAUDECODE=1` (a push with no ref line passes and keeps a `once`; the dispatcher is bash and one `git rev-parse`, about 4 ms a hook, so a test that times a commit under that env sees about ten hooks). A new form goes in `tabrail-gate-forms` and in
  `test/tabrail-gate-test-forms`'s lists (a missed push is the failure, a false refusal of text is allowed). The parser's `gh` part is `tabrail-gate-gh`: whether a command is a merge is read from every word, which repo it names only from the words that are no option's value (the tables of `gate_gh_opt` are from `gh pr merge --help`, `gh api --help` and `glab mr merge --help`: a flag a table lacks takes the next word, and a URL there is judged with the directory too, as two merges); a directory the parse cannot read (`cd`, `pushd` or `git -C` with a variable, a `$(…)`, `-`, `~user`, an empty word, `pushd` with none) is `GATE_NODIR`, judged by the global value and, as one more noted directory (`GATE_ALT`, trimmed where a subshell or a `popd` gives the directory back), by the one the command was in: the strictest decides; an empty quoted word is a word (`GATE_EMPTY`); a function body (`gate_grp`, `fnn`) counts a merge twice, as a loop does; and the parse forks nothing (`test/tabrail-gate-test-gaps` counts the forks with `strace`). A test runs the hook as a process of a chat of its own throwaway server (`TMUX` and
  `TMUX_PANE` set in front of it, `as` in `test/tabrail-gate-test`) with its own `XDG_CONFIG_HOME`, scratch repos and a local bare remote (`tabrail-test-lib-gate`), and the hook's `tmux` is a stand-in
  that counts its calls. Never run `tabrail-gate check`, `set`, `value` or `review` (nor `tabrail-gate-pick`: a popup on her live client) by hand in a Claude session of the user's: `$TMUX` and `$TMUX_PANE` are the user's server and pane, and `project` writes the user's
  own settings file: run it with `env -u TMUX -u TMUX_PANE XDG_CONFIG_HOME=<scratch>` in a scratch repo.

- The Ctrl+Space menu (`tabrail-menu CLIENT PANE`, bash; its entries are tmux.conf text in the sourced `tabrail-menu-items`: `w Tab c m x s`, `v b k p y`, `d n z`, `i ? u r`, and `C-Space` last, with the Chat section's `1 2 3` after the Tabs (the sourced `tabrail-menu-chat`, below); the `?` is the keys page (`tabrail-keys-page`), and the user's own Tools letters are in no file of this repo: a new letter of the menu is checked against the user's own file by the user, and the first entry with a letter wins) is made when it opens and tabrail binds nothing to open it: the
  root `C-Space` binding is the user's (vmConfig's `bind -n C-Space run-shell -b "#{@tabrail_dir}/tabrail-menu '#{client_name}' '#{pane_id}'"`; a test conf has the same line). The global option `@tabrail_menu_extra` names the
  file of the user's own entries (the Tools section, a `display-menu` item per line, as in a tmux.conf; bash only trims a line, drops a trailing backslash and the blank and `#` lines, and never reads the syntax): none, missing, unreadable or empty is no
  section and no message. The menu goes to tmux as config text on stdin of `source-file -` (3.8 reads it; a text that does not parse runs nothing and exits 1, which is how a broken Tools line is found (an unknown command and a wrong number of words alike, both with a line number: `-:26: command display-menu: …`; a complaint without one, a client that went, is not the file's, so no second try): the menu is made again without Tools and a message
  says why; the message is a format, so the `#` and `%` of tmux's own error text are doubled). Items follow `--` in the `display-menu` command: a first heading `-Tabs` would otherwise be read as the option `-T`. A heading is a greyed entry (a name that
  starts with `-`). tmux expands the formats of an item's command when the menu OPENS and parses the result when the item is chosen, so a command holds only ids, the install dir and what `##` defers (`new-window -c "##{pane_current_path}"`, `kill-window ##W`): a folder or window name with a quote and a `;` is command text otherwise (the old menu had that hole); `test/tabrail-menu-test` fails on any other format in a generated command and drives a hostile folder and window name. The menu costs two tmux calls (one tmux process, `display -p` for the option and the rows (`#{window_height}`: the client's less its status line, which tmux keeps free of a menu) and `list-panes` of the pane's window for the chat, then `source-file -`; three where a Tools line is not read, since the note that says so is a `display-message` line of the same text, never a call of its own, and only tmux rejecting tabrail's own text costs a fourth, a message) and never a redraw; tmux cuts a menu taller than the window's rows minus 2 borders, and says nothing (probed on 3.8: on a client
  of 24 rows with no status line 22 rows are drawn whole, 23 or more without the bottom border and the rows past the 23rd, with one 21 are, the keys of the cut rows still work), so the headings are left out first, then the separator in front of `send Ctrl+Space` (22 rows: tabrail's own entries show on 24 rows). The Chat section (`tabrail-menu-chat`, keys `1` Push, `2` Merge, `3` Review) is the chat of the pane's tab as the pick finds it (the only Claude pane, else `@claude_multi`'s, else the first: the fourth copy of the rule, which `test/tabrail-menu-test-chat` compares with `tabrail-gate-pick`'s on six tabs) and reads all it needs from the menu's one `list-panes` (no `tabrail-gate value` or `review --label` process: each asks tmux again): `gate_from` and `gate_by` (`tabrail-gate-resolve`, the pane's own value, else the project's line by origin, else the global value, `GATE_FROM` saying which: `gate_file` is the same steps), `review_parse` and `review_label` (`tabrail-gate-review`, one strict parse for `review --label` and the menu) and `settings_any_project`. The one look at a repo is `git remote get-url origin` in the chat's folder, bounded to 0.4 s, only for a chat with no value of its own while the file has a project line at all: none that answers leaves `Push: default` with no parenthesis, never a guess. Push and Merge cycle the pane's own value (blocked, once, allowed, default = the option unset, blocked again): an entry's command is `tabrail-gate set KIND NEXT PANE` with NEXT computed when the menu opens, run as the user's menu and never through a chat (the hook refuses a chat's own `set`). With no Claude, the gate off or the chat menu off in the settings file the three are greyed (a name that starts with `-`, the key kept: tmux hides and ignores it, and the keys test and the uniqueness check still see it), the last one saying which; Review is greyed where its row is off, lazygit is not on PATH or nothing waits. A line of `list-panes` that is not whole, or a number of lines other than the window's panes (a newline in a path or an option), leaves no chat: nothing can make a pane up. A test drives `tabrail-menu` through a `tmux` stand-in in a folder of its own (it logs its calls and keeps the stdin of `source-file -`: `test/tabrail-menu-test`) and Ctrl+Space through the outer server;
  it never presses `r` (that sources the user's `~/.tmux.conf` into the throwaway server) and never runs a command of the user's own Tools. A stand-in whose last command is a false `(( ))` exits 1 on success: end its branches with `exit 0`.

- The keys page: `tabrail-keys.list` is the one list of tabrail's keys (five fields with a TAB, the first lines say so: WHERE `tmux` with REF `TABLE:KEY` of `list-keys`, `menu` with the menu's letter, `pane` with `-` for a key that a program reads and no test can look up), `tabrail-keys-page CLIENT` opens `tabrail --keys FILE` (`src/keypage.rs`: a process of its own in a popup, no tmux call once open, nothing wraps, the screen and modes put back on every way out) with `run-shell -b` from the menu's `?` and from `?` in the key tables `sidenav` and `panes` (every Alt letter is taken, so no root key opens it), and `tabrail-keys-page --md` makes README's table between its two `keys:` marker lines. **A new key gets a row, and `tabrail-keys-page --readme` rewrites README's table after any change of the list**: `test/tabrail-keys-test` fails for a keyboard binding that `tabrail.tmux` makes or changes (a server that sourced it against `-f /dev/null`) with no `tmux` row, a `tmux` row with no binding, a menu letter and its row apart, a README table out of date and a line of another shape (named by line: an editor that turned the TAB into spaces). Mouse bindings are left out by the key's name and each is proved a mouse key (a pattern that took a keyboard binding with them fails) and counted; the text width is `chars().count()` as elsewhere (`src/width.rs` is the sidebar's width): the list has no wide character (the test checks), and a line is cut at the width. A session created on a server that sourced `tabrail.tmux` gets a sidebar next to its pane (a 10 by 40 pane is 13 wide): a test of a program's size runs it on a server that did not (`-f /dev/null`, `$BASE` in the keys test).

## tmux pitfalls (each cost a debugging round)

- Control mode: every command in a `;` list gets its own `%begin/%end` reply; send one command per line
  and wait for its reply. Replies to our commands are flagged 1, the attach's own block 0.
- A menu (`display-menu`) only takes mouse clicks when tmux opens it from a mouse key binding; opened by
  a command it ignores clicks and closes on the button release (`-O` makes it not show at all). Hence
  menus are files per row that the `MouseUp3Pane` binding sources. A numeric `-y` is the menu's bottom.
- tmux redraws a pane over an open menu: draw only lines that changed (`draw::changes`) and pause
  drawing while a menu is open.
- `command-prompt` replaces `%1`…`%9` in its template, so a pane id like `%12` becomes "answer1" + "2":
  pass pane ids through prompts without the `%`.
- Pane ids repeat across tmux servers: files keyed by pane carry the server pid.
- Releasing a drag on another tab's row must not switch tabs on the press: the release then reaches
  the other tab's sidebar, which knows nothing of the drag. Switch on release.
- A `run-shell` without `-b` in tmux.conf holds tmux's global command queue until its job's output
  closes: notify hooks (`session-window-changed`, `window-resized`, `window-layout-changed`,
  `pane-exited`) wait behind it, `after-*` hooks and key bindings do not. tmux-continuum's restore
  keeps that output open for the whole restore, resurrect's spinner for good once one of its
  `display-message` clients is held (a client that becomes the first while the config loads waits).
- `pgrep -f` for resurrect's restore: anchor it (`^bash …/restore[.]sh`), or it matches any command
  line that names the file, your own shell's included.
- tmux.conf `$VAR` and `~` expand only outside single quotes; hooks run `run-shell` with formats
  expanded (`#{@tabrail_dir}`), not with tmux.conf variables.
- `move-pane` moves the pane `-t` names, not `-s` ("pane is not floating" otherwise). A window that
  shrinks drags a floating pane along to keep it in view; one that grows leaves it where it was, so a
  corner is put back on `window-resized`.
- A socket file under `/tmp/tmux-$UID` outlives its server: `[[ -S ]]` is no liveness check, and a
  loop keyed on it leaks a process per dead test server. `[[ -d /proc/#{pid} ]]` is the live one.
- The wheel reaches a sidebar like a click, with no binding of ours: tmux 3.8's `WheelUpPane` sends it on to a pane with `mouse_any_flag`
  (else it enters copy mode), `WheelDownPane` is unbound and goes to the pane under the pointer as any unbound mouse key does (a config that
  rebinds either is where a wheel that does nothing comes from: `tmux list-keys -T root | grep -i wheel`). The report is button 64 (up) or 65 (down), a press only (an `m` never comes), with shift 4, meta 8 and ctrl 16
  added (68, 69, 72, 80 …) and 66 and 67 for a tilt: `input::wheel` takes the two plain ones, `Tmux::notches` sums them, `turn/wheel.rs`
  writes once a turn. A test that a notch writes nothing needs a value no write gives (`500`, `x`): `show -gv` cannot tell a rewrite of the same.
- tmux's own `MouseDown3Pane` opens its pane menu over a pane that asks for no mouse reporting, and
  that menu then swallows the release a `MouseUp3Pane` binding of ours needs: a pane whose rows have
  menus of their own must ask for mouse reporting (`\e[?1000h\e[?1006h`), as the sidebar and the
  grown corner do, or tmux's menu takes the right click instead.
- A pane program is only sent focus in and out (`\e[?1004h`, `\e[I`/`\e[O`) while the global
  `focus-events` is on, which is not ours to set: a pane that must know when it has the keyboard is
  told by a hook (`window-pane-changed`, `session-window-changed`) with `send-keys`.
- `LINES` is bash's own name for the terminal's rows: bash overwrites a variable of ours by that name
  on every SIGWINCH, which a `resize-pane` of our own brings. An array of drawn rows is `BLOCK`.
- tmux gives a pane its new size on a timer of its own, so a block drawn right after `resize-pane`
  can be wider than the pane: draw with wrapping off (`\e[?7l`) and erase nothing to the end of a row
  (without wrapping the cursor stays in the last column a full row fills, and `\e[K` would take it).
- `stty -icanon -echo -isig` is not enough for a pane that reads keys: `-isig` leaves `ixon` on, so
  C-s stops the pane's output and never arrives (nor does C-q), and `-icanon` leaves `icrnl` alone, so
  Enter only reads as an empty key while the line discipline still turns tmux's CR into a newline.
  Ask for `-ixon icrnl` as well, and read a whole escape sequence out: a key handler that lets the
  tail of a split one through a byte at a time turns `;3M` into whatever `3` is bound to.
- `send-keys -l "$text"` reads a text starting with a dash as flags ("invalid flag --"): pass `--`
  first. Same for a helper of ours that forwards a text to a command with flags of its own.
- A `run-shell` in a hook holds tmux's command queue (above), so guard it with a format rather than
  letting it run on every event: `if -F "#{W:#{P:#{@corner_big}}}" { run -C "…" }` costs a format
  while nothing matches, where the bare `run -C "…"` costs a queue pass on every tab switch.
- A corner's `ensure` runs in another process than the corner's own program and has none of its
  state (no selection, no scroll): what it computes must still agree on the pane's size, or the two
  resize against each other once a second.
- An apostrophe in a comment inside a single-quoted awk program ends the quote: `# the tabs' own
  panes` hands the rest of the program to bash, which cannot parse it. `bash -n` on that file catches
  it, on the script that sources it never (`source` is runtime); and a comment-only edit made after a
  green run is not re-run, so the file ships broken.
- A pane that loses rows moves the rows below the cursor into its history whatever `scroll-on-clear`
  says, and a pane that grows takes rows back *out* of it. So `#{history_size}` read after a resize
  and back reads the same as before, on a broken build too: measure it while the pane is small. A
  pane on the alternate screen (`\e[?1049h`) keeps no history at all, so neither a clear nor a shrink
  can leak there, and `clear-history` on it does nothing but cancel copy mode.
- tmux-resurrect saves pane contents only while `@resurrect-capture-pane-contents` is on, which a
  throwaway server has only if the test sets it (`save.sh` skips `dump_pane_contents` otherwise), and
  it names them `pane_contents/pane-SESSION:WINDOW.PANE` inside `pane_contents.tar.gz`, never by pane
  id. `capture_pane_contents` writes a file only `if pane_has_any_content`, so a blank pane (a slot
  waiting as `sleep`, a sidebar whose tab was hidden and never drew) is saved as no file: a missing
  file is the good outcome, and a check that reads it as a failure fails on a healthy tree. Each of
  those two cost a false alarm.
- `/proc/PID/io` `wchar` counts `write()`, not `sendto()`: a Rust `UnixStream` sends with `sendto`, so a test
  of "who writes" that reads `wchar` alone sees a sidebar that asks the hub every second as silent (it looked
  like a stalled sidebar until `strace` showed it ticking). `tabrail-shown-test` adds the context switches of
  the process's threads, which a blocked hidden sidebar does not move.
- A user key for tabrail goes in the root table (`bind -n M-x`), never `prefix`: Lynn's prefix is `None`
  (`tmux-menu.conf`: Ctrl+Space opens a menu), so a prefix binding is unreachable for her and a test on the
  library's default prefix passes anyway (the dashboard's test sets `prefix None`). Drive a key through the
  outer server (`o send-keys -t o M-v`): `send-keys -t PANE` on the inner one skips the key tables. Her zsh
  binds the Alt letters a b c d f g h j k l m n p q s t u w x y z (`zsh -ic 'bindkey -L'`): the dashboard has v, e and o, the settings page i and the chat gate's chooser r: none is left.
- A popup (`display-popup`) starts in the session's directory, not the pane's, and its environment has `TMUX` but no `TMUX_PANE` (tmux 3.8, probed with a logging copy of `tabrail-gate-pick`): the pane is there only where the server's own
  environment has one, as a server started from a pane inherits its parent's (`set-environment -g TMUX_PANE %N` makes a test server do it, `test/tabrail-gate-test-menu-more`). (Real use has no such `TMUX_PANE` unless the server was started from a pane: the pin guards the guard, not a live path.) A helper a popup starts that must not act on a pane of the popup's own runs
  with `env -u TMUX -u TMUX_PANE` (`tabrail-gate-pick`'s `default`), and a test of the working directory it falls back to makes the session's directory a repo of another project, or the fallback is unseen.
  `tmux display-popup -E` run from a `run-shell -b` script returns when the popup closes (probed on 3.8: the line after it ran 2 ms after the program's end), so what must come after the program, a recount, goes after the call, in the script that opened the popup. A second `display-popup` on a client that has one opens nothing and returns 0 at once, so a choice made in one popup that opens another (Alt+r's chooser, key 9: the review) leaves a word in a file, and the call that opened the first starts the next when that returns. A popup's environment is the server's own plus the global one (`set-environment -g`): a program that must not see `CLAUDECODE` is started with `env -u CLAUDECODE`, and a test sets it on the server to see that it works (`test/tabrail-gate-test-review`, which also wires the git hook's three pairs there). `-d` is a format (a `#` in a path is doubled), and several words after the options are the program's own argv, so a path with a space or a quote needs no quoting. A `run-shell` asked through the hub (an agents panel key) has the hub's control client for `#{client_name}`, which has no screen (`client_control_mode` 1): pass `#{window_id}` and have the script take the terminal that shows it (`tabrail-name`'s `list-clients` filter). A test that starts a program of the user's through a popup puts a fake first on the *server's* PATH (a distribution's lazygit sits in `/usr/bin` beside bash and tmux, so no PATH can be trimmed of it: a case with no lazygit gives the script a PATH of one folder that holds a link to tmux) and stops unless `command -v` through `run-shell` finds the fake.
- The tab-walking keys (`tabrail-keys.tmux`: root `M-Up`, `M-Down`, `M-Left`, `M-Right`, and the key table `sidenav`, entered by
  `switch-client -T sidenav`, Ctrl+Space `s` in vmConfig's menu) run `tabrail-nav`, whose order (`tabrail-nav.awk`) is what the sidebar
  draws (`src/draw.rs`, `draw/tree.rs`, `groups.rs`): a change to which groups or tabs show, their order or the fold must change the
  awk too, and `test/tabrail-nav-test` compares the walk with the sidebar's rows. A key that hands `#{window_id}` to a helper that then
  moves the current window is no `run-shell -b`: keys that come fast (a held key, two in one `send-keys`) each read the window before
  the last move happened, and a move is lost (Alt+0 is no `-b` either). A message of `display-message` shows on the client's last line
  for its delay and is no entry of `show-messages` (that lists the commands): read it with `o capture-pane -p -t o | tail -1` at once.
  A sidebar whose tab is not shown draws nothing, so `capture-pane` of another tab's sidebar is blank: read the current tab's
  (`side main:`). awk: a counter read as a subscript before it is set (`name[ng] = …` with `ng` unset) is the empty string, not 0:
  set it in BEGIN.
- tmux-resurrect brings a pane back as a plain shell, with its saved title, which the shell's prompt (Fedora's
  `PROMPT_COMMAND`) overwrites at once, and none of its options or its window's: nothing in a restored pane says
  it was a dashboard panel. `tabrail-dash` keeps a file of session name, window index and pane index (windows and
  panes keep theirs), as `tabrail-groups-keep` does for groups, and never goes by the window's name, which any
  tab in a folder called `dashboard` has too (`automatic-rename-format` is the folder).
- tmux-resurrect saves the first *child* of a pane's process, and restores a pane from the `@resurrect-processes`
  entry that matches that child's command line. A pane whose program is its only process (a todo corner, whose
  `tabrail-corner run` execs into the binary) is saved with no command and comes back as a bare shell that no
  entry can reach: check what a save recorded (`tmux_resurrect_*.txt`, the last field of a `pane` line) before
  trusting an entry. Same for the tests' `kill-server`: it returns before the server has gone, so a test started
  at once on the same socket name met "server exited unexpectedly" (`tabrail-test-lib`'s cleanup waits now).
- tmux-continuum restores after a reboot only if it finds no other process of the user whose command starts with `tmux`
  (`ps -u UID -o "command pid" | grep '^tmux' | grep -v '^tmux source'`, the server's own line left out, more than one left:
  skipped; the user's own attach client is one, and with the hub's `tmux -C attach-session` client the 21 saved tabs came back as
  1, issue #96). Any long-lived tmux client of ours gets another `argv[0]` (`CommandExt::arg0`: the hub's is `tabrail-hub-tmux`);
  tmux then names the process after it (`comm` is `tabrail-hub-tmu`, `/proc/PID/exe` still tmux), so find such a client by
  `-f attach-session` or by its parent pid, never by `^tmux` or `pgrep -x tmux`. Test continuum's count only through a `ps`
  filtered to the throwaway server's processes (their environment names the test's `TMUX_TMPDIR`): the raw pipeline sees the
  user's live tmux too (`tabrail-hub-continuum-test`). Only a long-lived client is hidden: a short `tmux` call of a script still shows
  in a `ps` while it runs. Continuum's `another_tmux_server_running` (a late reload) compares the same count with `tmux list-clients`,
  which counts control clients, so the rename can hide a second server there; nothing of ours uses it.
- `tabrail` is the sidebar only when run with no argument (`src/args.rs` `classify`, the first thing `main` does; `usage: tabrail
  [--version|--help]` and the panel modes): `--version`, `--help` and an unknown argument exit before anything touches tmux, and a sidebar that finds another pane of its window marked `@sidebar`
  (the same `tmux display` that reads its ids) exits 2 without setting anything. Never refuse by `pane_start_command`: a restored
  sidebar is the foreground job of a shell that resurrect typed into, so it has none, like a work pane. A pane marked `@sidebar` is
  respawned as a sidebar by `tabrail-tmux restart` (its shell dies): a test of a flag typed into a work pane must check `@sidebar` and
  that `restart` leaves the shell (`tabrail-args-test`).
- A pane that reports progress (`tabrail-progress`, `@progress`) is hidden, never unset, by the sidebar when its program ends: the pane's command is a shell again for over 3 s
  (10 for an error), or nothing was reported for 5 min, or the stamp is over 60 s ahead (`src/progress.rs`). Only a writer unsets the option, so a report left by a script that died
  shows again when a non-shell starts in the pane within the 5 minutes: `run` unsets a failure itself after 10 s. tmux's `pane_current_command` is the name of the process leading
  the foreground group, so a bash script is `bash`, a shell, and its report ends after 3 s: `run` re-execs itself under its command's own name (this script's, for a shell, or a
  name that starts with `-`: a basename of `rbash` or `-x` changes how bash acts) and stamps the report every minute (`TABRAIL_PROGRESS_BEAT`, 1 to 299). `$TMUX_PANE` without `$TMUX`
  names a pane of the default server: the helper takes no implicit pane then. A row is composed from `progress::mark` in `row.rs`, never inside `status::status`, which the agents
  panel calls too; a tab with no progress adds not a byte (the pinned rows in `row/tests.rs`), and `dash` is in progress.rs's own list of shells, not in `name::shell`, whose list
  makes the program mark. The sidebar draws with autowrap ON: every row ends with `\e[K` (`draw.rs`), which with `?7l` would erase the last column of a full row (tried: the glyph's
  cell vanished), so a row measured too short by `chars().count()` (wide characters) spills; nothing here fixes that. A test that wants a report to stay keeps a non-shell in the
  foreground (`sleep 600`) and reports with `--pane`; the age rules need `now`, so they are `cargo test`s; a stand-in `tmux` for a test goes in a folder of its own: the lib's `$T/stub`
  is first on PATH for the whole test.
- A tab is one row per window, a split tab too (`model::tabs`): the fields, name, program and progress are the active content pane's, and the row adds
  `panes` (content panes: not `@sidebar`, `@reader`, `@reader_slot`, `@corner`; a dashboard counts its panels but its pinned row draws no mark) and
  `claude_any` (some content pane runs `claude`: `status.rs` and `agents/rows.rs` read it where they read the active pane's command before, and
  `tabrail-jump`'s awk (`cl[$2]`) re-derives the same rule: change both together, `tabrail-jump-test`, `tabrail-split-test` and `tabrail-jump-pane-test` (the pane a jump gives the keyboard to: `Tab::jump_pane`) compare them;
  `Tab::record_pane()` (model/tab.rs) is the pane whose session record corrects the state: the only one that runs claude, the winner of two or more (the pane
  `@claude_multi` names when it is one of the window's claude panes: the window's `@claude*` are its pane's, a record is judged against them; a flag that
  names none gives none, a record of the other Claude would correct the wrong state), the active pane's with no claude, and `Tab::jump_pane()` the pane a jump
  gives the keyboard to, the same winner else the first claude pane, none for a tab of one pane (`tabrail-jump`'s awk re-derives it, the agents panel's Enter
  and click send `select-pane` behind `select-window`, one command a reply); `record::attach` is the one lookup, frame.rs and agents.rs call it). The mark
  `▥N` (`▥+` from ten) is dimmed after the name, in `row.rs`'s width rules after the progress glyph and percent and before the program, only where the
  name keeps 8 characters; a one-pane tab is byte for byte as before. `tabs()` counts in a map of its own: the Tab is replaced when the active pane's
  line comes after another pane's, so a count kept on it would be lost. A test that wants a Claude pane's `pane_current_command` to read `claude` uses
  `exec -a claude sleep 1d` (a script named `claude` reads `bash`). The hook (vmConfig's `tmux-claude-state`) gives each Claude its own state in
  pane options `@pclaude*` and the window's `@claude*` the most urgent pane's (`tmux-claude-state-winner.conf`, sourced in the hook's one tmux call; the flag
  `@claude_multi` is the winner's pane id while two Claudes run). Never write `@claude*` on a pane: a pane's own option shadows the window's in `list-panes`,
  `list-windows`, `display` and the tree, so the active Claude's state would replace the winner's, and a pane inherits the window's, so a loop over panes
  reads a shell's `@claude` as the window's. `if -F` takes a value that starts with `0` (`0s`) for false: ask `#{!=:VALUE,}`. Claude's state in a split tab
  comes before the active pane's own timer, except `idle` (`status::row_status`: an idle Claude in a pane that is not active gives way to the shell's `⏱`,
  `✗` or `✓`; `status::status`, which the agents panel calls, keeps it), Alt+0 with the tab shown does nothing (it never moves the keyboard of the tab you are in), and a pane is counted from the moment tmux creates it:
  the sidebar, slot and corner of a new tab are marked by a later call, so a new tab can show `▥2` for a tick. While the sidebar holds the keyboard no
  content pane is active and `tabs()` keeps the first one's line.
- `tabrail-panes ACTION WINDOW PANE [CLIENT]` splits, closes and moves between a tab's work panes (`tabrail-panes.awk` decides from one `list-panes`; the key table
  `panes` in `tabrail-panes.tmux`, entered by `switch-client -T panes` from vmConfig's Ctrl+Space `p`, no root key): only `split-window` (no `-f`), `kill-pane` and
  `select-pane`, never `resize-pane`, `select-layout`, `move-pane` or `swap-pane` (the `resize-pane -x` pitfall above), so the sidebar, the reader
  bar or slot, `@sidebar_width` and every other tab stay as they were: `tabrail-panes-test` compares them with `window_layout` and the panes' sizes. A close selects
  the pane before the dead one first (else tmux hands the keyboard to the pane that had it last, `tabrail-panes-test` pins which one), a move picks the nearest pane that
  shares rows or columns by geometry (as the dashboard's `tabrail-dash-go` does: tmux's own `select-pane -L` can land in the sidebar, and undoing that is two focus changes),
  the pane id in a command is checked as `%N`. An apostrophe in a comment of `tabrail-jump`'s inline awk program is the trap above (`tabrail-panes.awk` is a file, run with `-f`). `tabrail.tmux` is over 100 lines:
  one `source-file` line more, nothing else. Menu letters are plain (no Shift, no AltGr on the Swiss layout): `v b k p` are the panes' (named in
  vmConfig's menu file while it has them, and in `tabrail-menu-items` once the menu is tabrail's: see the menu's bullet in Conventions).
- The hub reads the panes' output (`src/hub/out.rs`, `watch.rs`, `watch/waits.rs`, `pane.rs`, `osc.rs`, `flood.rs`): its tmux client no longer asks for `no-output`, which wins over
  `refresh-client -A '%N:on'` on tmux 3.8 (probed: accepted, nothing arrives). `%output %N DATA` carries a pane's bytes raw above 0x7f, so read the pipe as bytes
  (`read_until`), never `lines()`, whose first non-UTF-8 line would end the reader and with it the hub; an unquoted `%N` in a control command is a parse error
  (`'%12'`: quote every pane id). The reader scans a line where it reads it: never queue, forward or write `%output`. tmux queues a control client's notifications and replies *behind*
  the output it holds for it, so a flooding pane (`yes`; about 13 MB/s reaches the hub, 100+ MB/s is produced) delays every sidebar's redraw by seconds for as long as it runs: `flood.rs` (it counts the escaped bytes tmux sends) pauses a pane that sends over 1 MiB/s for two seconds (`refresh-client -A '%N:pause'`, never `off`: tmux stops reading a pane every client has turned off, so with no terminal attached the program blocks on its write, probed on 3.8; a paused pane is read on, and `on` does not lift a pause), and `watch.rs` continues it when `window_activity` of its window
  is over a second old (`if -F -t '%N' '#{e|<:#{window_activity},T}' "refresh-client -A '%N:continue'"` with T a second ago, computed by the hub) or when the pane's wait is up (60 s, doubled up to 5 min for a pane that is flooding again within 10 s of that, `pane.rs`; a fallback counts for the first flood after it only; `TABRAIL_FLOOD_WAIT`, 2 to 60 s, shortens the first wait for a test). The window's activity is the window's: a window that keeps writing after a flood keeps the pane paused until the wait is up, and in the shown tab a sidebar row that counts seconds (a Claude or a command in its first minute) is such writing; continuing a flooding pane
  at once costs the sidebars a stall each time. A test that checks the pane is read again must not write to its tty while it waits: that is output, and keeps its window busy. A pane running `claude` is scanned and left alone
  (the `if` that sets or unsets the option asks `pane_current_command`). No budget over several panes, `pause-after` untried, no `%extended-output` handled (flow control is never on).
  An `if` in control mode is answered twice when its condition holds (once for the `if`, once for the command it runs): the hub's own commands (`State::own`) are
  followed by `display-message -p tabrail-sync`, and every reply up to that marker's is the hub's, so no sidebar's reply is taken for one. The control client process
  itself does no work (tmux passes its stdin and stdout descriptors to the server, which writes the output into the hub's pipe): its CPU in a `ps` is zero, the cost
  is the server's and the hub's. `tabrail-osc-test` writes a program's output to its pane's tty (what the program's own output is to tmux).
- A restored Claude tab resumes its conversation through `tabrail-claude-keep save` (the post-save hook: `SESSION:WINDOW.PANE`, tab, id per pane
  with an interactive record whose process runs under the pane's shell; none while `@tabrail_restore` names a live restore), `tabrail-claude-keep load`
  (the `pre-restore-pane-processes` hook: the pane option `@resume_claude` per line of the file, while every pane exists and the indices are exact: a
  sidebar that `tabrail-tmux ensure` splits in before a slow shell reads its typed line moves the pane indices, and a lookup by name then at best
  loses the id, with two Claude panes in a tab swaps them) and `tabrail-claude-resume CMD...` (typed by resurrect: vmConfig's entry is
  `withproxy ~/Dev/tabrail/tabrail-claude-resume claude`, `withproxy` first because it is a zsh function no script can call). The helper **execs** Claude, `--resume ID` if `$CLAUDE_CONFIG_DIR/projects/*/ID.jsonl`
  exists (the one assumption about Claude's files: existence only, a transcript is never opened; if Claude moves them every id reads as gone and
  the tabs get `--continue`, silently), else `--continue`. Never keep the helper as Claude's parent (a fallback on the exit status needs one): Claude's
  Ctrl+Z is a self-targeted SIGTSTP, so a parent that does not see the stop leaves the pane hung (zsh tracks the parent's pid only), the parent
  makes tmux's `pane_current_command` (what `src/model.rs` reads for the `✳` and Claude's topic as the tab's name) `bash`, and the next save
  records the helper, not `claude`. A test stand-in for `claude` is `exec -a "claude${*:+ $*}" cat` (a process whose `ps` args begin with `claude`;
  tmux cuts argv[0] at the first space) that also writes the transcript, `withproxy` an exported bash function (never an executable on PATH), the
  server's `default-command 'bash --norc --noprofile'` (her shells carry the real `withproxy` and hooks); a restored sidebar draws only while a client
  shows its session, so read rows after `switch-client` (the restore leaves the outer client on the extra `boot` session). A test helper named `id`
  shadows `id -u` in `test/tabrail-test-lib`'s `sock()`.
- A process backgrounded from a helper inherits its caller's `flock` file descriptors and holds those
  locks as long as it lives (`tabrail-tmux ensure`'s fd 9): close them (`9>&-`) when detaching, and
  close a lock fd of your own again when the work is done, or the next caller waits for the timeout.
- `resize-pane -x` on a pane that is as wide as its whole split (a dashboard panel whose row mate is closed spans the page)
  goes up to the next horizontal split and resizes the sidebar's: grow such a pane with `-y` alone, and `-y` likewise where the
  other row is closed (`fill` in `tabrail-dash-grow`: a row mate for `-x`, a panel in the other row for `-y`). And `resize-pane -x 999 -y 999` is
  how a pane takes all the room its siblings leave (they keep one cell), `window_layout` before and after being the exact
  check that a layout came back. `select-layout` with a saved string resizes the *window* to the string's size: scale
  sizes by hand when the window may have changed.
  A bottom row of two (connections, backup) is set from the right: `resize-pane -x` on the last pane moves the border to its left and on the first the border
  to its right, so backup's width (`tabrail-dash-grow`'s `shrink`) leaves connections what is left, and a lone panel gets the `-x` that cannot climb.
- A key reader that waits for whole escape sequences (`input/keys.rs`) never reads a lone Esc unless a timeout turns
  an ESC that nothing follows into the key (`input/pump.rs`, 50 ms): the old "clear it on the next read" kept the Esc
  unseen for ever. tmux itself holds an Esc `escape-time` (500 ms by default) before it sends it to a pane.
- The dashboard's panes are split before its window has a sidebar (`toggle` makes the window, then the sidebar's full-window
  `split-window -hbf` comes), and tmux scales every pane beside it by the ratio: a panel sized by a percent of the window
  that is not there yet comes out smaller (backup's width came out a column off). `size` in `tabrail-dash-build` sizes it for the page
  it will have, the way the reader bar's rows are allowed for.
- A command a panel's key runs (`src/ctl/job.rs`: `setsid -w timeout -k 1 LIMIT PROGRAM ARGS…`, stdout and stderr one pipe, stdin
  `/dev/null`) is never one shell string and never killed by a drop: the page hidden or the panel gone leaves it to `timeout`, and
  `timeout` signals its own process group only, so what the command detached (`setsid -f`, every fd redirected) outlives the limit.
  A detached process that keeps the pipe open stops `read_to_end` for good, so the job answers with the exit code and what it
  has read 300 ms after the exit, and the reader thread reads on after the job is dropped (a closed pipe is SIGPIPE at the
  command's next write). A key reaches the panel as `Key::Char` (any printable ASCII but `j` and `k`), a question open takes
  every key (`ctl/ask.rs`) and Esc is turned into a `Char` before `grown::leave` strips it where it is not the page's
  (`Ctl::esc`, from `Select::leave`). A hidden page keeps its running command (one at a time) and drops its end, and the keys
  that came in while it was hidden (`Wake::Again`, conn.rs); the command ending makes the panel scan at once (`Ctl::ended`).
- The dashboard's arrow keys are read by the panels, never bound: a bare arrow in the root table would take it from every
  program in every pane. `input/keys.rs` has `Up` and `Down` for `k`, `j` and the wheel (they stay in the panel) and `ArrowUp`,
  `ArrowDown`, `Left` and `Right` for the arrows (`input/go.rs` turns an arrow with a row to step to into `Up` or `Down` and
  the others into a request); a panel asks tmux by `run-shell -b … tabrail-dash go '#{pane_id}' left|right|up|down`
  (`tabrail-dash-go`, under the dashboard's flock), which finds the neighbour by geometry among the panes with a
  `@dash_panel` (a border is one cell: `pane_left == left + width + 1`, the most cells shared wins), as a plain
  `select-pane -L` lands in the sidebar. The move runs a tmux command later: a key sent in the same `send-keys` behind it
  still reaches the old panel, so a test sends a move and its next key apart.
- A press into a dashboard panel (`MouseDown1Pane`: `select-pane`, whose `window-pane-changed` hook sends the panel ESC [ I, then
  `send-keys -M`) and the panel's focus-in come in either order, and a read may split them or the panel's turn take them in
  two: a panel that acts on a second press (the CI panel opens a run) must not count the one that gave it the keyboard, and
  must count a fast second click. `control/focus.rs` marks the press (`Click.with_in`) by the order the two *arrived* in,
  never by when the panel gets to them (a time window from the focus-in ate a fast second click and let a slow turn open the
  run), and a loop that waits on a timer looks at `t.clicks` as well as `t.keys` before it waits. `grown::leave` strips every Esc from a
  panel's keys, grown or not: a panel with a use for Esc turns it into a `Key::Char` first where it is not the page's
  (`Select::esc`, the CI panel's open run), as the connections panel's question does (`Ctl::esc`) and the backup panel's page of items (`open::esc`: only where the panel is not grown, `←` goes back in both), so a grown panel's Esc is
  always the page's. The tmux bindings that send a press to a dashboard panel (`MouseDown1Pane`, `SecondClick1Pane`, `TripleClick1Pane`) name no panel apart: a stand-in
  without mouse mode never sees one, so its log proves nothing, the binding's own text does (`list-keys`). The open CI run's legend (`src/ci/open/legend.rs`, one dim row above the URL row from a panel of five rows, `←` and never `Esc`) names `c` and `r` exactly where `select/act/plan.rs` runs them (a test loops state, command and URL over both: `select/act/plan/tests.rs`) and `l` where a command is set; the one body height for the legend and the scroll bounds is `open::body` (`turn.rs`).
