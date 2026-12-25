### DW-1: Row width is measured in chars, so a double-width character (emoji or CJK in a tab name, group icon or group name) makes a row wider than the pane.
origin: spec-deferred 935f8e567796
location: src/draw.rs:27-30, src/draw.rs:76-78
source_spec: `1-tighter-rows-without-numbers.md`
severity: low
reason: draw.rs fit() and the tab row's room/rest math use chars().count(); a 2-column character overflows the 26-column pane and wraps into the next row, and diff-only redraw can leave it corrupted. Predates this story.
status: open

### DW-2: The README example is simplified against real output: no leading blank line, no blank line after each group, no folded-group row, clock indented 12 instead of centred in 26 columns.
origin: spec-deferred 47a2fe0887f9
location: README.md:6-14
source_spec: `1-tighter-rows-without-numbers.md`
severity: low
reason: draw.rs:56 and :83 push blank lines and {clock:^width$} centres the clock at columns 5-21; the README block shows neither. The simplification predates this story, which only moved the columns and kept the clock line as the spec asked.
status: open

### DW-3: No automated test pins the sidebar layout; only the throwaway-tmux capture-pane harness checks it, and it does not run on later builds.
origin: spec-deferred c6fb5efd834d
location: src/draw.rs:54-89
source_spec: `1-tighter-rows-without-numbers.md`
severity: low
reason: The repo has no #[test] or tests/ dir; cargo test runs 0 tests. Restoring the index in draw.rs:77 still builds and passes. A std-only src/draw_test.rs (via #[cfg(test)] #[path]) calling draw::screen and stripping ANSI would pin it; it would be the repo's first test, a convention call for the owner.
status: open

### DW-4: When content overflows the pane, rows is not truncated with lines, so the clock line maps to a hidden tab or group row for clicks and right-click menus.
origin: spec-deferred 23deaa3ab39d
location: src/draw.rs:86-87
source_spec: `1-tighter-rows-without-numbers.md`
severity: low
reason: draw.rs:86-87 resizes lines to height-1 and pushes the clock but leaves rows as built, so rows.get(height) (main.rs:61, :75) returns the first hidden row's entry. A rows.truncate(height) would fix it. Predates this story; the test pane (30 rows, 11 content lines) never overflows.
status: open

### DW-5: No automated test pins tab naming (`name::bare`, `ssh::label`); only a scratch `rustc --test` crate checks it, and it does not run on later builds.
origin: bmad-build review, loop 1
location: src/name.rs, src/ssh.rs
source_spec: `2-readable-command-and-ssh-names.md`
severity: low
reason: cargo test runs 0 tests; reverting `bare(title)` to `title` in name.rs, breaking the `-vp 2222` bundle rule or the IPv4 check in ssh.rs all still build and pass. Same owner call as DW-3; when decided, the scratch crate's cases (I/O matrix plus captured vim/nvim titles) fit a std-only src/name_test.rs via #[cfg(test)] #[path].
status: open

### DW-6: The status column still follows a stale `@claude` when ssh runs in a tab whose Claude crashed or is suspended, so the row shows Claude's state instead of the `⏱` timer.
origin: bmad-build review, loop 1
location: src/model.rs:70-82
source_spec: `2-readable-command-and-ssh-names.md`
severity: low
reason: `model::status` returns on any non-empty f[7] (@claude) before the running-command timer. Story 2 made the name prefer foreground ssh over @claude, not the status. @claude is unset on SessionEnd (vmConfig/tmux-claude-state:16), so it is stale only after a crash or with Claude suspended. Predates this story.
status: resolved
resolution: spec-tab-program CAP-4, `model::status` reads @claude only while pane_current_command is claude

### DW-7: A local vim or nvim tab shows its raw title (`nginx.conf (/etc/nginx) - VIM`), while over ssh the same title reads `vim nginx.conf`; a local `a=b.txt (/etc) - VIM` even reads `(/etc) - VIM` because `bare` takes `a=b.txt` for an assignment.
origin: bmad-build review, loop 2
location: src/name.rs:37-38, src/ssh.rs (editor)
source_spec: `2-readable-command-and-ssh-names.md`
severity: low
reason: The running-command branch shows `bare(title)` and has no editor parse; story 2 scoped `vim file` naming to ssh tabs. Trying `ssh::editor(title)` before `bare(title)` there would give one name per app everywhere and settle the local half of R22.
status: open

### DW-8: No automated test pins the menu item strings (`menu::for_row`): the namer quoting, `%NN` written `pNN` for `tabrail-act new-group`, and the `{{`/`\` escapes.
origin: bmad-build review, loop 1
location: src/menu.rs
source_spec: `1-name-field-where-esc-cancels.md`
severity: low
reason: cargo test runs 0 tests; only a scratch throwaway-tmux harness checks the naming items. `for_row` is pure, so a std-only #[cfg(test)] in menu.rs could assert the three namer items. Same owner call as DW-3/DW-5.
status: open

### DW-9: AGENTS.md's tmux pitfalls miss two lessons from naming-escape: tmux defaults `status-keys` to vi when EDITOR or VISUAL contains `vi` (Esc then does not cancel `command-prompt` or `confirm-before`), and `display-popup` takes argv, so pass values as arguments (bash `printf %q` gives `$'…'` under a C locale).
origin: bmad-build review, loop 1
location: AGENTS.md
source_spec: `1-name-field-where-esc-cancels.md`
severity: low
reason: Both cost a planning round in this story; editing agent-context files is the owner's call.
status: open

### DW-10: No automated test pins this story's rules: the live-Claude gate (`model::status`, `Facts.claude`), `program::mark` and the row's drop, cut and trim math; only a scratch `rustc --test` crate checks them.
origin: bmad-build review, loops 1-3
location: src/model.rs, src/program.rs, src/draw.rs
source_spec: `spec-tab-program.md`
severity: low
reason: cargo test runs 0 tests; mutants (ungated `@claude`, `shell(name)`, no basename, no `least` check, no `trim_end`, `min(7)`) all build and pass. Same owner call as DW-3/DW-5/DW-8. When decided, the scratch cases fit a std-only src/rows_test.rs via #[cfg(test)] #[path] feeding `model::tabs` FIELDS lines into `draw::screen` at width 26: the I/O matrix of spec-tab-program.md plus `./target/release/x` -> `· x`, a cut at a space (`lde@app01 · ssh ⏱ 1h6m`), `deploy`+`terraform` showing at `⏱ 9s`, dropped at `⏱ 10s`, back at `⏱ 1m`, and every row exactly 26 wide with ` ❯ ` plus min(8) name characters.
status: open

### DW-11: AGENTS.md's tmux pitfalls miss how `pane_current_command` is made: the argv0 of the foreground process group's leader, basenamed only when absolute.
origin: bmad-build review, loop 2
location: AGENTS.md
source_spec: `spec-tab-program.md`
severity: low
reason: Cost two review findings: `sudo vim` reports `sudo`, npm retitles itself so `npm run build` reports `npm` (not `node`), and `./target/release/x` stays whole. Editing agent-context files is the owner's call.
status: open

### DW-12: A program suspended with Ctrl-Z shows `✗ 148` in the fail colour, now a suspended Claude too.
origin: bmad-build review, loop 3
location: src/model.rs (status), ~/Dev/vmConfig/tmux.zsh
source_spec: `spec-tab-program.md`
severity: low
reason: zsh reports 148 after a suspend and tmux.zsh sends it as the OSC 133 exit status, so `status` takes the fail arm. Before spec-tab-program a stale `@claude` masked it for Claude; vim and others already showed it. Treating 148 as no failure would fix it.
status: open

### DW-13: SPEC.md and stories.yaml of spec-sidebar-width disagree with what story 2 built.
origin: bmad-build review, oneshot
location: _bmad-output/specs/spec-sidebar-width/SPEC.md, stories.yaml
source_spec: `specs/spec-sidebar-width/stories/2-one-sidebar-width-set-by-dragging.md`
severity: low
reason: SPEC assumes a keyboard `resize-pane` is undone (story 2 adopts it like a drag); open question 2 is half answered (a layout command restores the width; a layout that moves the sidebar off the left column is left alone); stories.yaml calls `MouseDragEnd1Border` free, but ~/Dev/vmConfig/tmux-mouse.conf binds it after tabrail.tmux. Spec edits go through bmad-spec.
status: open

### DW-14: No automated test pins `width::Width::keep`, a state machine with zoomed, off-column, first-frame, clamp re-baseline, relayout, moved and adopt branches.
origin: bmad-build review, oneshot
location: src/width.rs
source_spec: `specs/spec-sidebar-width/stories/2-one-sidebar-width-set-by-dragging.md`
severity: low
reason: Verified only by hand on throwaway tmux servers. Same owner call as DW-3/DW-5/DW-8/DW-10.
status: open

### DW-15: No automated test pins group drag: fold on release and `reorder` in `drag::left`, and `tabrail-act move-group`'s line move, Default target, symlink write-through and failure cleanup; only a scratch `rustc --test` crate and a scratch bash script check them.
origin: bmad-build review, dispatch
location: src/drag.rs, tabrail-act
source_spec: `implementation-artifacts/spec-group-drag.md`
severity: low
reason: Fold-on-press, a dropped Default guard, swapped `<`/`>` in the awk or a dropped `readlink -f` all build and pass unnoticed. Same owner call as DW-3/DW-5/DW-8/DW-10/DW-14.
status: open

### DW-16: `tabrail-act rename-group` turns a symlinked groups file into a regular file, while `move-group` writes through the link.
origin: bmad-build review, dispatch
location: tabrail-act:45-46
source_spec: `implementation-artifacts/spec-group-drag.md`
severity: low
reason: `rename_group` writes `$CONF.new` and `mv`s it onto `$CONF` unresolved; after a rename, later moves edit the copy, not the link target. Predates spec-group-drag, whose Code Map left it alone.
status: open

### DW-17: A group name containing `'` breaks the fold command, and one containing `|` folds as two names.
origin: bmad-build review, dispatch
location: src/drag.rs `fold`
source_spec: `implementation-artifacts/spec-group-drag.md`
severity: low
reason: `fold` writes raw names into `set -g @sidebar_fold '…'` joined by `|`; moved verbatim from the old press branch. `tabrail-act fold` handles any name.
status: open

### DW-18: The menus' New tab and Fold items pass group names to `sh` unquoted, so a group named `R&D` runs `tabrail-act new R` in the background and then `D …`.
origin: bmad-build review, dispatch
location: src/menu.rs:26, :55
source_spec: `implementation-artifacts/spec-group-drag.md`
severity: low
reason: `run-shell -b '{h} new {group} {pane}'` and `'{h} fold {name}'`; `clean` drops quotes and `$` but not `& | < > ( ) * ?` or backticks, and New group… allows them. Group drag quotes its names since spec-group-drag review R5.
status: open

### DW-19: No automated test pins the right-aligned status: every tab row with a status ends with it in column `width`, padding before it, at any shared width.
origin: bmad-build review, oneshot
location: src/draw.rs (screen, tab row)
source_spec: `implementation-artifacts/spec-status-right.md`
severity: low
reason: Moving `{rest}` back after `{state}` builds and passes; only a throwaway-tmux capture at widths 26 and 34 checked it. Same owner call as DW-3/DW-5/DW-8/DW-10/DW-14/DW-15; DW-10's rows_test.rs could also assert that each status ends at `width`.
status: open

### DW-20: spec-status-right adopts `../spec-tab-rows/row-layout.md` as a companion, which still says "status right after the name" (columns table: `name, space, status`).
origin: bmad-build review, oneshot
location: _bmad-output/specs/spec-status-right/SPEC.md (companions), _bmad-output/specs/spec-tab-rows/row-layout.md
source_spec: `implementation-artifacts/spec-status-right.md`
severity: low
reason: Its own row-layout.md shows the right-aligned rows, so the companion set holds both rules. A line in SPEC.md that CAP-1 supersedes that part (or dropping the companion) settles it; spec edits go through bmad-spec.
status: open

- source_spec: `_bmad-output/implementation-artifacts/spec-agent-journal.md`
  summary: After a tmux-resurrect restore the reader pane may come back unmarked (no `@reader`), as a stray pane under a sidebar, possibly relaunched by the `~claude->withproxy claude --continue` rule, while `follow` starts a second reader (medium, unverified).
  evidence: resurrect saves every pane and the pane's child command but no user pane options; the reader has no shell, so what it saves for it is unknown. Settle with a save and restore on a `-L` test server with `@resurrect-dir` in a scratch folder; likely fix is `start` marking its own pane plus a `"~claude-haiku-5-5->~/Dev/vmConfig/journal-reader/start"` rule ahead of `~claude` in tmux.conf.
- source_spec: `_bmad-output/implementation-artifacts/spec-agent-journal.md`
  summary: AGENTS.md lacks the reader-pane pitfalls (split-window, join-pane and resize-pane unzoom a tab; `#{P:}` guards in FORMAT and hooks) and the harness's outer server should start with `-f /dev/null`.
  evidence: `tmux -L outer new …` as AGENTS.md writes it loads ~/.tmux.conf with resurrect, continuum and a second tabrail; the implementer had to work around it.
- source_spec: `_bmad-output/specs/spec-reader-bar/stories/5-slot-in-every-tab-grow-on-double-click.md`
  summary: AGENTS.md does not list the new pane option `@reader_slot` among the names running sidebars find each other by, nor story 5's tmux pitfalls.
  evidence: AGENTS.md:26-30 lists `@sidebar`, `@reader`, `@reader_big`… but not `@reader_slot`, which src/model.rs, src/width.rs and the bash helpers now use. Pitfalls found in story 5 live only in its Implementation Notes: `swap-pane -d` hands the leaving tab's keyboard to the slot (needs `last-pane`); `DoubleClick1Pane` fires after the second release; a pane in copy mode takes mouse keys from the mode's table before root; resurrect's ps strategy saves only the pane pid's direct children. Agent-context file, so deferred.
- source_spec: `_bmad-output/specs/spec-reader-bar/stories/5-slot-in-every-tab-grow-on-double-click.md`
  summary: Sidebars and the reader pane do not come back through resurrect; a restore leaves a stray shell in each sidebar's cell (and the reader's), and ensure adds new sidebars.
  evidence: medium (unverified by a live restore). The user's save file records sidebars as `:tmux -C attach-session …` (their child process); `~release/tabrail` in @resurrect-processes is a regex on that string and never matches; the reader pane is saved with no command. Pre-existing, found by story 5's restore test; settle with a restore on a -L server that counts every pane per tab.
- source_spec: `_bmad-output/specs/spec-reader-bar/stories/5-slot-in-every-tab-grow-on-double-click.md`
  summary: The reader and ensure locks (/tmp/tabrail-reader-$UID.lock, /tmp/tabrail-$UID.lock) and ensure's restore wait (pgrep restore.sh) are per user, not per tmux server, so test servers and the live one serialize each other.
  evidence: low. While a tabrail-*-test runs, a live `follow` can wait up to 5 s and give up (`flock -w 5 8 || exit 0`), and a live ensure waits during the slot test's restore. Pre-existing; key the locks by `#{pid}` and scope the restore wait to the server.
- source_spec: `_bmad-output/specs/spec-reader-bar/stories/5-slot-in-every-tab-grow-on-double-click.md`
  summary: A double-click on a sidebar row selects the sidebar pane (keyboard moves into it), unlike a single click.
  evidence: low. The DoubleClick1Pane else branch (tmux's default, and vmConfig's tmux-mouse.conf binding) starts with `select-pane -t =`; MouseDown1Pane in tabrail.tmux skips select-pane for `@sidebar`. Pre-existing: tmux's default did the same before story 5.
- source_spec: `_bmad-output/specs/spec-reader-bar/stories/2-tabrail-chat-frontend.md`
  summary: tabrail-chat starts claude in its own process group on the pane's terminal, so a tool that opens /dev/tty (sudo, ssh, git credential prompts) could read keys typed into the bar, and the SIGKILL path leaves claude's tool processes behind.
  evidence: medium (unverified). claude.rs spawns with no process_group/setsid and kills only claude's pid. Whether Claude Code's Bash tool detaches its children from the controlling terminal is not checked; settle with a fake tool that opens /dev/tty under real claude in a -L pane. Possible fix: `CommandExt::process_group(0)` and `kill(-pgid)`, relying on stdin EOF when the pane closes.
- source_spec: `_bmad-output/specs/spec-reader-bar/stories/2-tabrail-chat-frontend.md`
  summary: AGENTS.md does not describe the second binary (tabrail-chat) nor its terminal pitfall.
  evidence: with autowrap off, an erase after a row that fills the width takes the row's last character, so rows are cleared (`ESC[2K`) before they are written (src/chat/main.rs changes). Agent-context file, so deferred.
- source_spec: `_bmad-output/specs/spec-reader-bar/stories/4-journal-reader-on-the-frontend.md`
  summary: tabrail-chat-session-test checks the restart drops `-c` but never `--continue`, the flag journal-reader/start actually passes.
  evidence: low. Narrowing `"--continue" | "-c"` in src/chat/session.rs to `"-c"` passes every tabrail-chat test; the reader would then restart with `--continue --resume <sid>`. Story 4 may not edit tabrail; add `--continue` beside `-c` at tabrail-chat-session-test:9 and its expected args.
- source_spec: `_bmad-output/specs/spec-reader-bar/stories/4-journal-reader-on-the-frontend.md`
  summary: After a resurrect restore the reader's cell comes back running a full `withproxy claude --continue` TUI, because the reader's child `claude -p … --continue` matches `~claude` in @resurrect-processes.
  evidence: medium. With tabrail-chat as the reader, the pane pid is tabrail-chat and its child is `claude -p --input-format stream-json …`, which resurrect's ps strategy saves; `~claude` is a substring match. Before story 4 the reader's own pid was claude, saved with no command. A fix needs both a narrower entry (resurrect's non-`~` match is `^name( |$)`, so tabrail-chat would also start claude by absolute path) and a restore test on a -L server; overlaps the story-5 deferral on sidebars and the reader not restoring.
- source_spec: `_bmad-output/specs/spec-reader-bar/stories/4-journal-reader-on-the-frontend.md`
  summary: journal-reader/start's TUI fallback ends at once with "No conversation found to continue" when the folder has only tabrail-chat (`claude -p`) transcripts.
  evidence: medium. Claude Code's TUI `--continue` skips transcripts written by `claude -p` (checked with one transcript under both labels); `start` passes `--continue` whenever any transcript exists. Today 4 TUI transcripts keep it working; after Claude Code's 30-day cleanup the fallback would end every time and tabrail would restart it every 10 s. Only the fallback is affected (tabrail-chat not built, or outside tmux). Fix: give the TUI `--continue` only for a TUI transcript, or none.
- source_spec: `_bmad-output/specs/spec-reader-bar/stories/6-the-bar-sizes-to-the-chat.md`
  summary: AGENTS.md still calls `@reader_big` "whether it is grown" (it now holds the bar's height in rows) and lacks story 6's cross-process contract and pitfall.
  evidence: tabrail-chat runs `$(tmux show -gv @tabrail_dir)/tabrail-reader size PANE ROWS|up|down`; the reader command unsets TMUX_PANE, so tabrail-chat finds its pane by `#{pane_tty}` against /proc/self/fd/0. Agent-context file, so deferred.
- source_spec: `_bmad-output/specs/spec-performance/stories/1-speed-test-at-5-and-50-tabs.md`
  summary: Test servers take the same `/tmp/tabrail-$UID.lock` and `/tmp/tabrail-reader-$UID.lock` as the user's live tmux, so a test run can make a live `tabrail-reader follow` give up (5 s) and live switches leak into test reader times.
  evidence: medium, pre-existing. The lock paths in tabrail-tmux and tabrail-reader are keyed by UID, not by tmux server; every tabrail-*-test shares them, tabrail-perf-test holds the first for 49 ensures in a row at 50 tabs. Fix: key the locks by the server's socket or pid.
- source_spec: `_bmad-output/specs/spec-performance/stories/1-speed-test-at-5-and-50-tabs.md`
  summary: Story 1's AC 3 and its manual check freeze a sidebar with `kill -STOP`, which tmux undoes, and AGENTS.md lacks that pitfall; the working check (XOFF) is only in the story's Implementation Notes.
  evidence: medium. tmux sends SIGCONT to a pane process that stops (a stopped pane ran again within 50 ms, tmux 3.8). Freezing the sidebar's output works: `t send-keys -t <tab K's sidebar> C-s` before the switch, `C-q` after, gives `max≈10000ms` and `tabs=N: 1 waits timed out` on stderr (the sidebar's `stty -icanon -echo` leaves IXON on). Fix: reword AC 3 and the Verification bullet, add the pitfall to AGENTS.md (agent-context file).
- source_spec: `_bmad-output/specs/spec-performance/stories/1-speed-test-at-5-and-50-tabs.md`
  summary: `tabrail-perf-test` matches the `for t in ./tabrail-*-test` sweep in stories 2-4's verification, adding ~12 min per sweep and a pass that carries no signal (it always exits 0).
  evidence: medium. `2-hidden-sidebars-stay-idle.md:84` runs the glob; SPEC.md:44 asks every `tabrail-*-test` to pass. The name is fixed by story 1's intent; exclude it in those sweeps (e.g. `[[ $t == *perf-test ]] && continue`).
- source_spec: `_bmad-output/specs/spec-performance/stories/2-hidden-sidebars-stay-idle.md`
  summary: `tabrail.tmux:44` (`pane-command-finished`) tests `session_attached`, which counts the sidebars' control clients, so a finished command in the current tab gets no ✓ while no terminal is attached.
  evidence: medium, pre-existing. Story 2 found `session_attached` counts control clients; the condition `#{!:#{&&:#{window_active},#{session_attached}}}` is then false for the current tab even when detached. Fix: count terminals (`#{session_attached}` minus control clients, or a `list-clients` filter).
- source_spec: `_bmad-output/specs/spec-performance/stories/2-hidden-sidebars-stay-idle.md`
  summary: AGENTS.md tmux pitfalls lack story 2's findings: `swap-window` onto the current index sends no `%session-window-changed` and no hook; `session_attached` counts control clients; `%client-session-changed`/`%client-detached` fire for control clients (named `client-<pid>`), command clients send none.
  evidence: low. Verified on tmux 3.8 during story 2; the fix edits an agent-context file.
- source_spec: `_bmad-output/specs/spec-performance/stories/2-hidden-sidebars-stay-idle.md`
  summary: Nothing automated checks that the shown sidebar's `list-panes` lists only tabs' own panes, and `tabrail-perf-test` always exits 0, so the story 2 speed-up can regress silently.
  evidence: medium. Reverting the `-f` filter passes every test (`model::tabs` drops the same rows); a timing threshold would flake on the shared VM. A check could count list-panes rows via a tmux `-v` log or a wrapper.
- source_spec: `_bmad-output/specs/spec-performance/stories/2-hidden-sidebars-stay-idle.md`
  summary: Two story 2 paths have no test: the open-menu mark forgotten when a sidebar is hidden (`main.rs:57`), and notifications kept while an `ask` waits (`control.rs:46`).
  evidence: low. No test sends a right-button event; a deterministic note-during-ask test needs a fake `Tmux` built from a channel instead of `ChildStdin`.
- source_spec: `_bmad-output/specs/spec-performance/stories/4-claude-hook-in-one-tmux-call.md`
  summary: ~/.claude/settings.json calls tmux-claude-state for six events but not PreToolUse, so the writing/running/reading/searching/delegating states never show.
  evidence: jq over settings.json hooks lists SessionStart, UserPromptSubmit, PostToolUse, Notification, Stop, SessionEnd; the hook's header, cost-today.md and the perf test's Pre/Post load assume PreToolUse.
- source_spec: `_bmad-output/specs/spec-group-timer/stories/1-group-timer-from-the-menu.md`
  summary: The timers file's fallback path (`${XDG_STATE_HOME:-$HOME/.local/state}/tabrail/timers`) is worked out twice, in `src/timer.rs` and `tabrail-timer`, and no test runs with `XDG_STATE_HOME` unset to check they agree.
  evidence: low. Every test exports `XDG_STATE_HOME`; a drift (e.g. Rust not treating an empty value as unset) would show a dead timer while the file is written. A check needs a server started with a temp HOME and no XDG_STATE_HOME.
- source_spec: `_bmad-output/specs/spec-group-timer/stories/1-group-timer-from-the-menu.md`
  summary: AGENTS.md does not name the timers state file: Conventions lacks `$XDG_STATE_HOME/tabrail/timers` (+ `timers.lock`, `tabrail-timer` its only writer), and Building and testing does not say a hand-run `tmux -L test` server needs `XDG_STATE_HOME` on a temp dir.
  evidence: medium. Timer state is per user, not per server: a test server's menu or rename-group writes the user's real timers. `tabrail-test-lib` now sets it for the scripted tests; manual test servers still do not. Agent-context file, so deferred.
- source_spec: `_bmad-output/specs/spec-group-timer/stories/1-group-timer-from-the-menu.md`
  summary: rename-group with an unwritable groups.conf is untested: the timer must stay under OLD (the `&&` after the `mv`).
  evidence: low. Putting the call back before the awk or `;` instead of `&&` passes every test; a check needs `chmod a-w` on the groups folder around the call.
- source_spec: `_bmad-output/specs/spec-nested-groups/stories/1-show-nested-groups.md`
  summary: `tabrail-groups rename-group` sets the tabs' `@group` and `@sidebar_fold` to NEW even when the groups-file write failed, so those tabs vanish from every sidebar (draw.rs draws only groups in the file).
  evidence: medium. The loops run after `fi`, outside the success branch, as they did after `> $CONF.new && mv` before; a read-only folder of the real groups file triggers it. Fix: move them and `refresh` into the `then` branch.
- source_spec: `_bmad-output/specs/spec-nested-groups/stories/2-longest-folder-wins.md`
  summary: `tabrail-tmux ensure` (after-new-window, `run-shell -b`) can overwrite the `@group` that `tabrail-act new` sets right after `new-window`, if it reads the empty option first; a folderless subgroup's tab then lands in its parent (before nesting: Default).
  evidence: low. Needs ensure's read to precede tabrail-act's `set -w`, which pgrep and flock make rare; `tmux set -wo` in ensure (2>/dev/null) would let an @group already set win.
- source_spec: `_bmad-output/specs/spec-nested-groups/stories/2-longest-folder-wins.md`
  summary: A groups-file folder written with a trailing slash (`~/src/web/`) never matches in `tabrail-tmux group()`; `/` matches only itself.
  evidence: low. `[[ /a/b/c == "/a/b/"/* ]]` is false and pane_current_path has no trailing slash; same before longest-match. Fix: `dir=${dir%/}`, keeping `/`.
- source_spec: `_bmad-output/specs/spec-nested-groups/stories/2-longest-folder-wins.md`
  summary: `tabrail-tmux group()` ignores the groups file's last line when it has no trailing newline (`while read` drops it).
  evidence: low. src/groups.rs reads it, so the group shows but takes no tabs by folder; same before. Fix: `|| [[ -n $name ]]` on the loop.
- source_spec: `_bmad-output/specs/spec-nested-groups/stories/3-create-subgroups.md`
  summary: New subgroup… or `+` on a folded group (and New tab on a folded group) opens a tab the sidebar hides under the fold; nothing unfolds the parent chain.
  evidence: medium. `tabrail-act new` never touches `@sidebar_fold` and draw.rs skips a folded subtree; New tab in a folded group behaved so before nesting. Fix: drop the group and its ancestors from `@sidebar_fold` in `new`.
- source_spec: `_bmad-output/specs/spec-nested-groups/stories/3-create-subgroups.md`
  summary: drag.rs's timer-toggle and fold arms act on the pressed group even when a redraw put another group on the release row; only the new `+` arm checks `same(&src)`.
  evidence: low. Needs a redraw between press and release that shifts rows; `drag/tests` pins folding the pressed group there. Fix: `&& same(&src)` on both arms, deciding that a shifted release does nothing.
- source_spec: `_bmad-output/specs/spec-nested-groups/stories/3-create-subgroups.md`
  summary: New group… and New subgroup… accept a name starting with `#` (written as a comment line: tab orphaned, each retry adds one) or with characters `clean()` drops (a group with no timer, Colour…, `+`).
  evidence: low. `new_group` only turns spaces into `-`; the top-level path behaved so before. Fix: refuse a leading `#`, trim, and refuse or clean `clean()`'s characters in `new_group`.
- source_spec: `_bmad-output/specs/spec-nested-groups/stories/3-create-subgroups.md`
  summary: The `+` popup's terminal choice (non-control client on the tab's window, last active first) is untested with two terminals on one window; equal `client_activity` seconds tie.
  evidence: low. `tabrail-subgroup-test` attaches one client per window, so `sort -rn | head -1` vs `head -1` both pass; preferring `#{m:*focused*,#{client_flags}}` would break the tie.
- source_spec: `_bmad-output/specs/spec-nested-groups/stories/4-drag-groups-with-their-tree.md`
  summary: A group moved up lands between ONTO and the comment or blank lines right above ONTO, and a comment right above SRC stays behind; blank separators between top-level trees shift.
  evidence: low. `at = b - 1` in tabrail-groups-move; the single-line move-group before nesting inserted at the same place. Fix: treat the run of comment and blank lines directly above a group line as part of it, for ONTO and SRC.
- source_spec: `_bmad-output/specs/spec-nested-groups/stories/4-drag-groups-with-their-tree.md`
  summary: Nesting a group into a folded group (matrix row Folded) makes it vanish into the fold; nothing unfolds the new parent.
  evidence: low. Same cause as the story-3 entry for New subgroup… on a folded group: nothing removes the target and its ancestors from `@sidebar_fold`.
- source_spec: `_bmad-output/specs/spec-drag-drop-tree/stories/1-tree-guides-in-the-parents-colour.md`
  summary: README's example block draws no blank line between top-level trees (Website's tree and Infra), while the sidebar does.
  evidence: low. Pre-existing: the block lacked it before the tree-guides story; README.md lines 7-16.
- source_spec: `_bmad-output/specs/spec-drag-drop-tree/stories/2-drag-a-tab-with-a-ghost.md`
  summary: A tab dropped into a group whose name clean() changes gets @group set to the cleaned name, a group that does not exist.
  evidence: low. Pre-existing: the old drop_on wrote `clean(&group)` the same way; drag/tab.rs keeps it.
- source_spec: `_bmad-output/specs/spec-drag-drop-tree/stories/2-drag-a-tab-with-a-ghost.md`
  summary: AGENTS.md lacks the tmux 3.8 drag pitfalls (a drag's moves over another pane reach no binding, only over a border, the status line and the release's pane, MouseDrag1Border resizes a drag started inside a pane, no MouseDrag1Status default, `set` of a user option sends no notification, an unbound mouse key still reaches the pane under it, no modified mouse key is bound so an S-/M-/C- press or release runs nothing, the second and third press fire SecondClick1/TripleClick1 in place of MouseDown1 and every release still fires MouseUp1) and `@sidebar_drag`'s values.
  evidence: low. Learned and probed while building story 2; fix edits agent context.
- source_spec: `_bmad-output/specs/spec-drag-drop-tree/stories/2-drag-a-tab-with-a-ghost.md`
  summary: turn.rs's ordering (release on the frame last drawn, the motion fast path, ending on out or hidden) has no unit test; a pure step function would make it testable.
  evidence: low. Only tabrail-tab-drag-test covers it, and a note batched with a release cannot be staged from the shell.
- source_spec: `_bmad-output/specs/spec-drag-drop-tree/stories/2-drag-a-tab-with-a-ghost.md`
  summary: A group header dragged off its row and back still folds, toggles its timer or opens the + field on release.
  evidence: low. Pre-existing `from == click.row` in drag.rs; story 3 (group ghost, CAP-5 for groups) should end it with `at.is_none()`.
- source_spec: `_bmad-output/specs/spec-drag-drop-tree/stories/2-drag-a-tab-with-a-ghost.md`
  summary: draw::screen resizes `lines` to the pane height but leaves `rows` longer, so a click on a row cut off the bottom can fold a group or drop onto a row that is not on screen.
  evidence: low. Pre-existing in draw.rs; ghost::place guards its own path with `rows[..min(end + 1)]`, turn.rs passes `rows.get(click.row)` ungated.
- source_spec: `_bmad-output/specs/spec-drag-drop-tree/stories/2-drag-a-tab-with-a-ghost.md`
  summary: No test presses a status-line cell, a scrollbar or Empty, the tmux 3.8 default bindings tabrail-mouse.tmux newly took over.
  evidence: low. Each copy was checked against the tmux 3.8 binary; the user's config has `status off` and no pane scrollbars, so nothing in their setup reaches them.
- source_spec: `_bmad-output/specs/spec-drag-drop-tree/stories/2-drag-a-tab-with-a-ghost.md`
  summary: A tab drag let go outside the sidebar with two or more modifiers down (Ctrl+Shift, Alt+Shift, Ctrl+Alt) keeps its ghost until the next mouse event: tabrail-mouse.tmux binds the single-modifier release keys but not their combinations.
  evidence: low. Probed on a throwaway server: tmux names them S-, M- and C- (combinations C-S- and so on), binds none itself, and leaves @sidebar_drag as it was; the single-modifier keys are bound now, input.rs reads any modified release the sidebar receives as the button let go, and the next press anywhere clears the mark. No drop can run meanwhile.
- source_spec: `_bmad-output/specs/spec-drag-drop-tree/stories/2-drag-a-tab-with-a-ghost.md`
  summary: ~/Dev/vmConfig's tmux-mouse.conf rebinds root TripleClick1Pane after tabrail.tmux without marking a sidebar third click, so a drag started on it is unmarked: it ends at the next frame rather than being held, but over the sidebar's border it resizes the shared width instead of moving the tab.
  evidence: low. Marking it there was tried and dropped: that line is a context line of spec-reader-bar's 5- and 6-vmconfig.patch, which tabrail-slot-test applies to a copy of the live config, and a multi-line binding there breaks both hunks. tabrail-mouse.tmux marks it for a config that does not override the key.
- source_spec: `_bmad-output/specs/spec-drag-drop-tree/stories/2-drag-a-tab-with-a-ghost.md`
  summary: In the user's live config a third-click drag in the sidebar is unmarked, so dragging it over the sidebar border resizes every sidebar's shared width; tabrail's own binding marks it only for configs that do not override TripleClick1Pane.
  evidence: low. ~/Dev/vmConfig/tmux-mouse.conf sources after tabrail.tmux and its TripleClick1Pane sets no mark. Fixing it there breaks tabrail-slot-test, whose guard applies spec-reader-bar's 5-/6-vmconfig.patch to copies of the live config and that line is patch context; the fix needs those fixtures updated too.
- source_spec: `_bmad-output/specs/spec-drag-drop-tree/stories/2-drag-a-tab-with-a-ghost.md`
  summary: AGENTS.md's "Building and testing" still says a build needs only `tabrail-tmux restart` (the mouse bindings now need tmux.conf re-sourced) and its opening names only tabrail.tmux as what tmux.conf loads, not tabrail-mouse.tmux.
  evidence: low. README:190 was updated for both; AGENTS.md is agent context, so it is deferred rather than patched here.
- source_spec: `_bmad-output/specs/spec-drag-drop-tree/stories/2-drag-a-tab-with-a-ghost.md`
  summary: A drag let go outside the sidebar with two or more modifiers held (Ctrl+Shift, Alt+Shift, Ctrl+Alt) leaves the ghost until the next mouse event; only the single-modifier release keys are bound.
  evidence: low. tmux names those `C-S-MouseUp1Pane` etc. and binds none of them; no drop can run meanwhile and any ordinary press clears the mark.
- source_spec: `_bmad-output/specs/spec-drag-drop-tree/stories/2-drag-a-tab-with-a-ghost.md`
  summary: A release over a sidebar clears the mark without a redraw on purpose; if an unrelated tmux note is processed before the release click arrives, the frame reads the cleared mark, the drag ends and that drop is lost.
  evidence: low. The binding sends the key before clearing, so the SGR is on the pane's pty first; signalling a redraw there instead broke five drops outright (the refresh wins the race). Would need the release and the frame read on one channel to fix properly.
- source_spec: `_bmad-output/specs/spec-drag-drop-tree/stories/2-drag-a-tab-with-a-ghost.md`
  summary: tabrail-slot-test's "only sidebar and slot left: the tab closes (kill-window), no sleep of its slot left" check is flaky, about one run in three.
  evidence: low. Failed once then passed two clean re-runs; the implementer saw it too. The check covers tabrail-tmux's slot cleanup, which story 2 does not touch, but this was not proven against a pre-story-2 baseline.
- source_spec: `_bmad-output/specs/spec-drag-drop-tree/stories/3-drag-a-group-with-a-ghost.md`
  summary: A hand-written `Default` line in the groups file lets `tabrail-groups place SRC '' ''` write the tree after Default, and makes a group written below that line a legal `BEFORE`, against the story's "never into or after Default".
  evidence: low. `nest SRC ''` picks its insertion line the same way (`tabrail-groups-move:40`), so the hole predates this story; the awk would have to keep each line's group name to skip it. The ghost never offers a level on or after a Default row, so only a direct writer call or a second Default line reaches it, and the user's file has none.
- source_spec: `_bmad-output/specs/spec-drag-drop-tree/stories/3-drag-a-group-with-a-ghost.md`
  summary: Grabbing a subgroup by its name and letting go on its own row again nests it into the group above, because the name's columns are that group's child level; the only way to abort a group drag is to move left to the arrow column (or out of the sidebar) first.
  evidence: low. This is what the story's matrix specifies (rows "Into folded" and "After" are the same screen row at different columns) and the ghost shows which of the two will happen, so it is not a defect. Recorded because the natural grab point is the name, there is no drag cancel (non-goal), and a shallower default for the press column would contradict the frozen column rule.
- source_spec: `_bmad-output/specs/spec-drag-drop-tree/stories/3-drag-a-group-with-a-ghost.md`
  summary: A ghost nested right after a group's own tabs draws its `│` in a column where those tab rows carry none, because the parent's tab rows are not redrawn while the ghost shows.
  evidence: low. tree-layout.md's Ghost blocks never place a ghost after a group's own tabs, so CAP-2's character-for-character check is unaffected; the fix means rebuilding the receiving group's tab rows (`draw/tree.rs` leads) inside the ghost path.
- source_spec: `_bmad-output/specs/spec-drag-drop-tree/stories/3-drag-a-group-with-a-ghost.md`
  summary: A top-level group's ghost gets no blank row of its own, so while the button is held the rows below it sit one row higher than the drop will leave them (the blank after the dragged tree travels with the tree).
  evidence: low. Cosmetic, and the drawn screen is the right length again now that the ghost pads back to the clock; the matrix and the Ghost blocks say nothing about a top-level ghost's separator.
- source_spec: `_bmad-output/specs/spec-drag-drop-tree/stories/3-drag-a-group-with-a-ghost.md`
  summary: The "50 motion events send nothing" check counts only lines that are neither `display -p` nor `list-panes`, so a per-motion `list-panes -s`, `list-clients` or a spawned process would pass it; the story's wording is "no process or tmux command".
  evidence: low. Every command `drag::left` can emit and every `Source::ask` is counted (an ask always begins `display -p -t %N`), and story 2's tab suite counts total lines to tmux. Proving the process half needs the sidebar's child count per motion.
- source_spec: `_bmad-output/specs/spec-todo-list/stories/1-the-list-file-and-the-add-command.md`
  summary: `tabrail-todo` resolves its list path through tmux, so with `@tabrail_todo` set but no reachable server the path falls back to `$XDG_STATE_HOME/tabrail/todo` and an adder outside tmux keeps a second, invisible list.
  evidence: The fallback at tabrail-todo:23-24 is real, but the bad outcome needs the option set AND the adder outside a tmux pane; the option is optional and unset by default, so triage could not establish it is reachable. What would settle it: whether `@tabrail_todo` is set in ~/.tmux.conf, and whether agent shells ever run outside a tmux pane. The suite cannot catch it either, since its no-tmux check runs before `@tabrail_todo` is set.
- source_spec: `_bmad-output/specs/spec-todo-list/stories/2-the-small-corner-in-every-tab.md`
  summary: tabrail's runtime folder falls back to a world-writable `/tmp/tabrail` with no `$UID` when `XDG_RUNTIME_DIR` is unset, so another user can plant a directory or a symlink where the menus' `.conf` files and the corner's stamps are written.
  evidence: Pre-existing, not caused by story 2: `src/menu.rs:30` has had the identical `XDG_RUNTIME_DIR` else `/tmp` fallback since 4b97d5f, and `tabrail-mouse.tmux:6`, `tabrail-reader-test:72` and `tabrail-test-lib:52` share the path. Story 2's own lock, stamp and fifo files were moved to a per-UID fallback (following `tabrail-reader`'s `/tmp/tabrail-reader-$UID.lock`), but the shared menus folder still needs one guard used by all of its writers: fixing only one of them makes that one refuse to start whenever another created the directory first at 0755. Not reachable on f4l002 today, where `XDG_RUNTIME_DIR=/run/user/1002` is mode 0700 and owned by the user.
- source_spec: `_bmad-output/specs/spec-todo-list/stories/2-the-small-corner-in-every-tab.md`
  summary: The 50-tab median tab switch measured 2 ms slower with a corner in every tab (20 ms before, 22 ms after), which the story's first acceptance criterion ("the tab switch time does not grow") does not allow for.
  evidence: Measured under deliberate load (three review subagents, 1.6Gi free) after an earlier run was reaped for low memory, so the number is not clean. Counter-evidence that it is noise: max improved 47 to 31 ms and switch@hooks 17 to 16 ms in the same run. The SPEC's own constraint (~8 ms at 5 tabs, no tmux call added to a switch) holds: 9 to 8 ms at 5 tabs, and `tabrail-corner-test` proves zero tmux calls from an idle corner and the watcher. Mechanism if real: 50 more resident bash processes, one per corner. What would settle it: one `tabrail-perf-test 50` on an idle machine.
- source_spec: `_bmad-output/specs/spec-todo-list/stories/2-the-small-corner-in-every-tab.md`
  summary: `tabrail-test-lib` names its throwaway server with a fixed `-L tabrail-$L`, so two runs of one suite at the same time share a server and each run's `cleanup` kills the other's, producing failures that look like real flakiness.
  evidence: Cost a debugging round twice in one session, to this session and to an implementation subagent running the same suite concurrently: `tabrail-corner-test` reported 17, 0 and 21 failures in three contaminated runs and 27/27 twice when run alone. A per-pid suffix in `sock()` would make concurrent runs safe, but it touches every suite that uses the lib, so it is not story 2's work. Until then the single-instance rule is convention only, enforced by nothing.
- source_spec: `_bmad-output/specs/spec-todo-list/stories/3-grow-the-corner-to-work-the-list.md`
  summary: A row menu of the grown corner carries the item's row, so a list change while that menu is open moves what the menu does to whichever item now holds the row; Delete is irreversible.
  evidence: Real but narrow, and not fixable the way the obvious patch suggests. Sending the item's id instead of the row does not help a stale menu: the menu files are rewritten whenever the list changes, so the id in the open menu's file is as stale as the row. The sidebar solves the same class by pausing its drawing while a menu is open (AGENTS.md: "tmux redraws a pane over an open menu"), which it can do because its control-mode connection sees the menu open; a corner pane has no such signal. The same missing signal is why a list change in that second also redraws the corner over the open menu. Reaching it needs an agent add or another writer inside the second the menu is open.
- source_spec: `_bmad-output/specs/spec-todo-list/stories/3-grow-the-corner-to-work-the-list.md`
  summary: A line typed by hand that contains a tab or any other control byte can be selected in the grown corner but not acted on: `x`, `d`, `1 2 3` and `e` all answer "no such item".
  evidence: Confirmed by reading both ends. `tabrail-todo` addresses a hand line by its raw line (`key()`, tabrail-todo:42) while the corner's key for it is the text as `list` rendered it, and `list` folds tabs to spaces and strips control bytes (tabrail-todo-item:12,17). Nothing is corrupted and the file keeps its bytes, which is what todo-file.md guarantees; the corner is simply a dead end for such a line, with the refusal on the keys row as the only hint. Pre-existing for the CLI too. Fixing it means addressing a hand line by something stable that survives rendering, i.e. a change to story 1's addressing.
- source_spec: `_bmad-output/specs/spec-todo-list/stories/3-grow-the-corner-to-work-the-list.md`
  summary: A grown corner stays grown with the keyboard in it across `switch-client` and `detach-client`, because only `session-window-changed` shrinks one and neither of those changes a session's current window.
  evidence: Real; the implementer recorded the `switch-client` half as left open. Defensible rather than wrong: the corner still holds the keyboard of that session's current window, and the state corrects itself on that session's next tab switch or click. The story's acceptance criterion names a tab switch only. A `client-session-changed` branch cannot express "no attached client has this window in front" as cheaply as the tab-switch format does, so settling it is a design question, not a patch.
- source_spec: `_bmad-output/specs/spec-todo-list/stories/3-grow-the-corner-to-work-the-list.md`
  summary: An add from the grown corner falls back to the corner pane's own folder for its tag when the window option `@group` is unset, instead of the tab's group.
  evidence: Low. `tabrail-tmux` sets `@group` for every window, so the gap is the moment before that hook has run, or a window created outside tabrail. `keep` passes `--tag ""`, which `tabrail-todo-add:27` turns into `project()` against `$PWD` — the corner pane's inherited directory. Passing the flag only when the option is set means an array to keep a group name with a space intact, for a tag that is right in every window tabrail made.
- source_spec: `_bmad-output/specs/spec-todo-list/stories/3-grow-the-corner-to-work-the-list.md`
  summary: Every corner now asks tmux for mouse reporting, so tmux's own `MouseDown3Pane` takes its `#{mouse_any_flag}` branch over a small corner too: a right press there selects and grows it, and the drag-select of a small corner's text is gone.
  evidence: Confirmed against the installed tmux 3.8's default binding (`if -F '#{||:#{mouse_any_flag},…}' 'select-pane -t= ; send-keys -M' 'display-menu …'`). Both changes are arguably improvements on what a right click used to do there (open tmux's pane menu over the corner), and only the grown corner's menu is specified, but neither is what the README describes and the release the right press needs may reach `MouseUp3Pane` before the first grown redraw has written that row's menu file.
- source_spec: `_bmad-output/specs/spec-todo-list/stories/3-grow-the-corner-to-work-the-list.md`
  summary: A window under about 16 rows gives the grown corner fewer rows than the small one, and with the detail open the selected row itself can scroll out from under its own detail.
  evidence: Low and unreachable on a normal terminal. `bigblock` takes half the window's rows with a floor of 3, and there is no height check before drawing as there is for `MIN` columns. The scroll clamp keeps `at + dt*2` in view rather than `at`, so in a very short window the two detail rows win over the row they belong to.
- source_spec: `_bmad-output/specs/spec-memory/stories/1-speed-test-measures-memory.md`
  summary: hist counts sidebar panes only, so story 2's first AC does not observe the slots or tabrail-chat it also changes.
  evidence: The field is frozen as "sum of history_size over sidebar panes" (story 1 Boundaries) and tabrail-perf-test-mem:9 filters on @sidebar. Story 2's slots have a second AC of their own, but in this test the reader pane runs tabrail-test-lib's 'cd / && exec sleep 99999', not tabrail-chat, so the chat's own history cannot be seen at all from hist.
- source_spec: `_bmad-output/specs/spec-memory/stories/1-speed-test-measures-memory.md`
  summary: The awk quoting pitfall added to AGENTS.md sits under "tmux pitfalls" though no tmux is in it.
  evidence: AGENTS.md's pitfall list already carries non-tmux traps (LINES, pgrep -f, stty, send-keys -l), so the placement is consistent, but the transferable half ("a comment-only edit after a green run is never re-run") would be read sooner next to the build and test lines. Deferred because the fix edits an agent-context file.
- source_spec: `_bmad-output/specs/spec-memory/stories/1-speed-test-measures-memory.md`
  summary: Story 6's target of pss at most 30 MiB predates the todo corner and is unreachable as written.
  evidence: The baseline measures pss=164.1MiB at 75 tabs, where cost-today.md's 55.5 MiB at 73 counted only sidebars and their control clients. The difference is the 75 `tabrail-corner run` shells spec-todo-list added after this spec was written, which story 1's frozen field definition counts ("its panes' processes and their children for sidebars, slots and the reader"). Story 6 removes 74 control clients, ~38 MiB of the total, so its AC cannot be met without a decision from the user on whether the corners belong in the figure.
- source_spec: `_bmad-output/specs/spec-memory/stories/2-tabrail-panes-keep-no-scrollback.md`
  summary: AC2's "their saved pane contents are one screen at most" is measured against a resurrect save that captured no pane contents at all, so `over()` models a save rather than measuring one.
  evidence: Confirmed by reading both ends. `tabrail-slot-test:11` greps only `^set -g @resurrect-processes` out of its copy of vmConfig's tmux.conf, so `@resurrect-capture-pane-contents 'on'` (vmConfig `tmux.conf:80`) is never set on the test server, and `~/.tmux/plugins/tmux-resurrect/scripts/save.sh:252` gates `dump_pane_contents` on exactly that option. What the check does catch is real and load-bearing (gutting `tabrail-slot` fails it), but it is the restore shell's own rows and the layout shrink, not the saved text CAP-1's intent names. The honest fix greps both `@resurrect-*` lines and asserts the contents files are at most a screen each; that changes what a merged story's AC measures, so it needs Lynn.
- source_spec: `_bmad-output/specs/spec-memory/stories/2-tabrail-panes-keep-no-scrollback.md`
  summary: `tabrail-chat` started in a pane that is not the reader wipes that pane's existing scrollback and leaves `scroll-on-clear off` on it for the life of the pane.
  evidence: `src/chat/term.rs`'s `no_scrollback` is not gated on `@reader`, unlike `src/chat/tmux.rs`, and `leave()` has no counterpart that restores the option. So an ad-hoc `tabrail-chat` in a work pane costs that pane its history (unrecoverable) and leaves its `clear` no longer saving the screen afterwards. The story's own frozen task line says "the same for tabrail-chat when it is the reader (or in any pane: it keeps its own scrollback)", so whether this is wanted is frozen intent, not a defect to patch unasked. Gating on `@reader` costs nothing (the `list-panes` already run could carry `#{?@reader,1,0}`), and `set -pu scroll-on-clear` in `leave()` is one line.
- source_spec: `_bmad-output/specs/spec-memory/stories/2-tabrail-panes-keep-no-scrollback.md`
  summary: `term::enter()` makes two synchronous tmux calls before `stty raw -echo` and before the alternate screen, so a held tmux queue leaves the chat's pane in cooked mode with echo on.
  evidence: Plausible, not reproduced. `no_scrollback()` is the first statement of `enter()` and forks `tmux list-panes -a` then `tmux set ... ; clear-history`, both blocking, no timeout. AGENTS.md documents that a `run-shell` without `-b` holds tmux's global command queue for a whole tmux-resurrect restore, which is exactly the "Restored" matrix row this story targets, and `src/chat/tmux.rs`'s `find()` does the identical tty lookup on a background thread with six retries over 3 s for that reason. Before this story `enter()` made no tmux calls at all. Cheap fix: move it onto the thread `tmux::start()` already spawns, or after `stty raw` and the alt-screen write.
- source_spec: `_bmad-output/specs/spec-memory/stories/2-tabrail-panes-keep-no-scrollback.md`
  summary: A sidebar's pane is cleared once per process lifetime, so anything that makes it scroll leaves history for the life of the server, and it draws with autowrap on.
  evidence: Plausible and narrow. `src/main.rs` sends no `ESC[?7l` (unlike `src/chat/term.rs`) and `draw::fit` pads to exactly `width`, relying on the wrap-pending state so `ESC[K` on a full row erases nothing. A terminal resize that narrows the pane between `frame.rs` reading `#{pane_width}` and `turn.rs` writing could make a drawn row over-wide, wrap on the last row and scroll one line in permanently; `width::keep` covers sidebar-initiated resizes but not tmux-initiated ones. CAP-1's success criterion is `history_size` 0 and the sidebar has no way back short of `tabrail-tmux restart`. Not reproduced: it needs a resize driven against a live sidebar inside that window.
- source_spec: `_bmad-output/specs/spec-memory/stories/2-tabrail-panes-keep-no-scrollback.md`
  summary: `tabrail-reader start` sets `scroll-on-clear off` after `respawn-pane`, so a non-chat reader command's own start-up clears can land in history in the gap.
  evidence: Confirmed by reading, net effect nil today: the `clear-history` in the same command list undoes whatever the window leaks, and `tabrail-chat` sets the option itself first thing. The ordering is accidental rather than defended, and the window disappears by setting the option before `respawn-pane`. Matters for the fallback reader README:134 documents and for Lynn's own `journal-reader`, which have no `drop_history` equivalent either.
- source_spec: `_bmad-output/specs/spec-memory/stories/2-tabrail-panes-keep-no-scrollback.md`
  summary: AC1's `grow` is not among the fields the SPEC calls stable to within 0.2%, yet the story's claim that it halved rests on that treatment.
  evidence: The SPEC's constraint names `pss`, `corner`, `ctl` and `hist`. Two independent runs of `tabrail-perf-test 5 75` after this story gave `grow` 0.1/1.2 and 0.2/1.2 against story 1's 0.4/2.3, so the halving holds on two runs rather than one, but the field has no variance evidence of its own. Either add `grow` to the stable set with three runs' evidence or reword the AC to "not slower", as the speed fields are.
- source_spec: `_bmad-output/specs/spec-memory/stories/2-tabrail-panes-keep-no-scrollback.md`
  summary: The matrix's "Restored" row is untested for slots, and "Old tabrail" plants text rather than letting a pre-fix sidebar write its own history.
  evidence: No test plants text into a slot pane and then starts `tabrail-slot` in it; the restore path covers the restore's own rows (see the resurrect entry above). `tabrail-hist-test`'s restart row plants text into panes that already have `scroll-on-clear off` from the current sidebar, so a pane arriving with the option on is never exercised. Both writers are unconditional, so the risk is low, and CAP-2's story owns the pre-story-slot case.
- source_spec: `_bmad-output/specs/spec-memory/stories/2-tabrail-panes-keep-no-scrollback.md`
  summary: `tabrail-perf-test-mem`'s `hist` has no positive control: no test anywhere gives a sidebar history and then checks the field reports it.
  evidence: `tabrail-perf-test-mem-test:74-75` asserts only that `hist` is numeric. Its companion `pset` is tested against a set worked out three other ways, so `hist` is the one memory field whose correctness rests on inspection. One plant into a sidebar on that suite's own server would settle it, and it is cheap; it was left out because the suite's server has no sidebars holding history by the time the field is read.
- source_spec: `_bmad-output/specs/spec-claude-stale-state/stories/2-sidebar-corrects-state-from-record.md`
  summary: `newer` compares whole seconds with `Rt > A`, so a record written later in the same wall-clock second as the hook's last write never becomes newer and never will, leaving the row showing `… <since>` until the next prompt -- the exact bug this story exists to fix.
  evidence: Confirmed as reasoning. `@claude_at` is the hook's `$EPOCHSECONDS` and `rt` is `statusUpdatedAt / 1000`, both floored, so a PostToolUse at T=900.2 and an Esc at T=900.7 give `rt == a` and `900 > 900` is false; after an Esc mid-stream no further hook fires, so nothing ever moves either value. `rt >= a` closes it, and walking the three affected arms for `rt == a` finds no case where `>=` fires wrongly (a working state's record is `busy` mid-turn, not `idle`; `waiting` plus `busy` in the same second means the prompt really was answered). **Not changed here because state-rules.md freezes the rule as "`Rt > A`"**: it trades a rare permanent stale state for a theoretical same-second misread, which is a decision about the rules, not an implementation detail. Related: with both sides floored, "at least 3 s old" is as little as 2.0 s in the worst case.
- source_spec: `_bmad-output/specs/spec-claude-stale-state/stories/2-sidebar-corrects-state-from-record.md`
  summary: Two session records claiming one pane resolve by `fs::read_dir` order, so which one wins changes between redraws, and an arbitrarily old record still wins the `done`/`idle` rows, which have no age limit.
  evidence: `src/record.rs`'s `out.insert(pane, ...)` is last-writer-wins in filesystem order. Reaching it needs a record that outlives its Claude: a `kill -9`, a crash, or a reboot that recycles pids, since every live record on this machine belongs to a live pid and the hook's own lookup assumes "session records of live Claudes only". Then a finished turn in that pane can read `⧉ agents 25h0m` or `⚙ shell 25h0m`, alternating. The story's Boundaries freeze the lookup as "records found as `src/shell.rs` finds them today", so both candidate fixes change that rule: a liveness check (the file name is the pid, and AGENTS.md prescribes `[[ -d /proc/PID ]]` as the live check) or preferring the greatest `statusUpdatedAt` on a duplicate pane, which at least makes the outcome deterministic.
- source_spec: `_bmad-output/specs/spec-claude-stale-state/stories/2-sidebar-corrects-state-from-record.md`
  summary: A record read while Claude is rewriting it can yield a valid but tiny `statusUpdatedAt`, which renders a huge age that the "0 means no time" fix does not cover.
  evidence: `number()` parses the digits it finds, so a file cut after `"statusUpdatedAt":1796` gives `rt` 1796 and an age of ~56 000 years. The sentinel fix only covers a missing value. Whether the path is real depends on whether Claude writes `sessions/*.json` atomically: `inotifywait -m -e create,moved_to,modify ~/.claude/sessions` over a few turns settles it, and a `moved_to` per update means a rename and the path is theoretical. An upper bound on `now - rt` (a day, say) would cover it either way, but no matrix row names one, so it needs Lynn.
- source_spec: `_bmad-output/specs/spec-claude-stale-state/stories/2-sidebar-corrects-state-from-record.md`
  summary: A fifo named `*.json` in the session records folder blocks the visible sidebar's redraw loop for good, and a very large file there is read into memory on every redraw.
  evidence: `src/record.rs` calls `fs::read_to_string` on every `*.json` with no timeout and no size cap. Pre-existing in the same shape before this story (it was `shell.rs`), and it needs an odd or hostile file in a folder only Claude writes, so it is a note rather than work. The per-redraw cost is otherwise bounded and spawns nothing: only the visible sidebar reaches the read, at most once a second plus once per tmux event, and on this machine that is one `read_dir` and 28 opens of about 650 bytes.
- source_spec: `_bmad-output/specs/spec-memory/stories/3-restart-renews-the-slots.md`
  summary: The `if -F` guard inside `tabrail-reader renew` is tested by running the same command by hand, not through `renew`, because a pane without `@reader_slot` is never in `renew`'s own listing.
  evidence: The race the guard exists for is a mark vanishing between the shell's `list-panes` and that pane's own `tmux if -F`, which no test can interpose on without a logging or blocking shim between the two. What is covered: the exact command shape skips a pane whose `@reader_slot` was just removed (the race row), and the reader -- the one pane that really does lose the mark -- is never listed and never respawned (`test/tabrail-reader-test`'s "restart keeps the reader's pid", plus the "reader is left alone" check). The story's own error-handling cell asks only that "the `if -F` body skips it", so this is a gap in how strongly the guard is pinned, not an unmet acceptance criterion. Closing it means a tmux shim first in PATH that logs the commands `renew` emits, which `~/Dev/vmConfig/tmux-claude-state-test-lib` already does for the hook and `test/tabrail-move-test` does for call counts; that shim in `test/tabrail-test-lib` would also let a test assert the guard is present in the emitted command rather than inferred.

- source_spec: `_bmad-output/specs/spec-dashboard/stories/2-agents-panel.md`
  summary: The agents panel has no Page keys, Home or End; a list taller than the pane scrolls by `j`/`k` and the wheel only.
  evidence: the spec's keys are `j`, `k`, arrows and Enter; with more Claude tabs than lines a row far away costs one key per row.
- source_spec: `_bmad-output/specs/spec-dashboard/stories/2-agents-panel.md`
  summary: A dashboard panel whose process exits (the agents panel on a hub crash, a placeholder) is not respawned; `tabrail-tmux restart` renews only those that live.
  evidence: `tabrail-dash toggle` shows an existing dashboard as it is and `ensure` only closes a second one; story 1's triage rejected rebuilding a degraded page.

- source_spec: `_bmad-output/specs/spec-dashboard/stories/2-agents-panel.md`
  summary: The sidebar parses `list-panes` text without checking that a tab's window id and pane id are `@N` and `%N`, and puts the id into `select-window -t` and other commands.
  evidence: `model::tabs` splits on tabs and trusts field 0; a folder name holding a newline and tabs (`pane_current_path`) could stand in for a line whose first field is a command. The agents panel checks the id before it sends; the sidebar's `drag.rs` and menus do not. A shared check in `tabrail`'s `tabs()` breaks the unit-test fixtures that leave `@id` empty, so it is its own change.
- source_spec: `_bmad-output/specs/spec-dashboard/stories/2-agents-panel.md`
  summary: A tab's name is drawn with whatever control characters `name::label` returns (the branch comes from a `.git/HEAD` read as is), in the sidebar and in the tab's menus.
  evidence: git forbids control characters in a ref name, but `name::branch` reads the file, not git. The agents panel drops control characters from what it draws (`rows::clean`); the sidebar's `row.rs` does not.

- source_spec: `_bmad-output/specs/spec-dashboard/stories/3-system-panel-btop.md`
  summary: A session whose terminal is detached with the dashboard as its current tab keeps its btop running (about 9 MiB RSS and 1% of a core) until the next switch away; the agents panel's `Shown` counts that as hidden, the system panel's hook counts only the session's current window.
  evidence: `session-window-changed[51]` compares `window_active` with the system pane's program; `client-detached` and `client-session-changed` fire no swap, and `session_attached` counts the control clients of the sidebars, so a format cannot tell a terminal from a hub.
- source_spec: `_bmad-output/specs/spec-dashboard/stories/3-system-panel-btop.md`
  summary: A terminal resize or a layout change can take the system panel below btop's 24 rows (the panels scale proportionally); btop then prints its own "Terminal size too small" until the page is grown or rebuilt.
  evidence: `tabrail-dash build` sizes the pane once, 45% of the page or more, and counts 4 rows for the reader bar (a grown reader, `@reader_big`, takes more); story 5's grown panel is the way to a bigger one.
- source_spec: `_bmad-output/specs/spec-dashboard/stories/3-system-panel-btop.md`
  summary: The system panel shows no focus mark: btop swallows every key and is never told the keyboard moved, so after Alt+e nothing on the page says whether btop or another panel holds it.
  evidence: the agents and CI panels draw `❯` from ESC [ I and ESC [ O; sending those to btop would act as keys. A pane border style on the active pane (tmux's, not ours) is the way, and Lynn's tmux.conf decides it.
- source_spec: `_bmad-output/specs/spec-dashboard/stories/4-ci-panel-configured-command.md`
  summary: The CI panel shows why a command failed only as "the command failed" or "timed out": its stderr is dropped, so a proxy outage, a missing gh and one repo without access read alike.
  evidence: `ci/job.rs` runs the command with stderr to null; the default source writes `tabrail-ci: o/repo: no answer` there. Showing its last line on the last row needs a bounded read and a decision about what a command may put on screen (never a token).
- source_spec: `_bmad-output/specs/spec-dashboard/stories/4-ci-panel-configured-command.md`
  summary: Every shown dashboard runs its own refresh of the default source: 13 gh calls every 30 s is ~1500 an hour per dashboard, and each session's dashboard counts alone against GitHub's 5000 an hour.
  evidence: the panel and the source share nothing across sessions; a rate-limit 403 reads as any other failure. A cache file or a lock in tabrail-ci/source, or `@tabrail_ci_every` raised, would do; she has one session at a time today.
- source_spec: `_bmad-output/specs/spec-dashboard/stories/4-ci-panel-configured-command.md`
  summary: `gh run list` returns the 20 latest runs of a repo: a run still running behind 20 newer ones is not listed, and an old running row of a repo that keeps failing stays as `running` (stale) until the repo answers.
  evidence: `tabrail-ci/source` passes no `--limit`; the story names the command as is. Separate `--status in_progress` and `queued` calls would list every live run.
- source_spec: `_bmad-output/specs/spec-dashboard/stories/4-ci-panel-configured-command.md`
  summary: The CI panel's wheel and mouse reporting are untested (the CI tests send no mouse event, as CAP-6 asks); a page hidden in the instant between `Shown::look` and `Shown::wait` leaves a command to its limit (at most the panel's limit plus 3 s: `timeout`'s fuse).
  evidence: `input/tests.rs` parses the wheel; no tmux test sends one. The window is microseconds wide, and `Shown::wait` has no hook to call before it blocks.
- source_spec: `_bmad-output/specs/spec-dashboard/stories/4-ci-panel-configured-command.md`
  summary: The agents panel waits 500 ms after its turn even when a key came in during its asks (`t.keys` pending), so `❯` after Alt+e can show up to half a second late; the CI panel's loop waits only when nothing is pending.
  evidence: found in the CI panel (the key waited the whole 1 s tick: `❯` a second late); `agents.rs` has the same shape at `t.wait(Some(500 ms))`.
- source_spec: `_bmad-output/specs/spec-dashboard/stories/5-panel-takes-the-whole-page.md`
  summary: A page saved by resurrect while a panel had it comes back as one-cell panels with no `@dash_big` (and a grown pane that closes takes its way-back numbers with it), until the grow key is pressed twice.
  evidence: resurrect saves `window_layout`; `tabrail-dash save` runs after that save and `load` only tags and respawns. `grow` now saves the default layout's sizes when the cells it sees are one or two wide, so Alt+o twice repairs it; `load` or a `pane-exited` hook calling `shrink` on such a layout would repair it unasked.
- source_spec: `_bmad-output/specs/spec-dashboard/stories/5-panel-takes-the-whole-page.md`
  summary: A quick second press into a panel (tmux's SecondClick1Pane and TripleClick1Pane, still the bare `send-keys -M`) is replayed into the layout the first press grew: in the agents panel it lands one row off, on the top row it is the back mark.
  evidence: only MouseDown1Pane has the grow branch (`tabrail-mouse.tmux`); the first press is swallowed, the second, classified a double click by tmux, goes to the pane under the pointer. The same branch on the other two bindings, or a format on `@dash_big` swallowing a press within a double click's time, would do.
- source_spec: `_bmad-output/specs/spec-dashboard/stories/5-panel-takes-the-whole-page.md`
  summary: btop grown has no back mark and Esc stays btop's (the story's own Never: no change to btop's keys), so its ways back are the grow key, the focus key, a press into the one-row strip of another panel and a tab switch.
  evidence: a mark over btop would need a pane of its own above it, one more row off btop's 24, a pane that is no panel; the agents and CI panels, which are ours, draw theirs. The matrix row "Back: Esc, the grow key, or the back mark" reads for btop as the grow key and the strip.
- source_spec: `_bmad-output/specs/spec-dashboard/stories/5-panel-takes-the-whole-page.md`
  summary: A page left grown and come back to is given back by a `run-shell -b` once the tab is shown, so its first frame (about 50 ms) is the grown layout; and the one-cell panels of a grown page still run their work (a 1x1 CI panel its command every `@tabrail_ci_every`, the agents sliver its asks).
  evidence: the hook cannot do the resizing itself (it needs the saved sizes scaled to the page); the panels treat a page as shown whatever their size. Treating a panel of two cells or fewer as hidden (`Shown`) would stop the work.
- source_spec: `_bmad-output/specs/spec-dashboard/stories/6-connections-panel.md`
  summary: The connections panel does not follow `Include` in the ssh config, and a tunnel kept by a ControlPersist master (its process is retitled `ssh: PATH [mux]`) is not matched by name, so it reads down while it is up.
  evidence: `conn/config.rs` reads one file as text (`ssh -G` is never run); `conn/procs.rs` matches an argv[0] of `ssh`. Her tunnels run as plain `ssh -N HOST` today; an include glob needs a directory walk, a mux master a match on the `[mux]` title plus the config's `ControlPath`.
- source_spec: `_bmad-output/specs/spec-dashboard/stories/6-connections-panel.md`
  summary: A page narrower than about 105 columns (a window under about 132) cannot hold btop's 80 columns and a connections panel of 24: btop gets what is left and prints its own "too small" line.
  evidence: `tabrail-dash-build` `size` gives btop 80 columns or 55% but keeps connections 24; below a page of 10 no dashboard is made. A stacked layout for a narrow page would need a third shape for grow and shrink to restore.
- source_spec: `_bmad-output/specs/spec-dashboard/stories/6-connections-panel.md`
  summary: Ages assume 100 clock ticks a second, rows list only the user's own processes (a system privoxy shows `up` with no age) and a `LocalForward` to a unix socket or a `RemoteForward`-only Host has no bound port to show.
  evidence: `conn/procs.rs` has USER_HZ 100 (Linux's fixed value, no libc crate for `sysconf`) and filters `/proc/PID` by the owner of `/proc/self`; `conn/config.rs` keeps `DynamicForward` and `LocalForward` with a port.
- source_spec: `_bmad-output/specs/spec-dashboard/stories/6-connections-panel.md`
  summary: Enter's details that outgrow half the connections panel (a long chain and several forwards in the narrow panel) are cut, with no mark; the grown panel has room for all.
  evidence: `conn/detail.rs` `tail` wraps at ` · ` into at most half the room and `fit` cuts a part wider than the pane; a `…` on the last row, or scrolling the block, would show that something is left.

- source_spec: `_bmad-output/specs/spec-dashboard/stories/7-arrow-keys-between-panels.md`
  summary: The agents panel waits its 500 ms with a key already pending: its loop ends in an unconditional `t.wait(500 ms)`, where the CI and connections panels skip it when `t.keys`, `t.clicks` or `t.notes` hold something.
  evidence: AGENTS.md's panel-loop rule ("first look whether a key came in during its own asks"); a key that arrives during the agents panel's asks waits up to half a second, an arrow typed behind a move among them. Pre-existing, not caused by story 7.

- source_spec: `_bmad-output/specs/spec-sidebar-scroll/stories/1-viewport.md`
  summary: AGENTS.md has no pitfall saying that a scroll marker's screen row is `Row::Nothing` (as a blank line's is) and that a dragged group's code reads it through `ghost::bare` as a row with hidden rows beside it.
  evidence: the blind review of story 1 named it; a later change that adds a drag path reading `Row::Nothing` as "blank" would offer the top level beside a marker (`ghost/tests/scrolled/groups.rs` pins the group drag); the fix edits AGENTS.md, which the workflow defers.

