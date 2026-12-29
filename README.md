# tabrail

A vertical tab rail for tmux: a sidebar on the left of every tab that lists all tabs of the session,
grouped by project, with what each one is doing.

```
▾ Website             ▷ +          the group has no timer: a click on ▷ starts one; + adds a subgroup
│❯ Fix login redire ✳ ⚙ 2m         Claude's topic, cut; Claude running a command for 2 min
│  website·release-2 ✳   ◇         folder and git branch; Claude idle
└ ▾ Shop              ▷ +          a subgroup, its guide in Website's colour
     deploy · vim                  named by hand; vim runs in it
▾ Infra               ▷ +
   lde@app01 in · ssh ⏱ 4m         ssh: remote user, host, folder, cut; 4 min
   infra               ✗ 2         the last command failed
    14:41  Wed 18.11.
```

- Groups by folder (groups.conf), each with a faint tint; the groups file's icon column is required
  but not shown. Fold them with a click, reorder or nest them by dragging, where the pointer's column
  picks the level, or nest them and take them back to the top level with their menu's Move into
  group…. A group's menu (not Default's) has
  Colour…: a picker of the 40 named colours in `palette`, each a swatch with the group's name on it,
  the group's own marked `· current`; typing part of a colour's name narrows the list, Enter writes
  the pick into column 2 of the group's line in the groups file (nothing else in it changes) and
  every sidebar shows it, Esc changes nothing. New group… takes the first palette colour no group
  uses. The order is the groups file's line order; Default is always last. A new tab joins the group
  whose folder is the longest one holding the tab's folder, at any level and whatever the line order
  (equal ones go to the first line; `~` expanded, symlinks not resolved), else Default; only a tab
  without a group gets one.
- Groups in groups: a line indented under a group's line makes it a subgroup, any depth deep (its
  parent is the nearest group line above it with less leading whitespace, a space or a tab one each;
  an indented line with none above is top-level). Every sidebar shows the tree, two columns per level:
  a subgroup's fold arrow two columns right of its parent's, guides connecting it to the parent (`├`,
  `└` on the parent's last shown subgroup, `│` in a parent's column while a shown subgroup of it
  follows, under its arrow beside its own tabs too), each in the parent's tint brightened on the
  sidebar's background, the subgroup's own tint from its arrow; a tab's `❯` one column right of its
  group's arrow, a parent's own tabs above its subgroups, one blank line after each top-level tree and
  none inside one; a flat groups file draws no guides. A group shows while it or a subgroup holds a
  tab or has a timer (a parent without tabs of its own shows its header, then its subgroups). Folding
  a parent hides its whole tree, its `N tabs` counting every tab in it; a subgroup keeps its own fold.
  Move to group… lists the tree in order, indented one column per level; Rename group changes only the
  name, the line's indent and spacing stay. New tab in a group without folders opens in the first
  folder of its nearest ancestor that has folders, else home.
- A list longer than the pane scrolls (`src/draw/view.rs`): the header line, the dashboard's row, the agents block (below) and the clock stay, the groups
  and tabs between them are a window onto the list, and a dim `▲ N more` on its first line and `▼ N more` on its last say how many
  tab and group rows are out of view (the row a marker stands on counts, the blank lines between trees do not); a list that fits
  draws as it always did, and a window of three lines or fewer has no marker. The place is the global option `@sidebar_scroll`, the
  number of list lines above the window, shared by every tab's sidebar (a value past the end is the end, junk and a negative number are
  0; nothing writes it on a redraw). Switching to a tab that is out of view (Alt+Down, Alt+0, a new tab, a restarted sidebar) moves
  it by the least that shows the tab, and its group's header too where both fit; a tab in view moves nothing. A click, a fold click,
  a right-click menu, a drag and its drop act on the row drawn where the pointer is (a marker's row is a blank one: a click on it does
  nothing). The wheel over the sidebar scrolls it, 3 lines a notch (`src/turn/wheel.rs`): several notches at once are one move, it
  stops at the first and the last line, and it does nothing where the list fits, with shift, ctrl or meta held, while a tab or group is
  held (a drag) or a right press waits for its menu; over a work pane, the reader or a dashboard panel the wheel is that pane's, as before
  (a wheel that does nothing: `tmux list-keys -T root | grep -i wheel` shows what your tmux config binds it to). By hand:
  `tmux set -g @sidebar_scroll 10`. A tab in a folded group has no row to follow, a switch to it moves nothing, and so does anything
  but a switch (the tab's menu, a drag) that takes the current tab out of view. No keyboard key scrolls.
- New subgroups: a group's menu has New subgroup… (not Default's), and every header but Default's a
  dim `+` one column in from its right edge whose left click (press and release both on it) does the
  same. Both open a name field titled `New subgroup of GROUP` (one word: spaces become `-`; never
  Default). Enter adds the name's line right after the last line of the group's subtree, one level
  deeper, 2 spaces per level (in a file indented by hand, no deeper than the group's last subgroup,
  so the line still lands under the group), with a palette tint and an icon no group uses yet
  (not shown), written through a symlink, mode kept, renamed into place; it opens a new tab in the
  subgroup, and every sidebar of every session shows it on its next redraw. A name that exists
  anywhere adds no line and opens the new tab in that group; Esc, or an empty or blank name, changes
  nothing.
- Moving a group in or out: a group's menu has Move into group… (not Default's), a picker that lists
  Top level, then every group but this one and its subgroups in tree order, indented one column per
  level, its parent (or Top level) marked `· current`; no taller than the terminal, the rest scrolls.
  A pick moves the group with its whole tree in the groups file (through `tabrail-groups nest`, where
  a drag uses `place`): a group makes it that group's last subgroup (its own parent too), Top level
  puts it at depth 0 after the last top-level tree, above Default (a top-level group already last
  stays). Esc changes nothing; a group renamed while the picker is open is not moved.
- A timer per group, Default too, started and stopped by hand from the group's right-click menu or a
  click on its time or `▷`: the time right after the group's name (before a folded group's `N tabs`),
  `▶ 12m` while it runs, `⏸ 12m` dimmed while stopped, in every sidebar of every session. Start timer
  (or a click on a stopped time) counts on from the stopped value; never started or reset, the row
  shows no time but a dim `▷` two columns left of the `+`, three in from its right edge (Default's
  too, its `+` column blank; Nerd Font nf-cod-play, U+EB2C: the terminal needs a Nerd Font such as
  MesloLGS NF), which starts it from zero (no `▷` and no `+` for a name with quotes or other
  characters the menus drop: it has no timer items either). Reset timer
  drops it, Rename group takes it along. Wall-clock (seconds before plus the time since its start),
  kept in `$XDG_STATE_HOME/tabrail/timers`, else `~/.local/state/tabrail/timers`: it survives
  `tabrail-tmux restart`, a tmux restart and a reboot, and a running one counts the time tmux was
  down. Where the row is too narrow the count goes first (whole or not at all), then the name is cut;
  the time, the `▷` and the `+` are never cut. A group without tabs shows only while it has a timer (its
  header, no tab rows), so its time and menu stay in reach. A group removed from groups.conf keeps
  its timer unseen, shown again if the name comes back; `tabrail-timer reset NAME` drops it.
- Tab names: a name given by hand, else Claude Code's topic, the running command (without `VAR=value`
  in front), or folder and branch. An ssh tab shows the remote's `user@host folder`, vim's file
  (`vim nginx.conf`), else what the remote titles, or the host until the remote sends a title.
- After the name, dimmed, the tab's foreground program as tmux reports it (`deploy · vim`,
  `x.py · python3`, `deploy · sudo` while `sudo vim` runs), `✳` for Claude Code; nothing while a shell
  is the foreground program (an idle prompt or a shell script) or when the name's first word is the
  program (`htop`, `make test`). A long name is cut first; the program is left out where it would leave
  fewer than 8 of the name's characters (or cut a shorter name), so it can come and go as a timer grows.
  The status is never cut.
- A split tab: a window with two or more work panes (`tmux split-window` in the tab; the sidebar, the reader bar or its slot and a todo corner
  are no work panes) is still one row, with ` ▥2` after its name, dimmed, ` ▥+` from ten panes. Where the row is short, the progress glyph and percent
  are kept first, then the count, then the program: the count only where the name keeps 8 characters, as the program, so a program of 2 cells can
  still fit where the count's 3 do not. Everything else of the row is the active pane's, as for a tab of one pane: its name, its program and its
  progress report (a report from a pane that is not active shows when that pane is); while the sidebar itself has the keyboard no work pane is
  active and the first one speaks for the tab. Claude's state is the exception, below. A tab of one pane has no mark: its row is what it was.
- Status, at the right edge so the times of all rows end in one column: Claude's state with its time
  while `claude` is the foreground program of one of the tab's work panes, whichever is active (the window's `@claude*` options say which state, so the
  row shows them as long as some pane runs `claude`, and Claude's state comes before the active pane's own `⏱`, `✗` and `✓`; with two Claudes it is
  the most urgent one's (waiting, failed, done, working, idle; the hook picks it, see below); an idle Claude in a pane that is not the active one
  gives way to the active pane's own `⏱`, `✗` or `✓` (a shell with none of them keeps `◇`); Alt+0 and the agents panel list such a tab too, the panel
  with the active pane's name for its topic; `… ✎ ⚙ ◎ ⌕ ⧉` working, `● waits`, `✓ 3m` done, `◇`
  idle, `✗ 3m` a turn that ended in an error), `⏱` for a command running 3 s or more, `✗` for a failed
  one, `✓` when something finished out of sight.
  Claude's session records correct that state where no hook reported the ending: `⚙ shell 4m` while a
  shell it started in the background still runs, `⧉ agents 4m` while agents it left are still working,
  and a working or waiting state that its record has since contradicted (Esc while it streamed, a
  prompt escaped) reads `◇`. A record only wins once it is newer than the state the hook wrote
  (`@claude_at`) and has held for 3 seconds, so the turn being reported is never mistaken for its end;
  a failed turn is never overridden (the record of the pane that runs `claude` in a split tab: with two Claudes the winner's, the pane `@claude_multi` names,
  which is the pane whose state the window's options are; none while no flag names a Claude pane of the tab, as a record of the other Claude would correct
  the wrong state). Display only: the sidebar writes no `@claude` option.
- Progress, in front of the status: a program that reports how far it is shows a one-cell glyph and the percent at the right edge of its tab's row:
  `▁▂▃▄▅▆▇█` for the percent (eight steps, rounded down), a red `✗` for an error (with the last percent, if one was known), `◌` for no percent known, `⏸`
  paused, then ` 42%` where the name keeps 8 characters (before the program text does: glyph, percent, program, the rest of the name); a Claude tab keeps its
  Claude state to the right of it. A pane reports with `tabrail-progress STATE [PERCENT]` (STATE as OSC 9;4: 0 clear, 1 normal, 2 error, 3 indeterminate, 4
  paused; `--pane %N` for a script that acts for another pane; without `$TMUX` it does nothing), which sets the pane option `@progress` to
  `STATE;PERCENT;EPOCH`; the sidebar reads it with the rest of the tab's fields and draws it within its own refresh, and writes nothing. It hides the
  report when the work is over: `tabrail-progress 0`, the pane's program a shell again (`sh bash zsh fish dash`) for over 3 seconds (10 for an error), or
  nothing reported for 5 minutes (a report stamped over a minute ahead is none); the option itself stays until something unsets it, so a report that a
  script left behind shows again when another program (not a shell) starts in that pane within the 5 minutes. A program that sends OSC 9;4 itself (`printf '\e]9;4;1;57\a'`: pacman, systemd tools, curl wrappers) needs no wrapper: the hub reads it from the pane's
  output and sets the same option (below, "The hub reads progress"), except in a pane whose program is `claude`, which reports its own state.
  `tabrail-progress run -- CMD...` shows `◌`
  while CMD runs and clears it at its end with CMD's exit status as it was (a failure shows `✗` for 10 seconds and then unsets the option; Ctrl+C and TERM,
  exit 130 and 143, clear it without a `✗`); it leads the pane under CMD's own name (this script's for a shell), since tmux names a pane's program after the
  process leading its foreground group and a bash script is a shell to the sidebar, and it stamps the report anew every minute, or a long build would end at
  5 minutes. A script that reports without `run` is a shell too: it must report at least every 3 seconds. Outside tmux `run` is the command alone, and so is
  a `run` inside a `run` of the same pane; two at once share the one option. CMD is a program, not a shell function. A TERM to the wrapper alone leaves CMD
  running. The row follows the tab's active content pane: a report from another pane of a split tab shows while that pane has the focus. The option is the
  pane's: set on the window or globally it shows on every pane, and `tabrail-progress 0` does not unset it there. A program that stops only its own process
  (Ctrl+Z in some) hangs under any wrapper. A name of wide characters (emoji, CJK) is measured in characters, as the whole row is.
- Mouse: click a tab to go there; drag it off its row and its ghost (its row in reverse video, after the
  guides of the group it would join, that group's header lit) sits at the pointer's row, the list
  opened around it: right under a tab it lands right after that tab in its group, under a group's
  header first in that group, under a folded one last in it (it stays folded); under a blank row the
  ghost stays where it was. Let go and the tab joins that group there (its window moves next to its
  new neighbour); let go at its own place and nothing changes. While a ghost shows, the clock and the
  group timers hold still: the sidebar runs no command until the button is let go. A drag that leaves
  the sidebar, however fast, or whose tab is switched away by key ends with nothing: the ghost goes
  once tmux reports the drag outside (over the sidebar's border or the status line; tmux reports no
  move over another pane, else when it is let go), and letting go changes and copies nothing.
  Click a group's row to fold it, its time (`▶ 12m` or `⏸ 12m`, the marker included; press and release
  both on it) to stop or resume its timer, its `+` (press and release both on it) for a new subgroup.
  Drag the row off it (from its time or `+` too) and the group's whole tree leaves the list, its ghost
  (its header folded to one row in reverse video, with its tab count) at the pointer's row, the
  receiving group's header lit (none at top level). The pointer's column picks among the levels that
  row offers: one deeper than the group whose header or last own tab is above the ghost (into it,
  where a group shows after that group's own tabs; into a folded one it goes last and the group stays
  folded), out to the level of the row below it, and of those the deepest whose fold arrow (two
  columns per level) is at or left of the pointer, else the shallowest. A row that offers none (between
  a group's own tabs, or on Default's rows) leaves the ghost where it last stood; the top blank row puts
  the group first. Let go and its tree moves to exactly that place in the groups file, its own lines
  re-indented 2 spaces per level and every other line kept byte for byte; let go where it started and
  nothing runs. Never into or after Default, and Default itself never moves (its menu's Move into
  group… is the other way to nest a group or take it out). A group drag that leaves the sidebar ends
  with nothing too, as a tab's does.
  Right-click for menus (new tab, new group, rename, duplicate, move to group, close, fold; a group's
  New subgroup…, Move into group…, Colour…, Start timer or Stop timer, and Reset timer once it has a
  time; on empty space: new tab, new group and Settings…, below).
- Alt+0: of this session's tabs, go to the Claude that has waited longest for you: every tab marked
  `● waits` before every tab where Claude is done (`✓ 3m`, with its turn's time; never the plain `✓`
  of a command that finished out of sight) or failed (`✗ 3m0s`, a turn that ended on an API error,
  which wants you as much as a finished one and shares that second place), each oldest first by when
  Claude began to wait (`@claude_waits`, which nothing in vmConfig or here writes today, so every tab is last and ties go by index; a tab without it, or with one
  that is not a number, is last among the waiting, or among the done and failed); again for the next
  one, after the last back to the first. Only tabs with a work pane that runs `claude` count (any pane of a split tab, as for their
  status); it selects the tab and, in a tab of several panes, gives the keyboard to its Claude, in the same tmux call: the pane `@claude_multi` names (the hook's
  winner while two or more Claudes run) when it is a work pane of that tab that runs `claude`, else the first pane that runs `claude`, so what you type after
  the jump reaches Claude and not the shell beside it. A tab of one pane is selected as before. With none but the tab shown, nothing happens (the keyboard of the
  tab you are in is not moved).
- Walking the tab list from the keyboard (`tabrail-nav`, the keys in `tabrail-keys.tmux`): Alt+Up and Alt+Down go to the previous and
  next tab of the current tab's group (at an end nothing moves and a one-second message says `first tab of GROUP` or `last tab of GROUP`),
  Alt+Left and Alt+Right to the first tab of the previous and next group. The order is what the sidebar draws, not the window numbers:
  the groups of the groups file in its order with Default last, a group's own tabs in window order above its subgroups; a group counts
  while it has a tab of its own, and a folded group is skipped by the group keys (its tabs still take the tab keys; its subgroups are
  hidden with it). A tab of a group the file lacks and the dashboard are in no group: the tab keys say so, Alt+Right goes to the first
  group, Alt+Left nowhere. These are root keys (no Shift, nothing is sent to the pane, no hook, a format runs only when a key is
  pressed), so they work in a full-screen program and in Claude Code's chat as long as the terminal sends them; rebind them after
  `source-file tabrail.tmux` in tmux.conf. Where they do nothing (Alt+arrows are Claude Code's, Konsole's or xrdp's), the key table
  `sidenav` needs no Alt key: `switch-client -T sidenav` (Ctrl+Space `s` in vmConfig's menu), then Up or `k` and Down or `j` for tabs,
  Left or `h` and Right or `l` for groups, Space folds or unfolds the current tab's group, `?` opens the keys page and leaves, Enter, Escape or `q` leave, and any other
  key leaves too (one bound in the root table, an Alt+arrow or Alt+0, then does its job, one bound nowhere is dropped). `test/tabrail-nav-test` compares the walk with the sidebar's own rows.
- Splitting a tab, closing a pane and moving between panes from the keyboard (`tabrail-panes`, the key table in `tabrail-panes.tmux`): there is no prefix key
  and no free Alt letter, so Ctrl+Space's menu in vmConfig has the entries `v` split beside (a pane to the right of this one, in its folder (for a pane running ssh, the folder of the local ssh), the keyboard in it),
  `b` split below, `k` close pane (asks `close this pane? (y/n)` first, like Close for a tab) and `p`, the key table `panes`: Left or `h`, Right or `l`, Up or
  `k`, Down or `j` move to the nearest work pane that way that shares rows (or columns) with this one (among equally near ones the one sharing the most cells, then the first in the tab's order), `v` or `|` and `-` split
  side by side and stacked, `x` closes the pane that has the keyboard, and all of them stay in the table; `?` opens the keys page and leaves, Enter, Escape or `q` leave, and any other key
  leaves too and is dropped (one bound in the root table does its job). No root key: the table is entered with `switch-client -T panes`, as `sidenav`.
  The sidebar, the reader bar or its slot and a corner are never split, closed or entered: at an edge a one-second message says `no pane to the left`,
  `above`, `below` or `to the right`; the last work pane is never closed (`the last pane: close the tab instead`: use Close); a dashboard is not split (`the
  dashboard is not split`); a tab zoomed answers a move `the tab is zoomed` (a split unzooms it, as tmux does; Alt+0 and the agents panel keep a zoom, moving it to the Claude's pane) and a split tmux has no room for says `no room to split`; with the keyboard in the sidebar a split acts on the tab's first work pane, a move brings the keyboard to it and a close
  refuses. Only `split-window`, `kill-pane` and `select-pane` are used, never a resize or a layout command, so the sidebar's width and height, the reader
  bar's (or the slot's) size and place, `@sidebar_width` and every other tab are exactly as before (`test/tabrail-panes-test` compares them with
  `window_layout` and the panes' sizes after each action, a close of the first, middle and last pane of two and three, side by side and stacked, and a
  terminal resize with the tab split). Keys: `v b k p` in the menu, `v | - x h j k l` and the arrows in the table. tabrail binds nothing to get in (no prefix is assumed): without vmConfig's menu bind your own, e.g.
  `bind -n F11 switch-client -T panes` for the table and `bind -n F9 run-shell "#{@tabrail_dir}/tabrail-panes split-h '#{window_id}' '#{pane_id}' '#{client_name}'"` for a split (`split-v`, `close`, `left` ... likewise);
  `test/tabrail-panes-menu-test` runs vmConfig's real menu file when it has the entries.
- The menu (Ctrl+Space, `tabrail-menu CLIENT PANE`, its entries in `tabrail-menu-items`): tabrail's one menu, in sections under greyed headings, made when it opens. **Tabs**: `w` the Claude waiting longest,
  `Tab` the tab tree (its rows are laid out by your own `@tree_format`; with none set they show no more than their numbers, probed on 3.8), `c` a new tab, `m` move it to a group, `x` close it (asks first), `s` the key table `sidenav`; **Chat**: this tab's Claude chat (the only Claude pane of the tab, else the one `@claude_multi` names, else the first, as the right-click menu and Alt+r find it), `1` `Push: VALUE (FROM)` and `2` `Merge: VALUE (FROM)`, each pressing the chat's own value one on (blocked, once, allowed, default, blocked: `Push: blocked (global)` becomes `Push: blocked (pane)`, then `once`; FROM is where the value in force comes from, `pane`, `project` or `global`, as `tabrail-gate value` resolves it, and `Push: default` with no parenthesis where git did not answer in 0.4 s) `3` `Review (N)` (`Review` for a merge's mark), which opens lazygit on what waits, and `4` `Tell me when it is done: on` or `off` (the chat's pane option `@notify_done`: a press sets it `off` or takes it away, by one tmux `set-option -p` or `-pu` on the chat's pane; Notifications reads it; it stays with the gate off, and is greyed with no Claude or the chat menu off, as the others are); **Panes**: `v` split beside,
  `b` split below, `k` close the pane (asks first), `p` the key table `panes`, `y` copy mode; **Dashboard**: `d` open or leave it, `n` the next panel, `z` the panel full; **tabrail**: `i` the settings page (Alt+i's), `?` the keys page,
  `u` restart the sidebars, `r` reload tmux.conf (which restarts them too); **Tools**: the entries of the file `@tabrail_menu_extra` names, your own scripts and plugins, as you write them; then `send Ctrl+Space`
  (C-Space), which sends the key on to the pane. Each entry that was in the menu this replaces keeps its letter and what it does, its command word for word but for two: `c` and `x` defer a format (`##{pane_current_path}`, `##W`): tmux puts the formats of an item's command into the command's text when the menu opens and parses it when the item is chosen, so a folder or a window named with a quote and a `;` ran as commands in the old menu (the generated commands hold only ids, the install dir and what `##` defers; the test fails on any other format). tabrail binds nothing: the root binding is yours,
  `bind -n C-Space run-shell -b "#{@tabrail_dir}/tabrail-menu '#{client_name}' '#{pane_id}'"` (the menu sits where the old one did: `-t` is the pane the key was pressed in, `-x R -y P`), and
  `set -g @tabrail_menu_extra ~/path/to/file` (a `~` that a single-quoted value leaves is the home folder too; the option is read each time the menu opens). The file has one `display-menu` item per line, as in a tmux.conf:
  `"name"  key  { command }`, a trailing backslash is dropped, blank lines and lines that start with `#` are left out, and `""` alone is a separator, and one line is one item (no `#` comment after an item, no `{ … }` body over several lines; CRLF line ends are fine); tmux reads the lines as written (no `;` command ends one, a
  letter the menu already uses stays the menu's, the first one wins). A format in a Tools command is put into its text when the menu opens, and the result is parsed when the item is chosen: one that a folder or a name controls
  (`#{pane_current_path}`, `#W`, `#T`) needs `##` there, as in `-d "##{pane_current_path}"`, which the command then expands when it runs, or a name with a quote and a `;` in it is a command. No option, a missing, unreadable or empty file: no Tools heading and no message. A line tmux cannot read: the menu opens without Tools and a message
  says why (`tabrail-menu: the Tools file is not menu text, so it is left out: -:3: unknown command: …`), so the key is never lost. The whole menu goes to tmux as config text on stdin of `source-file -` (tmux 3.8): two tmux
  calls when it opens (one tmux process with a `display -p` and a `list-panes` of the pane's window, one `source-file`; a Tools line tmux cannot read makes it three, the message being a line of the same text), no daemon and no redraw of the sidebar. The menu exists about 30 ms after the key (28 to 40 ms measured on a throwaway server, to the screen, a few more where a chat has no value of its own and the file a project line, which costs one `git remote get-url origin`, and 0.4 s where that git does not answer: the menu then says `default`): a letter typed in that gap reaches the pane, which the old binding (a `display-menu` run by the key itself) did not have. tmux cuts a menu that is taller than the window (the client's rows less its status line) minus its two borders
  (probed on 3.8: on a client of 24 rows with no status line 22 rows are drawn whole, 23 or more without the bottom border and the rows past the 23rd, with a status line 21 are whole, and the keys of the cut rows still work), so where the headings are what does not fit, they are left out and the entries are the same, then the separator in front of `send Ctrl+Space`, then the Chat section's done switch (on a client of 25 rows it is the separator that goes; tabrail's own entries are 23 rows and show whole on a client of 25 rows, of 26 with a status line; without the switch, the menu as it was before it, they are 22 and show on 24, on 25 with a status line; each line of your Tools needs a row more, so none fits there, and the menu is then cut, with a message of how many rows it needs); where not even that fits a note says how many rows it needs. Nothing here edits your tmux-menu.conf:
  the change is yours (vmConfig): the binding above in place of the `display-menu`, `@tabrail_menu_extra`, and your own entries moved into that file. `test/tabrail-menu-test` compares every entry with the old binding's text, drives the
  keys through the outer server (Ctrl+Space, the letters, a broken Tools line) and, where `$TABRAIL_VMCONFIG` or `~/Dev/vmConfig` has `tmux-menu.conf`, compares each letter that file still has with the generated entry (read only).
  After your change `test/tabrail-panes-menu-test` skips (the file has no pane entries) and `test/tabrail-menu-test` runs the same `v b k p` from the generated menu. The keys page is `?` (Keys, below). The Chat entries are greyed (a name that starts with `-`, no key works) where the tab has no Claude or the chat menu is off (the settings page's row), and the first three also where the gate is off (`gate off` in the settings file; the done switch, `4`, is no part of the gate and stays), the third saying which; `Review` is greyed too where its row is off, lazygit is not on PATH or nothing waits. The right-click menu and Alt+r do not check the gate row (see Chat gate below), this one does. They read what the hooks read for the folder of the chat's pane, so a pane's value, a project's line and the global value come out as `tabrail-gate value` gives them there (a command that pushes from another folder is judged by that repo's line) (`test/tabrail-menu-test-chat` compares them, and the chat with the pick's), and a press runs `tabrail-gate set` as your menu, never through a chat.
- Settings (`tabrail --settings`, `tabrail-settings`): Alt+i, or Settings… in the menu of the sidebar's empty space, opens a page in a popup of the chat
  gate's features and of tabrail's commands (`_bmad-output/specs/spec-chat-gate`: the page and the file come first, so a row's setting is kept
  and does nothing yet where its feature is not shipped). Alt+i is a root key set in `tabrail-keys.tmux`, free of zsh's bindings and the dashboard's
  Alt+v, Alt+e and Alt+o: change it there. Rows: `Push gate` with its two defaults under it (`push default` and `merge default`, which Enter cycles
  `blocked`, `once`, `allowed`), `Chat menu`, `Review`, `Status marks` (`dots` or `shapes`, Enter cycles; it needs nothing), `Agents list` (on or off, on by default: the agents block of the sidebar, below) and the four theme rows `Theme`, `Light theme` and `Dark theme` (Enter cycles the five names) and `Auto switch` (`off` or `on`, off by default), which say `after a restart` or `when Auto is on` (Themes, below), and `Notify` (`off`, `message`, `bell` or `desktop`, off by default, Enter cycles; the hub reads it at each change, so no restart; the value `desktop` says `needs notify-send` where that is not on PATH and does nothing then, message and bell need nothing: Notifications, below). The popup is `-h 30` (`tabrail-settings`): a terminal of fewer rows cuts the page's lines from the bottom in the worst case (the keys line first, then the `To fix:` lines), and the page's own test reads that number from the script A feature is `on`, `off` (Enter or Space switches it) or `off` with what it needs: `needs jq`
  and `needs lazygit` (not on PATH), `needs hook in settings.json` (no `tabrail-gate check` in `$CLAUDE_CONFIG_DIR/settings.json`, else
  `~/.claude/settings.json`: a text match, nothing is parsed, and only that user-level file is looked at, not a project's or a `settings.local.json`; the page takes PATH and these variables from the popup, tmux's own environment, as the hook will take its own); the line `To fix:` under the rows names the command (`tabrail-gate setup`, which prints
  the entry and never writes it), and a key does nothing on such a row. The page never edits settings.json or a git config. Below the rows the
  options of tmux.conf are listed read only with their value or `not set` (`@tabrail_ci`, `_git`, `_backup`, `_conn_ctl`, `_egress`, `_reader`: read
  once when the page opens, no key changes one, and a panel's built-in default is not shown). Up and Down or `j` and `k` move over the rows, `q` and Esc leave.
  The page says that the gate is not a security boundary: `git push --no-verify`, `gh api`, an MCP tool or changing the setting itself get past it.
  The settings file is tabrail's own, `$XDG_CONFIG_HOME/tabrail/settings` (else `~/.config/tabrail/settings`; `TABRAIL_SETTINGS` names another path and wins, as `TABRAIL_SSH_CONFIG` does for the ssh config: for a test; it also points the gate at another policy file, which the speed bump does not see: `TABRAIL_SETTINGS=/tmp/f git push` and `echo … > "$TABRAIL_SETTINGS"` are of the class it is no boundary for), made by the first change and kept over a
  tmux restart: one `key value` per line, `gate`, `menu` and `review` with `on` or `off`, `push` and `merge` (the global defaults) with `blocked`, `once`
  or `allowed`, and `project URL PUSH MERGE` lines (a repo by its origin URL) for the project defaults. The last line of a key wins, blanks and a CR at
  either end are nothing, a blank is a space, a tab or a CR, a value a key does not know reads as its default (`on`, `blocked`) and its line stays, and a line it does not know (a comment,
  a `project` line, a key of a later version) is kept as it is on every write; a write changes its key's line in place or appends one, through a
  temporary file in the same folder and a rename, and one that fails (the row says `write failed`) leaves the file as it was. A write reads the file again first, so a hand edit made while the page is open is kept, and a file that is not UTF-8 or cannot be read is never written (the row says so); a symlink to the file is written through and the file's mode is kept. The page writes it, and so does `tabrail-gate project` (a `project` line, below); a line by hand is read the same, the URL as written (`settings_project` compares it exactly: no case, `.git` or `https` against `ssh` is made alike);
  `tabrail-settings-read` (bash, sourced by the gate's scripts) reads it with no fork: `settings_get KEY DEFAULT [VALUE…]`, `settings_project URL push|merge` and `settings_project_named OWNER/REPO push|merge` (the gate's, for a repo that is only named: the page has no use for it) and `settings_any_project` (whether the file has a `project` line at all: the menu looks up a repo's origin only then)
  answer in `REPLY`. `test/tabrail-settings-test` opens the page by its real key and compares the page with the bash reader on one file.
- Chat gate (`tabrail-gate`, spec `_bmad-output/specs/spec-chat-gate`): what a Claude chat may push or merge. The PreToolUse hook `tabrail-gate check` refuses a chat's
  `git push` and `gh pr merge` (and the forms below) with exit 2 and a reason on stderr that Claude reads: that pushing, or merging, is blocked for this chat, and to commit and
  leave it to the user, who reviews and does it themself; it never says how to change the setting. Each chat has its own value for a push and for a merge, `blocked`, `once` or
  `allowed`, the pane options `@gate_push` and `@gate_merge` on the chat's Claude pane (never `@claude*` or `@pclaude*`), read at every call, so a change takes the next call and a
  tmux restart, a restored pane or a new pane has none. The value in force is, in order: the pane's option (any other text reads as not set), the project's line in the settings
  file (`project URL PUSH MERGE`, URL the repo's `origin` as `git remote get-url origin` prints it: every clone and worktree of a repo is one project), the file's global `push` or
  `merge`, `blocked`. `tabrail-gate value push|merge [PANE]` prints it (for the repo of the current directory; `$TMUX_PANE` unless a pane is named, none outside tmux, which then
  skips the first step), `tabrail-gate set push|merge blocked|once|allowed [PANE]` writes the pane's option and tells the sidebars to redraw, `tabrail-gate project PUSH MERGE`
  appends `project ORIGIN PUSH MERGE` for the repo of the current directory (the folder made, no other line touched, the last line of a URL wins so an append is the change,
  printed; exit 1 and one stderr line, nothing written, for a repo with no origin, an origin URL with a blank, a password or a token in it, a value that is none of the three, or a settings file the page
  would not write either), and `tabrail-gate setup` prints the hook's entry as JSON for the `hooks` of your Claude `settings.json`, with the command `DIR/tabrail-gate check`
  (nothing edits settings.json or a git config: wiring it is yours, and the settings page counts the gate as wired where that file holds the text `tabrail-gate check`). The
  forms `check` counts (`tabrail-gate-words` and `-forms`, no fork): `git push` in any spelling (`git -C DIR push`, `git -c k=v push`, `--force`, `--delete`, `--tags`, `--mirror`, a delete as
  `origin :branch`, and `--dry-run`, as git 2.56 runs the pre-push hook for it too), `gh pr merge` (also `--auto`), `gh api` with a PUT to a path ending `/merge`, `glab mr merge`,
  one after `;`, `&&`, `||`, `|`, `&`, a newline, `$(…)`, a backtick or a parenthesis, after `cd DIR &&`, `bash -c '…'`, `sh -c`, `eval`, `VAR=x` and the wrappers `env`, `sudo`, `time`, `command`, `nice`, `timeout`,
  `xargs` and their options (`sudo -u root git push`, `env -u CLAUDECODE git push`), with a redirection in it (`git push>log`, `2>/dev/null git push`) or a quote or backslash in a word (`git pu''sh` is a push). A command is cut
  into words and the first one that is no wrapper decides, so `git status`, `git pull`, `git merge`, `git stash push`, `gh pr view`, `gh api` with no PUT
  and `echo "git push"` are not counted, while text a parse cannot tell from a command, a heredoc that names `git push` on a line of its own, is (a false refusal is allowed, a missed
  push is not). Which repo a form runs in matters where no chat value is set: every directory a push or merge runs in is judged by its own project line (`git -C DIR`, `cd DIR`, `pushd` and `popd`, a `( … )` keeping its `cd` to itself, the JSON's `cwd`) and the strictest decides, a `cd` or `pushd` to a variable, a `$(…)`, `-` or `~user` (a `pushd` with none or `+N` too) and a `git -C` with such a word run in no directory the parse can name: they are judged by the global value and by the line of the directory the command was in (a `once` is not spent, and the strictest of the two decides: a false refusal is allowed, a missed push is not). An absolute `cd`, `git -C /abs/path`, the end of a subshell and a `popd` that matches a `pushd` make the directory readable again (the doubt of a subshell or a `popd` goes with it; an absolute `cd` after it leaves the old directory judged too), a relative `cd` after it is not, and an explicit repo, `-R X`, is judged by its own line: `cd "$(git rev-parse --show-toplevel)" && git push` is refused wherever the global value or the project line says blocked, so run it in the repo's own directory or as `git -C /abs/path push`; an empty word (`cd ""`, `git -C ""`) is such a directory too, and `""` is a word, so `--body "" -R X` still names X and `"" git push` is no push, and a merge that names its repo (`-R X`, `--repo X`, `--repo=X`, `-RX`, a PR or MR URL, `gh api repos/O/R/…`, `GH_REPO=X`: a URL or an endpoint is the first word of that shape that is no option's value, and the value of `--body`, `-t`, `-f` or any other option that takes one, by the tables of `gh pr merge --help`, `gh api --help` and `glab mr merge --help`, names nothing; an option those tables lack takes the next word, and a URL or `repos/…` path there is judged as well as the directory, the strictest decides, as two merges) is judged by the project line whose URL ends in `/O/R` or `:O/R` (`settings_project_named`: the last two path parts of X, any case, `.git` and a trailing `/` dropped, so `https://h/O/R.git` and `git@h:O/R` both match and `xO/R` and `O/R2` do not; the last line with a valid value), else by the global value, as where no name can be read (`--hostname`, `GH_HOST`). Nested four deep (`bash -c` in `bash -c`, `eval`, `$(…)`) counts as a push and as two merges (a `once` is refused, not spent). A merge in a `for`, `while` or `until` (also one that starts on a line of its own, and through a nested `bash -c`), behind `xargs` or in the body of a function (`f() { … }`, `function f { … }`, `f() ( … )`; a plain `{ … }`, an `if` and a subshell are one, and a body that is never closed runs to the end of the command) counts as two (loops nest; a `once` is refused, not spent), and one that has `GH_REPO=` in front of it names its repo. Not seen: an alias, `--git-dir`, `GIT_DIR`, an exported `GH_REPO`, `popd -n` and any other `popd` with an argument, a `popd` in a pipeline or in the background, a `pushd` inside a subshell or a function body (the directory stack is one for the whole command), a `$(…)` in a `while` condition, an empty pair of quotes in a quoted `$(…)` that is next to a redirection with a digit, a backslash escape or an unclosed quote (`"$(gh pr merge 5 --body ""2>/dev/null -R x)"`), a `(` that is no `$(` before it, a `)` in the text of a quoted `$(…)` before an empty pair of quotes (`"$(gh pr merge 5 -t 'x)' --body "" -R o/r)"`: the empty word is then not seen and the `-R` is read as the body's value), a `$(…)` that ends the word before the command it belongs to (`gh -R $(…) pr merge 5`, `git -C $(…) push`, `git -C $(pwd)/sub push`: the `pr merge`, the `push` and the rest of the word land after the `)`, in a command of their own), a function's call (a body that changes the directory leaves the directory it ends in to be judged as well as the one it was defined in, for every push and merge after it, whether it is called or not; only the directory it ends in is kept, as it is, and a relative `cd` or `git -C` after it is not joined to it, it moves the tracked directory only), a function defined after `then`, `else` or `do` on the same line, a lone `}` line of a heredoc and the `)` of a `case` pattern (they end a function body or a subshell early, as a `done` ends a loop), the host and the parent groups of a repo (a named repo is its last two path parts), a `cd` that is conditional, piped, in the background or in backticks (`cd X || git push`: it replaces the directory the parse follows, so the push is judged where the chat was; the pre-push hook still sees it), an unclosed quote in the text of `bash -c` or `eval` (its lines are split without quote rules), text nested deeper than four levels (counted as a push and two merges, but not looked at for `tabrail-gate set`, `project` or `review`), a push to a URL that is not
  the directory's origin (judged as the directory's project), a script that pushes inside, `find -exec`, a shell that reads its commands from a pipe (`echo 'git push' | sh`), a quote that runs over a newline: the git side (below) catches a push inside one. `once` lets one merge through (the hook sets the pane's
  option to `blocked`, never unsets it, in the same one tmux call that read it, so a push or a merge costs one tmux call at most (a command with several, one per kind and repo; a refusal adds one more, the mark of what waits, below); a project's or the global `once` is spent on the pane
  the same way, and only where nothing else in the command is refused) and then refuses; a command with two merges and a `once` is refused and spends none; a `once` with no pane to spend it on is `blocked`; a push's `once` is let
  through and kept for the pre-push hook (the git side below spends it); a pane that tmux cannot answer for (no such pane, no server) reads `blocked`, whatever the file says; the usage error of `tabrail-gate` is exit 1, never 2 (to a hook that is a refusal). Order of `check`: the gate `off` in the settings file lets everything through (no jq, no tmux), no `jq` is exit 1 and one stderr line for
  every Bash call of every chat (Claude Code shows it, nothing is refused: the gate is open and says so), then a text match without jq (a call with neither `push` nor `merge` in
  its JSON exits 0 at once), then one `jq` call; JSON that cannot be read is exit 1 and one line, a tool that is not Bash is exit 0. A pane's value is read as a tmux format, so a global
  `@gate_*` of your own tmux.conf would be inherited by every chat (nothing of tabrail's sets one). `check` also refuses a command that changes the gate (exit 2 and `tabrail-gate: changing the gate is left to the user.`, whatever the chat's value is, not where the gate is `off`): `tabrail-gate set`, `project` or `review` as a command word (any path, quoted or not: the review opens lazygit without `CLAUDECODE` on your terminal, which tabrail starts and a chat does not start by itself: `tmux run-shell` or `display-popup` of the same, `tabrail-gate-pick` and a script pass it, as they pass `set`), `tmux set`, `set-option`, `setw` or `set-window-option` with an `@gate_` option, a redirection (`>`, `>>`) to a word that holds `tabrail/settings`; `tabrail-gate value|setup`, `cat`, `tmux show -p @gate_push` and text are free (`tabrail-gate-self`). A speed bump and no boundary: an editor tool, `sed -i`, `tee`, a script or another program pass it. The gate is not a security boundary (the settings page says so): `git push
  --no-verify`, `gh api` with other flags, an MCP tool, a shell Claude starts with `env -u CLAUDECODE` or changing the setting itself get past it. `test/tabrail-gate-test-forms` (no
  tmux server: each form, each non-form, the refusal's text, no jq; `-gaps`: a directory the parse cannot read, which repo a merge names, a function body, and that the parse forks nothing) and `test/tabrail-gate-test` (+ `-more`, `-dirs`, `-deep`, `-gaps-once`: the values of two chats, once (also in a function body and for a URL after an option the tables lack), the project line and a worktree, a restart, a merge nested over four levels, a chat's `tabrail-gate review`,
  `project`, `setup`, the settings page on the real `setup` output) run it on a throwaway server and scratch repos with a local bare remote.
- Chat gate, the git side (`tabrail-gate-hooks/`, `tabrail-gate-prepush`): what the hook above does not see, a push inside a script, an alias or a form its table lacks, is caught where git runs
  `pre-push`. `tabrail-gate setup` also prints three `env` pairs for the Claude `settings.json` (`GIT_CONFIG_COUNT=1`, `GIT_CONFIG_KEY_0=core.hooksPath`, `GIT_CONFIG_VALUE_0=…/tabrail-gate-hooks`, which must be a checkout that stays as it is: git runs no hook at all where the folder is gone, and `setup` refuses where it has no executable `hook`; git 2.31 or newer):
  they reach git in Claude's processes only, never a git config file of yours (where your `settings.json` env already sets `GIT_CONFIG_COUNT`, number these pairs after yours (KEY_N, VALUE_N) and raise the count: the lookup of a repo's own folder below does not see a pair of yours, so a `core.hooksPath` set that way is not honoured), and a tool that reads `core.hooksPath` there
  sees our folder (`pre-commit install` refuses). `core.hooksPath` replaces every hook of a repo, so the folder has one entry (a link to one dispatcher, `hook`) for each of the 25 hook names of githooks(5) (git 2.56) whose absence is the same as a hook that succeeds (no link for `push-to-checkout`, `proc-receive` and `fsmonitor-watchman`, which differ; a name git adds later has none): it finds the repo's own
  hooks folder with the override unset (`git rev-parse --git-path hooks`, which honours a `core.hooksPath` of the repo's own), runs that repo's hook, if it is an executable file, with the same
  arguments, stdin and exit status (a repo that sets our folder as its own is skipped, not looped on), and for `pre-push` then the gate. The repo's own `pre-push` runs first and its refusal stands
  whatever the gate says. The gate acts only where `CLAUDECODE` is `1` and the push has a ref line to send (an up-to-date push runs the hook with an empty stdin: it passes and a `once` stays),
  and not where the gate is `off` in the settings file: the chat's push value (the pane's option, the project's line by origin, the global value, `blocked`; `$TMUX_PANE` as the pushing process has it,
  none without it) blocked refuses with the reason (exit 1, the commit stays, the remote is unchanged), `once` lets one push through and is spent here (after the repo's own hook passed; a dry run
  with changes cannot be told from a push and spends it, a push the remote then rejects has spent it too; with no pane to spend it on it is blocked), `allowed` lets it through. A missing library fails open with one stderr line.
  The `once` is spent per hook run, not per `git push`: a push that runs the hook more than once (`--recurse-submodules=on-demand`, a remote with several push URLs, a remote group) spends it on the first and refuses the rest. The project's line is the origin's, whichever remote is pushed to. The hook asks tmux from the pushing process: where the process cannot reach the tmux socket (a sandbox), a chat that has a pane reads `blocked`, whatever the file says (the same fail-closed rule as the PreToolUse hook).
  Not caught: `git push --no-verify`, a push with `CLAUDECODE` unset (`env -u CLAUDECODE`) or with the override unset or replaced (`env -u GIT_CONFIG_COUNT`, `git -c core.hooksPath=…`), `git send-pack` and a push through `gh api`, a push from your own shell (a command you run with `!` in a chat is Claude's process: it is gated); a server-side hook of a local remote runs as it does without us (git does not hand the override on). Cost: bash and one
  `git rev-parse` per hook git runs, about 4 ms each: a commit under Claude's env takes about 50 ms instead of 6 (it runs about ten hooks, `reference-transaction` three times), a push about 20 ms more.
  `test/tabrail-gate-test-git` (+ `-more`) runs git with that env in scratch repos with a local bare remote, on a throwaway tmux server for the chats' panes.
- Chat gate, the menu and the key (`src/menu/chat.rs`, `tabrail-gate-pick`, `tabrail-gate set KIND unset`): the right-click menu of a tab whose pane runs Claude gets, after its own entries, eight more, a separator before each of `Push` and
  `Merge`, each `blocked`, `once`, `allowed` and `default (X)`, keys 1 to 8, the chat's current value ticked (`✓`). `default` is where the chat has no value of its own (a new pane, a restarted tmux server, after `unset`): X is what the
  hook resolves for it (an approximation: for the repo of the chat pane's directory, where the hook goes by the directory of each command, its `cd` or `-C`, or the repo a merge names), the project's line of the chat's repo (its origin, `git remote get-url origin` in the pane's directory) else the settings file's global value else `blocked`. A frame never waits for that `git`: it starts a thread that runs it, for every Claude tab's directory that has no answer or one over a minute old, and that wakes the sidebar's own loop once if an answer is new or changed (the next frame writes the menu files again; the thread asks tmux nothing); the old answer stays in the menu meanwhile (also when `git` gives none in 2 seconds), and until a directory's first answer the entry says `default` with no parenthesis, never a guess. An entry runs
  `tabrail-gate set KIND VALUE PANE` (`unset` takes the pane's option away, the way back from a merge's once that left `blocked`) for the tab's chat: the only Claude pane, else the pane `@claude_multi` names, else the first; the sidebar
  reads the chat's `@gate_push` and `@gate_merge` with the frame's one `list-panes` (two more fields), the file once per write, so no tmux call is added to a redraw, and `tabrail-gate set` asks the sidebars to redraw. A tab with no Claude,
  the dashboard and a settings file that says `menu off` (the settings page's `Chat menu` row) get none, and so does a window shorter than 22 rows (tmux shows no menu taller than its terminal: Rename and Close stay, Alt+r has the eight); the entries do not check the `Push gate` row: with the gate off they set values that nothing reads. After them, behind a separator, comes the done switch (look story 5, `src/menu/chat/done.rs`): `Tell me when it is done: on` or `off`, key `0`, the chat's pane option `@notify_done` (the same pane as Push and Merge, read with the frame's one `list-panes`, one more field: `off` reads off, anything else on). A press runs `set-option -p -t %N @notify_done off` (`-pu` from `off`: an absent option is on) and asks the sidebars to redraw; it needs a window of 24 rows (25 where the Review entry is there too) and is left out of a shorter one, the others as before, and it does not depend on the `Push gate` row (a tab with a mark has Review in the 24th row and the switch from 25; Alt+r's chooser has none). The hub reads the option (Notifications), and it does nothing while the `Notify` row is off. The option is a pane option: a tmux restart or a restored pane has none, and it stays on the pane for the next Claude run there. **Limits:** the entry reads and writes the chat's own pane, while the hub reads every pane of the window, and what a pane inherits from its window or the global option; so an `off` on another pane of the tab (a tab of two Claudes whose chat changed, or one set by hand) keeps the done note away while the entry says `on`; and an `off` the chat's pane has from its window or the global option (by hand; tmux reads it on every pane of the window, probed on 3.8) makes the entry say `off`, and a press to `on` (`-pu` on the chat's pane) changes nothing, the entry still says `off`. Take such an option away by hand (`tmux set -pu -t %N @notify_done` on the other pane, `tmux set -wu @notify_done`, `tmux set -gu @notify_done`). Alt+r (a root key set in `tabrail-keys.tmux`, the last Alt letter nothing else uses: it takes Alt+r from every pane, readline's `revert-line` too, so unbind it after `tabrail.tmux` if you need it) opens a numbered chooser
  with the same eight for the current tab's chat (it looks up what `default` is in a process of its own, `git` too, and lets it go after 0.4 s: a slow git leaves `default` plain, the chooser is never held up); on a tab with no Claude, or with `Chat menu` off, it says so on the client and sets nothing. `test/tabrail-gate-test-menu` does a real right click through the outer server, `test/tabrail-gate-test-slow` the same with a `git` that takes 1.5 s.
- Chat gate, what waits (`gate_wait` in `tabrail-gate-resolve`, `src/model/wait.rs`, `row.rs`, `src/agents/rows.rs`): at a refusal, by the PreToolUse hook and by the git side's `pre-push` alike, `tabrail-gate` counts the commits no remote ref has
  (`git rev-list --count HEAD --not --remotes`) in the repo of the command (`-C DIR`, `cd DIR` or the hook's `cwd`; the `pre-push` hook is in the repo already) and writes the chat's pane option `@gate_wait` as `COUNT;REPO`, REPO the repo's top directory, and tells the sidebars to redraw
  in the same tmux call: a refusal costs that one call more than the decision, and a `git` count and a `git rev-parse`; a count of 0 unsets the option, a refused merge writes `merge;REPO` (a mark without a count; the cwd's repo where the merge only names one), a later refusal overwrites,
  nothing polls a repo, and a push that goes through (your own, or an allowed chat's) leaves the mark where it was: it is the last refusal's, one slot for pushes, merges and repos alike, and goes with a tmux restart or the pane (the review, next bullet, counts again). The count is of `HEAD`, whatever ref the push names (a repo with no remote-tracking ref counts its whole history). Where `git` cannot count (no commit yet, a bare or no repo, no pane, no answer in 2 seconds each for the top and the count) or the repo's path ends in `;` (tmux would read the end of a command) or holds a control character, nothing is written and the old mark stays; a
  command that is let through writes nothing. The sidebar reads the option with the frame's one `list-panes` (one more field, kept on the chat's pane as `Tab::chat` picks it, so in a tab of two Claudes the row follows the winner and the other chat's mark is its own, and none for a pane that no longer
  runs Claude; strict as `@progress`: `COUNT;REPO` with a count above 0, or `merge;REPO`, anything else is none) and `row.rs` draws `⇡2` (`⇡+` from ten, `⇡` for a merge) in the colour of `● waits` in front of the status, after the progress mark and before the count of panes and the
  program, only where the name keeps its 8 characters (a narrower row has none). The dashboard's agents panel says `push blocked, 2 commits` (`1 commit`, `merge blocked`, the exact count) after that agent's topic, which gives way down to its first 8 characters, a note that does not fit then ending in `…`; the order of its rows and the
  widths of its columns are those of a panel with no mark. Rows stay one line, and a tab with no option draws and lists byte for byte as before. `test/tabrail-gate-test-wait` (+ `-more`) is refused pushes and merges of a chat's pane on a throwaway server with the real sidebars and the dashboard.
- Chat gate, the review (`tabrail-gate review`, `tabrail-gate-review`, `src/menu/chat/review.rs`, `tabrail-gate-pick`, `src/agents/select/review.rs`): a tab whose chat has a mark (above) gets the menu entry `Review (2)` (`Review` for a merge's mark: it has no count) after the gate's eight, key 9 (a window needs 23 rows for it, 22 for the eight, and a shorter one leaves it out), a ninth choice `9. Review (2)` in Alt+r's chooser, and in the dashboard's agents panel `r` on the selected row that has a mark (Enter and a click switch to the tab as before; no other key of the page pushes, merges or reviews: this one is the exception to the dashboard's rule that it does not act on a repo). All three run `tabrail-gate review PANE CLIENT`, which reads the pane's `@gate_wait` itself (as strictly as the sidebar does: a REPO from menu text is never trusted) and opens `display-popup -c CLIENT -B -E` in REPO running `env -u CLAUDECODE lazygit -p REPO` as words of their own, never one shell string: tabrail starts lazygit, a chat never does (`check` refuses a chat's `tabrail-gate review`), and a push you make in it runs the pre-push hook without `CLAUDECODE`, as yours. The dashboard's panel passes no client (its hub's client has no screen) but its window, and the script takes the terminal showing it, the last active; with none, or a call with no client and no window, nothing opens and a message says so. When the popup closes (`display-popup -E` from a `run-shell -b` returns then, so the recount comes after the program) the commits no remote has are counted again: 0 unsets the option, more writes the new count (a merge's mark too, which becomes a count: the review recounts commits only), and the sidebars redraw; a popup you close with the commits still there leaves the count as it is. A repo that is gone unsets the option and says so on the client; a chat that is gone, a pane with no mark, `Review` switched off in the settings page and no `lazygit` on PATH say so too and start nothing, and none of them is an error status (`run-shell` would show it in a pane). The entry is there only where the row is not off and `lazygit` is on PATH, which the sidebar asks the file system for once a minute at most, and only while some tab has a mark (never per frame); a tab with no mark has no entry and its menu is byte for byte as before. Nothing polls, and nothing pushes for you. The sidebar's look for lazygit and the script's (`command -v` in the tmux server's environment) are two looks: where their PATHs differ the entry can show and the script then say `lazygit is not on PATH`. lazygit runs `git` in the chat's repo as you, so a hook or a config key the chat wrote there runs too (the gate is a speed bump, and a chat can run commands as it is). A message's text is a tmux format, so the script doubles `#` and `%` in what it says (a repo's path); a path that ends in `;` is no mark for the review (tmux would end the popup's command there). `test/tabrail-gate-test-review` (+ `-more`) does it on a throwaway server with a fake lazygit (never the real one): a real right click and key 9, Alt+r's ninth choice, `r` in a real dashboard, the popup's arguments, directory and environment (the server's own has `CLAUDECODE` and the git hook's pairs), her push through the hook and the chat's own refused, the recount after a whole, a partial and no push, a merge's mark, a repo that is gone, a path with a space and a `#`, no lazygit, the row off, no mark.
- Dashboard (`tabrail-dash`): Alt+v from any tab opens the session's one dashboard tab, named `dashboard`
  and pinned as one row of the sidebar's own (below), with the sidebar and the reader bar as any tab has them and five panels (agents,
  CI and git over connections and backup, half the page's width each) laid out as `_bmad-output/specs/spec-dashboard-trim/trim-layout.md` shows, the keyboard in
  the agents panel (no key of the page pushes, merges or reviews, but one: `r` on an agents row whose chat has a mark opens the chat gate's review in lazygit, below, the one exception to the dashboard's rule that it does not act on a repo); the same key in the dashboard goes back to the tab left. Alt+e moves the keyboard to
  the next panel (agents, CI, git, connections, backup, agents), also out of a program that swallows every key, as tmux does
  it before the pane sees the key; in any other tab it goes on to the pane, and so does Alt+o (a panel takes the whole
  page, below). All three are root keys (the prefix may be None) set in `tabrail-dash.tmux`, the page's one place to change them. A dashboard that was open when the system panel went (release 2026-12-24) keeps that sixth pane until `tabrail-tmux restart` closes it (the others keep what the layout then has) or the dashboard is closed (kill its tab) and opened again with Alt+v, which makes five panels; a restore of a save made with six brings back five.
  `tabrail-dash-panel` is a stand-in
  that shows only its name and what it was told: a panel runs it where the binary is older than its mode (pulled, not
  built yet) and `tabrail-dash-test` uses it for the keyboard checks of the CI, git, connections and backup panels. A panel is told it has
  the keyboard with ESC [ I and that it lost it with ESC [ O, sent by a hook (`window-pane-changed`,
  guarded by `@dash`) to panels with `@dash_told`, so a panel can show its `❯`: on every change of the active pane, so a panel that
  did not move is told ESC [ O again (it is a state, not an event). The window option `@dash`
  marks the tab: no todo corner in it, panels are the tab's own panes (the tab closes when the last one
  does, Alt+0 never counts them). Resurrect saves no option and brings a panel back as a plain shell, so
  its save hook (`tabrail-resurrect.tmux`) writes where the panels were (`tabrail/dash` beside the groups
  file) and the end of the restore marks the window again and respawns each panel in place, only a pane
  that restore made (one older than `restore.sh` is the user's own); a second
  dashboard (a key pressed during the restore) is closed by `tabrail-tmux ensure`. `tabrail-tmux restart`
  renews the panels (a dashboard made before the connections panel existed keeps its three until it is closed and opened again; the grow
  rules work for it as for any panel that lost its neighbour).
- Agents panel (`tabrail --agents`, the dashboard's first panel): a row for every Claude Code tab of the session,
  the chat's mark (below), the state text of its sidebar row (the session record's correction included; the one difference: an idle Claude in a pane that is not active
  keeps its `◇` here, where the row gives way to the active shell's `⏱`, `✗` or `✓`), then its group and topic, in
  Alt+0's order: waiting longest, done or failed oldest first (`@claude_waits`, none last), working, idle; rows sit
  in the tier they read, so a tab the session record corrects (`⧉ agents`, `◇`) is in that tier while Alt+0 goes by
  the state the hook wrote. `j` and `k`, the arrows or the wheel move the selection, `❯` while the panel holds the
  keyboard; Enter or a left click on a row shows that tab, and in a tab of several panes gives the keyboard to its Claude as Alt+0 does (a right click does nothing); `r` on a row whose chat has a mark (the note after its topic) opens the review in lazygit on the terminal that shows the page (the chat gate's review, above), and on a row with none does nothing. A change shows within a
  second (it asks tmux twice a second while shown), the selection stays on its tab as the rows reorder, and a
  hidden page draws and ticks nothing. It dials the session's hub like a sidebar (no control client of its own) and is
  no sidebar: no `@sidebar`, no sleep named as the binary, so a restore brings no second one.
- Chat marks (`src/look/class.rs`, look story 1): every Claude chat has one of five classes and one mark in front of its row in the agents panel (`● ● waits`: the
  mark, then the state text, which is the sidebar row's and unchanged). A pure function over what the sidebar already knows, the state machine only read: **needs you**
  (`waiting`, or a refused push or merge, `@gate_wait`, whatever the state), **working** (a turn in progress, also the `⚙ shell` and `⧉ agents` the session record says), **done**
  (`done` and `@finished`, below), **idle** (`idle`, `◇`, a chat with no state yet), **failed** (`failed`). The class is of the chat, so what the shell next to it does (a long
  command, a failed one, its `✓`) is not read, except `@finished`, which is the window's (below); a chat with no state yet reads idle even where its row shows the shell's `⏱`.
  A tab with no Claude has no class (a crashed Claude's leftover `@claude` too). By default a dot `●` in the class's colour (needs you
  red, working yellow, done green, idle grey, failed peach: the palette key `failed`, only this mark's, `TABRAIL_PALETTE` may set it); the settings page's `Status marks` row
  (`marks` in the settings file, `dots` or `shapes`) gives each class a glyph of its own, `◆` needs you, `▶` working, `✓` done, `○` idle, `✗` failed, in the same colours. The
  sidebar's own rows are untouched, and the order of the agents panel is as before (a refused push on an idle chat sits in the idle tier with a red mark and its note). The panel reads
  the settings file on each draw (a file, no tmux call). Not seen: **done shows only where `@finished` is set**. `@finished` is the window's mark of a shell command of 10 s or more that ended
  out of sight, in any pane of it (tabrail.tmux clears it when you switch to the tab), so in a split tab a done chat reads done when its neighbour's long command ended, whoever finished; Claude's hook (`tmux-claude-state`, not tabrail's) does not set it when a chat stops: the hub does where a chat goes to done on a tab out of view (Notifications, below), so a chat that finished while you were elsewhere reads done until you look and one that finished on the tab in view reads idle in its mark; its row text says `✓ 4m` either way. The mark and the text's own glyph
  double under the default (`● ● waits` and, with `shapes`, `✓ ✓ 2m`): the text is left as it is. `▶`, `◆` and `○` are ambiguous-width characters: a terminal that draws them
  double wide (or `▶` as an emoji) shifts that row by a column, as for any glyph the width rule `chars().count()` counts as one; the page has no other glyph set.
- The agents block (`src/draw/block.rs`, `src/look/text.rs`, look story 2): under the header line and the dashboard's row the sidebar pins a dim `AGENTS`, a line for each Claude chat, a dim `+N more` where
  the budget cuts, and a dim `PROJECTS` where the blank line before the first group stood; the groups follow as before. A line is ` ◆ name   waits 2m`: the chat's mark (story 1's, dots or `shapes` by `Status marks`),
  the tab's name (lavender and bold on the shown tab, cut to leave the state at least the name's first 8 characters) and its state at the right edge, which is the status text with its own glyph cut
  off, as the mark replaces it (`● waits` is `waits`, `✓ 2m` `2m`, `⚙ shell 1m` `shell 1m`; a working chat's `✎` or `…` goes too; one place does it, `look/text.rs`, pinned for every state; the sidebar's tab rows and the
  agents panel keep their text byte for byte, so the doubled glyph of the panel stays). A waiting chat reads how long it has waited, from `@claude_at` (the hook writes it whenever it enters a state; `@claude_since` is
  the turn's start, so a chat that worked 20 minutes and waited 1 reads `waits 1m`; none where it is empty or in the future); a chat with no state yet says nothing (not the shell's `⏱`). A chat with a refused push or merge
  (`@gate_wait`) has a second dim line under it, `push blocked, 2 commits`, in the same row. The order is the classes of story 1: needs you (waiting or a refused push), failed, working, done, idle, inside a class
  `@claude_waits` oldest first (none last), then window order; **this is not the agents panel's order on purpose**: there done and failed are one tier, ahead of working, and a done chat that was seen is not idle.
  One entry per tab (a split tab: its chat as `Tab::chat` says, the winner of two), none for a tab with no Claude. The block takes at most a third of the pane's lines, headings, notes and `+N more` included
  (20 rows: 6 lines, 30: 10): an entry and its note go whole or both into `+N more`, which counts chats. With the setting `Agents list` off, a pane under 20 rows or no Claude tab, the sidebar draws what it drew before, byte for byte
  (the pinned tests, unedited, and `src/draw/block/tests/screen.rs`). Every line of an entry, its note too, is a `Row::Agent(window)`: a left click shows that tab and gives the keyboard to its Claude pane (`select-window`,
  then `select-pane -Z` of the pane `Tab::chat` names: for a tab of one pane too, as the window may remember the sidebar as its active pane; Alt+0 and the agents panel's Enter do not move the keyboard there), a right click opens that
  tab's menu with its chat section, on a heading or `+N more` the empty space's. Nothing in the block drags, and nothing drops on it: a tab or a group let go over a line moves nothing, a ghost does not show over it, and a group's ghost
  never stands above `PROJECTS`. The block is pinned: the list scrolls under it (`Screen.top` counts its lines), the scroll offset, the follow and the wheel are the list's. The settings file is read once a frame, only where a Claude
  tab exists, and shared with the menus (no second read, no tmux call); `TABRAIL_AGENTS=off` in the sidebar's environment hides the block whatever the file says (`test/tabrail-test-lib` sets it, as it moves the settings file: a perf run with the block on
  unsets it, `TABRAIL_AGENTS= CLAUDES=10 GATEWAIT=1 test/tabrail-perf-test 5 75`). Not seen: the done class needs `@finished`, which the hub writes for a chat that finished out of view (Notifications): one that finished on the tab in view is an idle line; a name or state of wide characters is counted in characters (`chars().count()`) as elsewhere; a client
  of fewer than 30 rows opens the settings popup clipped.
- CI panel (`tabrail --ci`, the dashboard's second panel): while the page is shown it runs the command the global option
  `@tabrail_ci` names (`sh -c`) every 30 s (`@tabrail_ci_every`: the seconds, the command is killed with its children at
  two thirds of that: TERM, KILL a second later; and under a `timeout` three seconds past that, for a panel that dies first) and lists what it prints, one run per line, tab-separated: `id`, `name`, `ref` (branch or PR),
  `stage` (may be empty), `start` (epoch seconds), `state` (`running`, `queued`, `passed`, `failed`, `cancelled`) and
  `url`; `id` is unique among the lines (a repeat is dropped); a line with fewer fields, no id, a start that is no number or
  another state is skipped, control characters dropped, and output of which no line is a run (an error page) is a failure. Running runs first, longest first, with `⟳` and the time they have run, counted each second from `start`
  (not from the refresh), then queued (`◌`), failed (`✗`) and passed or cancelled (`✓`, `⊘`) with the result word, for 7
  days from the refresh that saw them finish (one never seen running counts from its start: the format has no end
  time). A command that exits non-zero keeps the rows it does not name and updates those it prints, one that hangs or
  cannot start leaves all: the last row reads `stale` and the age of the last good answer (`stale 2m`, or why there is
  none), `+N more` counts the rows with no room. `j` and `k`, the arrows or the wheel move `❯` (only while the panel
  holds the keyboard). A left click on a row selects it, and a second click on the selected row (not the one that gave the
  panel the keyboard) or Enter opens the run in place: its line on top, its stages under it, one row each with the state
  mark and the time (the running one marked, its time counted), the run's URL on the last row (`stale 2m` there when the
  last read failed, `gone` when the run left the list: it stays open until you leave it); `j`, `k` and the arrows scroll,
  `l` shows the end of the log instead (`j` and `k` scroll through it, and it stands still while you are scrolled back; `l` or Esc back), Esc or `←` goes back to the list
  with the selection kept (in a grown panel Esc is the page's: `←` goes back). A click on a stage does nothing. The stages
  and the log come from the command `@tabrail_ci_ctl` names, read when a run is opened: `CMD detail URL` prints one stage
  per line, tab-separated `name`, `state` (as above, `running` is the current one) and `seconds`, `CMD log URL` the log's
  last lines; the command's words come from the option (split on blanks: no `~`, no `$` and no quotes of their own, tmux.conf
  expands `$HOME` in double quotes), then the verb and the run's URL (`http` or `https`, no blank, no control character) as
  arguments of their own, never through a shell. Both run only while the run is open and shown, one at a time, every 5 s
  while the run is running or queued (once more when it ends), killed with their children at 20 s, when the view is left,
  the page hidden or the panel gone; a failing or hanging one leaves what was read marked `stale`, and for a run that is
  over three failed tries are all there are; the answer comes when the command has ended, 300 ms after its end at the latest;
  output past 4 MiB is no answer, and every escape sequence and control character of a log is cut out whole before it is
  drawn. Without `@tabrail_ci_ctl` the open run shows what the list gave (name, ref, stage, state, the time counting, when
  it started) and `l` says `no @tabrail_ci_ctl (README)`. `r` restarts the selected run (or the open one) if it is over (`passed`,
  `failed`, `cancelled`) and `c` stops one that runs or waits, after `stop NAME? y/n` on the last row (`y` runs it, any other key
  cancels, a move clears it), as `CMD rerun URL` and `CMD cancel URL` of the same command: one at a time (`busy: NAME`), never through
  a shell, 30 s and 15 s in a session of its own that a hidden page does not end, its last line (`restarted REPO RUN`) on the last row
  until the next key, `NAME: failed (code N): …` or `NAME: timed out` when it did not; the wrong state says why (`NAME: still running`,
  `NAME: already failed`) and runs nothing, and the list is read again at once when it has ended, and once more 5 s later (two early reads in an interval at most).
  An open run names its keys in a dim row above the URL row (`src/ci/open/legend.rs`): `l log` (`l stages` in the log's view), `c stop` while the run runs or waits, `r restart`
  when it is over, `← back`, two blanks between them, and only the keys that act: with no `@tabrail_ci_ctl` it is `← back` alone, and with no URL (or one the command is not given) there is
  no `c` or `r`; a run that left the list keeps the keys of the state the list last gave it. It is the first row to give way: a panel of four rows or fewer has the run's line, its body and the URL row only.
  Hidden page: the list's command and the reads of an open run stop (one that runs is killed; shown again, one runs at once), a
  restart or a stop does not (it ends alone, and what was typed into the hidden pane runs nothing). Another
  `@tabrail_ci` forgets the rows, none says so in one line. tabrail fetches nothing: the command does, and keeps its
  own credentials. It dials the session's hub like the agents panel and is no sidebar.
- Git panel (`tabrail --git`, the dashboard's third panel of the top row, beside the CI panel; `src/git.rs`): the CI panel's twin for pull
  requests and unfinished repos. While the page is shown it runs the command the global option `@tabrail_git` names (`sh -c`) every 120 s
  (`@tabrail_git_every`: the seconds, 1 to 86400, else 120; killed with its children at two thirds of that, under a `timeout` as the CI
  panel's) and lists what it prints, one line per row, tab-separated: `kind` (`pr`, `repo` or `stat`), `id`, `name`, `ref`, `state`, `since`
  (epoch seconds), then `url` and `note` if there are any, more fields ignored. A `pr` is `name` the repo, `ref` `#412 title`, `state` `review`
  (waits for her review), `failing`, `changes`, `approved`, `pending`, `open` or `draft`, `since` its creation, `url` its address; a `repo` is
  `name` the directory, `ref` the branch, `state` `dirty`, `ahead`, `behind` or `diverged`, `since` the last commit, `url` its path, `note`
  `3 changed, 2 ahead`; a `stat` is a label (`name`) and a value (`ref`), `PRs` and `3`, which the title row shows as `git  3 PRs · 1 to
  review · 2 dirty` in the source's order. Another kind, a line with fewer fields, no id, a `since` that is no number or a state that is not
  its kind's is skipped, control characters dropped, a repeated id dropped; output of which no line is a row or a count (an error page) is a
  failure, none is an empty answer. Rows: the pull requests first by state (`review`, `failing`, `changes`, `approved`, `pending`, `open`,
  `draft`), then the repos (`dirty`, `ahead`, `behind`, `diverged`), each state oldest first, with a mark, the state word, the name, the text and
  the age counted each second from `since`. `j` and `k`, the arrows or the wheel move `❯` (only while the panel holds the keyboard), a left
  press on a row selects it (as the CI panel's: it only gives the keyboard and never grows the panel), Enter shows the row's URL or path on the
  last row until the next move, `+N more` counts the rows with no room, and `stale 2m` on the last row marks rows while the command fails or hangs,
  as the CI panel's. Hidden page: no command runs and one that does is killed. Another `@tabrail_git` forgets the rows, none says so in one
  line. No git action is done here: tabrail fetches and runs nothing of its own, the command does. It dials the session's hub and is no sidebar.
  A dashboard open before the git panel existed keeps its four panels until it is closed and opened again.
  The default source is `~/Dev/vmConfig/tabrail-git/source` (it lives there, not here; `tmux.conf` sets `@tabrail_git` to it): one `gh api
  graphql` call a refresh with one search each for what concerns you, all `is:pr is:open archived:false created:>=` the day `days` back (30): your own (`author`),
  the ones asked of you personally (`user-review-requested`), the ones assigned to you (`assignee`) and, for each team you name, that team's (`team-review-requested:ORG/SLUG`),
  never the plain `review-requested`, which also matches the teams you belong to. A pull request in several lists is one row; yours keep their state, every other row has
  the state `review` and a note, `asks you`, `assigned to you` or `asks ORG/SLUG` (in that order of precedence, the teams in the order of the config). Your own pull requests older than
  `days` drop out too. The config is `~/.config/tabrail/git` (`TABRAIL_GIT_CONFIG`), no secret: `days=30` (1 to 365, else 30) and `team=org-a/team-a` (up to five; a line that is no `ORG/SLUG`,
  a repeat or a sixth is ignored and said once on stderr); without it 30 days and no team search. Each search takes at most 50 pull requests (a longer list is cut), and a team gh cannot search
  (a typo, no access) can fail the whole call (not verified against GitHub): the panel then says `stale` and keeps its rows until the config is fixed (nothing retries without the teams), and the first
  run shows it. The 8 s limit (`TABRAIL_GIT_TIMEOUT`) now covers up to eight searches in one call: the first suspect if the first start says `no rows yet`. The three searches that are not yours leave out
  your own pull requests (`-author:@me`, GitHub's exclusion syntax; whether its GraphQL search takes it only the first real run shows, and if it does not the whole call fails, `stale`), so one you assigned
  to yourself or that a team owns by a code-owners rule stays yours, with its state, counted under `PRs`; the source also lets yours win if one comes in another list anyway. The note is drawn
  after the title, so a narrow panel cuts it first. Then `git status` (never a fetch, 3 s, eight at a
  time) of the folders of `tabrail-git/repos` (a path a line) or, without that file, of every folder under `~/Dev` with a `.git` directory,
  and the `stat` counts (`PRs`, `to review`, `dirty`, `ahead`). A pull request's id is `owner/repo#N` and a repo's its path, so none shares
  one. A gh that gives no answer (it fails, takes over 8 s, sends no data) leaves its lines and the `stat` lines out, the folders still print
  and the exit is 1: the panel keeps its pull request rows and counts and says `stale`, where an exit 0 would erase them on a down tunnel; a
  partial answer (data with errors) lists what came. `TABRAIL_GIT_ME=login` replaces `@me` in the searches (write it in front of the command in `@tabrail_git` where `@me` is not
  taken), `TABRAIL_GIT_NOW` (epoch seconds) moves the clock of the date for a test, and `TABRAIL_GIT_DEV`, `TABRAIL_GIT_PROXY`, `TABRAIL_GIT_TIMEOUT` (gh, 8 s) and `TABRAIL_GIT_GIT_TIMEOUT` (git, 3 s) move the rest.
  Git runs a folder's own configuration for a status, so the source switches off `core.fsmonitor`, a `gpg.program` for signatures, lazy
  fetches and every transport, and the scan leaves out (a line on stderr) a folder whose config names a filter driver (`clean`, `process`,
  includes followed) or an `lfs.extension`: git-crypt and local git-lfs folders belong in `repos`, whose folders are trusted. Its tests,
  `tabrail-git/source-test` (and `source-test-more`) and `repo-test`, use a stub gh and throwaway repos and never contact GitHub.
- Connections panel (`tabrail --conn`, the dashboard's fourth panel, under the agents panel): every 2 s while the page is
  shown it reads the machine, locally, and lists: the egress pair first (`@tabrail_egress`, `name:port` words, default
  `jump:5050 privoxy:8118`: up when anything listens on the port, red `▼ down` when not), then each Host of the ssh
  config (`~/.ssh/config`, or the file `$TABRAIL_SSH_CONFIG` names; read as text, `Include` is not followed) with a
  `DynamicForward` or `LocalForward`: `▲` up when an `ssh` process names the Host as its destination and holds every
  port it forwards, `◐` degraded when one is not held, `▼` down and dimmed when none runs; then the VPN interfaces
  (`tun*`, `wg*`, `tailscale*`, `ppp*` of `/sys/class/net`, or the dir `$TABRAIL_NET_DIR` names: up when its flags say up and running, else down; not `tunl0`) and the
  interactive `ssh` sessions (any other destination: `ssh host`). Up and degraded rows by name, then the down ones. A
  row reads its mark, name, main port and `up`, `degraded` or `session` with the time its process has run (counted each
  second from the process start; a VPN has none, nor has a listener of another user: `up` alone); the last row counts (`3 up  1 down`) and says `+N more` for the rows with no room.
  `ssh -W` (ProxyJump's helper) is plumbing and has no row: its hop is in the chain of the Host that names it. `j` and `k`,
  the arrows or a left click move `❯` (only while the panel holds the keyboard); Enter or a click shows the row's details
  on the last row until the next move (wrapped at its ` · ` into the rows above when the panel is too
  narrow, and cut where half the panel is not enough: grow it): the hops from `ProxyJump` (`via hop-1`), each forward and whether its port is
  bound, the pid and the age, and for a session also its tab (a pane of the session whose process is the ssh or an
  ancestor of it), which Enter shows too. The scan reads `/proc` (command lines, `stat`, the sockets of `fd`, `net/tcp` and
  `tcp6`) and `/sys` only: it never runs `ssh` (not `ssh -G`, which runs a `Match exec`), connects to nothing, forks nothing
  per tick, and keeps of a command line only its destination: a `-i` path or a token never reaches the screen. Up
  means a process holds the port, not that traffic flows. Hidden page: nothing is read and nothing ticks. It dials the
  session's hub like the agents panel and is no sidebar.
  `u` and `d` take the selected row up or down, for a row that is an ssh host of the config (a tunnel, the egress pair's
  jump host): `u` only where it is down, `d` only where it is up or degraded. A key runs one command the tmux option
  `@tabrail_conn_ctl` names (its words: the program and what it takes first) as `CMD up NAME` or `CMD down NAME`, NAME the
  Host as the config spells it, each word an argument of its own (never one shell string) and never `ssh` from tabrail
  itself. `d` asks on the last row first, `stop NAME? y/n` (`stop NAME? all egress leaves through it, y/n` for the pair's
  ssh host): `y` runs it, Esc, `n` or any other key cancels and does nothing else, a move clears it (long as it is, it wraps at its
  blanks over as many rows as the panel has to spare, the end kept). One command at a
  time (`busy: NAME`), under `timeout` (45 s up, 15 s down: a hang is `NAME: timed out`) in a session of its own with
  stdin `/dev/null`: a hidden page or a panel that ends does not stop it (a process it detached never feels the limit; after
  the panel is gone its output has nowhere to go: the command should print its one line last), and a page hidden meanwhile
  drops its message, is still one at a time on the way back and drops the keys sent to it while it was hidden. What it printed (stdout and stderr, 4 MiB at most) is a message only: the
  last line on the last row until the next key or move (`NAME: failed (code N): its last line`; `NAME: timed out`; code 125 to 127 is `timeout` not running it: `the command could not
  run`, its line names the program), the row's state still comes from `/proc`, read again as soon as a command has ended. Any other row (privoxy, a VPN, a session) and the wrong state say so on the last
  row and run nothing; no option: `no @tabrail_conn_ctl (README)`.
- Backup panel (`tabrail --backup`, the dashboard's panel beside connections; `src/backup.rs`): the git panel's twin for the state of the
  backups, the dashboard's fifth panel. While the page is shown it runs the command the global option `@tabrail_backup` names (`sh -c`) every 300 s
  (`@tabrail_backup_every`: the seconds, 1 to 86400, else 300; killed with its children at two thirds of that, as the git panel's) and lists what it
  prints, one line per row, tab-separated: `kind` (`backup`, `item` or `stat`), `id`, `name`, `ref`, `state`, `since` (epoch seconds), then `url` and `note`
  if there are any, more fields ignored. A `backup` is `name` the backup (`backup-a`), `ref` what it covers (`daily, 41 hosts`), `state` `failed`,
  `late`, `running` or `ok` (any other skips the line; the panel never judges an age: `late` is the source's call), `since` the epoch its last run
  ended (a running one: started), `url` a log or a board, `note` free text (`2 of 41 hosts failed`); a `stat` is a label (`name`) and a value (`ref`),
  `failed` and `1`, which the title row shows as `backup  1 failed · 2 ok` in the source's order (it still has its six fields: the state and `since` empty); an `item` is a problem of a backup (not ok: failed, late or a run in progress) in the same fields (`name` `ns-a/data`, `ref` the `id` of the `backup` row it belongs to, `state`, `since`, `url` and
  `note` as a `backup`'s, the note why: `no success for 40 h`), and one whose `ref` names no `backup` row is skipped. Another kind, a line with fewer fields, no id,
  a `since` that is no number (a fraction is dropped, milliseconds are not seconds) is skipped, control characters dropped, an empty name is the id, a repeated id of its kind dropped (the first line that is a
  row, an item or a count stands); output of which no line is a backup or a count (an error page, or items alone) is a failure, none is an empty answer: a source that fails must exit non-zero, or its rows go as if there were no
  backups. Rows: `failed`, `late`, `running`, `ok`, each oldest first, with a mark (`✗`, `◔`, `↻`,
  `✓`), the name, the state word and the age counted each second from `since`, and, where the panel has twelve columns more (it has, from a window of about 110 columns, and grown), what the backup covers and its note. `j` and `k`, the arrows or the wheel move `❯` (only while the panel holds the keyboard), a left
  press on a row selects it (it only gives the keyboard and never grows the panel). The list is the `backup` rows and no item (the counts are the source's); Enter on a row with no item puts its note and then its URL on the last row
  (`2 of 41 hosts failed · https://boards.example/backup-a`, cut to the panel's width: grown it shows whole) until the next move, Enter on a row that has items opens its page
  (`src/backup/open.rs`, as the CI panel's open run): the row's own line on top, then its items, failed, late, running, each oldest first, with the mark, the name, the state, the age and where there is room the item's
  note, `j` and `k`, the arrows, the wheel and a press as in the list (`↑` on the first item goes to the panel above), Enter on an item its note and URL on the last row, `←` or Esc the way back to the list with the selection where it was
  (in a grown panel Esc gives the dashboard page back, as ever, and the items' page stays open: `←` goes back to the list; the items' last row says `← back` where nothing else wants it). The items' page is opened and left by keys
  (Enter, `←`, Esc: a press only selects). A refresh that takes the row away closes it, one that leaves the row without items leaves it open and empty; `ok` items are listed like the others, the source prints the items that are not ok only.
  While the selected row has items and nothing else wants the list's last row it says `Enter: the 3 problems`. `+N more`
  counts the rows with no room, and `stale 2m` on the last row marks rows while the command fails or hangs, as the git panel's. With no
  `@tabrail_backup` the panel says `set @tabrail_backup (README)` and looks at the options every 5 s, so a command set on an open page starts within seconds. Hidden page: no command runs and one that does is killed. Another
  `@tabrail_backup` forgets the rows. Nothing is done to a backup from here (no start, restart, check or delete): tabrail runs nothing of its
  own, the command does. It dials the session's hub and is no sidebar. The bottom row is connections and backup, half the page's width each (connections 24 columns at least, backup 30, 24 where the page is narrower:
  66 and 66 in a window of 160, 102 and 101 in one of 231) and 35% of the page's rows, the top row never under 8. A dashboard open before the backup panel existed has none until it is closed and
  opened again; a restore brings back what was saved. The default source is vmConfig's, not this repository's (`~/Dev/vmConfig/tabrail-backup/source`;
  `tmux.conf` sets `@tabrail_backup` to it once it is live): until it is set the panel says so. It asks the Prometheus of each environment, through the
  Teleport kube login that is open (`kubectl get --raw` on the API server's service proxy: read only, never `tsh`, never Grafana), for the last success and the failures of
  CloudNativePG clusters, K8up paths and Solr collections, and prints a summary row per environment and kind (`prod cnpg`: the worst state of its items, the oldest
  last success, `2 failed, 1 late` as its note), an `item` row for each item that failed, is late or runs, and the counts of items. An item row's `ref` is its summary row's id (`prod-cnpg`), its time the last success (as a summary's: the Solr gauge has no start) and its note why (`last backup failed`, `no success for 40 h`, `in progress`, which a failed or late item gets too while its retry runs); the panel shows them on the page behind Enter on the summary, and the counts of items; a kind that did not answer is one summary row, `failed`, `no answer`, with no item. Its config, `~/.config/tabrail/backup`
  (`TABRAIL_BACKUP_CONFIG`), has no secret: `env=prod ctx-prod` (a name for the rows and the kube context, one line per environment), `prometheus=ns-p/prom-svc:9090`
  (namespace, service and port of the Prometheus, the same in each), `maxage=26` (hours after which a last success is late) and `maxage.cnpg`, `maxage.k8up`, `maxage.solr`
  for one kind (`maxage.solr=HOURS`), wherever they stand in the file; `kubectl` and `jq` are needed. Every call of every environment starts at once (about 7 s each,
  nine per environment, killed at `TABRAIL_BACKUP_LIMIT`, 90 s: keep `@tabrail_backup_every` over 135 s, the panel kills a run at two thirds of it). A kind with a call that failed is
  one `failed` row with the note `no answer` (its age is always 0s, and it adds nothing to the counts, which are of items); every call failing (`tsh login expired?`), a context kubectl
  does not know, or not one series in any environment (a dead exporter, the wrong Prometheus; an account with no backups at all reads stale for ever, by design) prints nothing and exits 1, so the panel keeps its rows and says `stale` (it does not show
  stderr: run the source by hand); no config, or no `env` line it takes, exits 3 and prints nothing. A kind with no series at all in an environment has no row. Limits: a K8up failure
  (a failed backup Job, restic errors) names no path, so it marks every path of its namespace failed (a Job only the paths whose last snapshot is older than the Job's start), or is
  an item of its own named for the namespace; `kube_job_status_failed` counts failed pods, so a Job that retried and then worked counts until a snapshot is newer than it or K8up deletes
  the Job (`kube_job_failed{condition="true"}` is the stricter metric, once it is known to be exposed; the Job's labels need kube-state-metrics' `--metric-labels-allowlist` to name
  `k8up.io/type`); an item with no success has the failure's start (a K8up Job's) or the time of the query as its `since`, never 0 (so it sorts last in its state); what is `failed` or
  `late` follows these series and may differ from a Grafana board's colours.
  `test/tabrail-dash-backup-fake` is the stand-in the tests of the panel run, `tabrail-backup/source-test` in vmConfig runs the source against a stub `kubectl`, and no test
  contacts a backup host, a metrics backend, a cluster or Grafana.
- The dashboard's row (`src/draw/pin.rs`): the sidebar draws the session's dashboard (`@dash`) as one row of its own, ` ▦ dashboard`,
  second under the header and above every group, in none of them: its own glyph and colour where a tab row has a blank (❯ in
  lavender while it is the current tab, as any row), no program mark whatever its active panel runs, no status. Its window keeps `@group Default` (resurrect, `tabrail-groups-keep` and Alt+0
  are as before), so the sidebar alone ignores it: no Default header for it, no count, no fold. It is a tab row for a click
  and the hit tests (the row under it is still that row), nothing drags it and a tab let go on it or on the blank row under it
  lands where its ghost last stood (as over any blank row, at first its own place), a group dragged to the top finds the places it found without it, and its right-click menu offers Close
  only. A work tab that is only called `dashboard` has no `@dash` and is an ordinary row. One more field (`@dash`) in the
  window query, nothing else per tab switch.
- Arrow keys between the panels (`src/input/go.rs`, `tabrail-dash go`, `tabrail-dash-go`): the agents, CI, git, connections and backup
  panels read `←` and `→`, and `↑` on their first row or `↓` on their last (or with no rows; while a row is left an arrow steps
  like `k` and `j`), and ask tmux to move the keyboard to the panel that lies that way on the page, found by the cells that
  touch, the one sharing most: connections under agents, the backup panel beside connections and under CI and git. The sidebar and the
  reader bar are never a target, nothing wraps, a closed panel is simply not there (tmux gave its space to a neighbour, which
  is found instead), a grown panel moves nothing and a request from a pane that has lost the keyboard since does nothing. `j`, `k` and the wheel never leave their panel, and keys typed
  in the same moment behind a move are not the panel's. No bare arrow is bound
  in tmux's root table: the panels read the keys, tmux only moves the keyboard. A held arrow at an edge asks once a quarter second.
- A panel with the whole page (`tabrail-dash grow`, `tabrail-dash-grow`): Alt+o in the dashboard gives the panel that holds
  the keyboard every row and column of the page beside the sidebar;
  a left press into a dashboard panel only gives it the keyboard and goes on to the panel (a press resizes nothing); Alt+o and the Ctrl+Space menu's `z` are the ways to grow a panel. While a panel has the page,
  Alt+o gives it back instead, from any cell (a press into another panel's one-cell strip moves the keyboard there and leaves
  the page as it is: Alt+o or Alt+e give it back). The layout comes back exactly with Alt+o again, Esc or a left click on the grown panel's top row (the back
  mark `◂ back   Esc`; Esc takes about half a second, tmux's `escape-time`, then 50 ms of the panel's own), Alt+e (it goes
  back and the next panel holds the keyboard) and the dashboard shown again after another tab (a switch between other tabs
  touches nothing). It resizes and never zooms (zoom hides the sidebar): the other panels keep one
  row or column, the sidebar, the reader bar and every other tab keep their sizes and `@sidebar_width` is not written. The pane option `@dash_big` is on the grown pane and holds what
  the way back needs (the page's size then, the CI pane's width, the bottom row's height, the system pane's width (an ignored slot, written 0: a value with a width there is from a build that had a sixth panel, and its bottom row's height and backup's width give way to the defaults), the git and the backup panes' widths; a value of five fields, from before the backup panel, has its default for the last; a layout of one-cell panels, as a restore of a
  grown page leaves, gets the default one); a window resized meanwhile (`window-resized[51]`, the return to the tab in `session-window-changed[52]`) gives it the page again, and
  the way back scales to the page it finds. `grow`, `shrink` and `regrow` run under the dashboard's lock. The CI panel grown
  scrolls every run (`+N more` counts the rows out of view): the one page for all running CI. A press into a panel is
  `MouseDown1Pane` in `tabrail-mouse.tmux`: a config that rebinds that key after tabrail.tmux loses it. The panels read Esc
  as a lone ESC after 50 ms (`input/pump.rs`).
- One width: every tab's sidebar keeps the same width through terminal resizes and layout commands;
  drag any sidebar's border (or `resize-pane` it) to change it for all tabs until tmux stops.
- Reader pane (optional, `@tabrail_reader`): one chat in a bar across the full width of the tab
  shown, under the sidebar and the tab's own panes, 4 rows high; it moves along from tab to tab, the
  same process and conversation. Every other tab keeps an idle slot of the same size in its place
  (`tabrail-slot`), which the bar swaps places with: a tab switch resizes no other pane, so nothing
  in the tabs redraws, except in a zoomed tab, which unzooms for the swap and zooms again. A click
  into the bar gives it the keyboard at 4 rows. Only with `tabrail-chat` as the reader command does
  the bar size itself to what it shows while it has the keyboard, with buttons to make it bigger and
  smaller (below), only in height (every pane keeps its width); another reader command (Claude Code's
  own TUI as a fallback) stays at 4 rows. Dragging its border changes nothing (a hook puts the
  height back). A click into the tab's own pane shrinks it to 4 rows, where it stays while answers
  arrive, and it leaves a tab at 4 rows and arrives at 4. It follows
  into another session too (switch-client, the tree); it and the slots get their size back after a
  terminal resize and go back across the bottom after a layout command (prefix Space) or a sidebar
  added beside them. A tab left with only the sidebar and the reader pane or its slot closes, the
  pane moving on first, as does a tab closed with the menus' Close or prefix `&`; `tabrail-tmux
  restart` leaves the reader and its conversation running, and renews every slot: each is respawned
  with the current `tabrail-slot`, so a slot left over from an older tabrail stops waiting in a bash
  and drops whatever a restore wrote into its pane.
- `tabrail-chat [claude options…]` is a small-pane Claude Code frontend the reader command can run. It
  runs `claude -p` over stream-json (Claude Code's `claude` on PATH, or `$TABRAIL_CHAT_CLAUDE`) in its
  caller's folder and environment with those options, and spends every row on the conversation: the
  question bold, the answer as plain text wrapped at the full width while it streams in (no tool
  calls: the text before a tool call is narration and goes when the call comes), above the input (`❯ `,
  wrapped over the rows it needs, a dim `… 12s` while a turn runs; Enter sends nothing until the turn
  is over). Wheel and PgUp/PgDn scroll back; a key or new answer text goes back to the bottom. Ctrl-C
  clears the input, Ctrl-D on an empty one quits. When claude ends or a turn fails, a dim line says
  why and the next Enter starts claude again with `--resume` on the same conversation (as it was
  started under `--no-session-persistence`; on a new one when claude could not resume it).
  After ten minutes in which no turn ran and no key was typed it lets its claude go, to give back the
  hundred-odd MiB a waiting one holds: nothing is shown for it, the conversation stays, and the first
  key typed afterwards starts claude again on the same conversation, so its start-up overlaps the
  typing instead of following it. A turn is never cut, however long it runs, and the limit counts from
  its end. `TABRAIL_CHAT_IDLE=<seconds>` changes it; `0` never lets claude go. A drag
  in the bar copies its text as in any pane (copy mode). Permission prompts are denied
  (`--permission-prompts none`). As the reader (it finds its pane by its terminal) it sizes the bar
  while the bar has the keyboard: when the input or the conversation changes, to the rows of the
  input and the latest question and answer, rounded up to a multiple of 4, from 4
  rows to a third of the window, at most once every 500 ms. While a new question is typed (no turn
  running) only the input counts, with one row above it, so a short question after a long answer
  stays at 4 rows; from Enter on the answer counts again. `▲` at the end of the input's last row
  (after the timer) grows the bar by a sixth of the window, up to two thirds, `▼` shrinks it by a
  sixth, down to 4 rows; that size holds until the next question or until the bar is back at 4
  rows. A double-click does nothing to it.
- Todo list (`tabrail-todo`): one ongoing list in a plain-text file outside git,
  `~/.local/state/tabrail/todo` (`$XDG_STATE_HOME/tabrail/todo`, or the file the global option
  `@tabrail_todo` names), done items appended to the file the path resolves to with `.done` after it
  (beside the target, so a symlinked list keeps its done log next to the real file). One item per
  line, its fields separated by tabs and no other control byte — level, text, tag, added, origin,
  detail, id — so it reads in `cat` and edits in any editor: every write is made under a lock,
  beside the file, with its mode, and renamed into place through a symlink, so two `tabrail-todo`
  writers at once lose nothing (an editor that saves over the file between a command's read and its
  rename does lose that save, as any rename would), and a line that is not of that form (one typed
  by hand) is an open normal item with its whole text, kept byte for byte.
  `tabrail-todo add [--] TEXT [--detail D] [--me] [--tag T]` adds an item (its TEXT after `--` where
  it starts with a dash, as the grown corner's field passes it), `list` prints the open ones
  (high first, then oldest first: id, level, tag, text), `show ID` one item's origin, added time and
  detail (what the grown corner shows), and `level ID high|normal|low`,
  `edit ID TEXT`, `done ID` (off the list, into the `.done` file with the time it was done) and
  `delete ID` (no trace) are for use by hand. An item is addressed by the id `list` prints, so an add or
  a hand edit beside it never moves the change to another item; a line typed by hand goes by its
  whole text, and `level` and `edit` refuse it rather than rewrite it. An add from a Claude Code
  session (`CLAUDE_CODE_SESSION_ID` set, no `--me`) is low, carries the session and the folder as its
  origin and is refused after 3 per session; with `--me`, or no session, it is normal with the origin
  `me` and no cap. Either way a text an open item has already (trimmed, case and runs of whitespace
  folded) is refused naming that item, and every refusal is one line on stderr with a non-zero exit.
  The tag is the project: the group whose folder holds the adder's folder (as a new tab's), else the
  git top-level's name, else the folder's name. Agents only add: `~/.claude/CLAUDE.md` tells every
  session to read `tabrail-todo list` and add what it noticed outside its task, and never to change
  or remove an item.
- Todo corner (`tabrail-corner`, its program the binary's own: `tabrail --corner`): every tab shows the open list small in its top-right corner, over
  the tab's own panes and above a zoomed one. A borderless tmux 3.8 floating pane (`@corner`) on the
  terminal's own background, dim but for the level marker (`!` high, blank normal, `↓` low) and the
  tag: the three most important items — level first, then oldest first, as `tabrail-todo list` prints
  them — and `+N more` for the rest, the text cut before the tag, which is never cut. It is as wide as
  those rows need, at most 40 columns and never more than a third of the window or the room beside the
  sidebar; under 14 columns of room there is none. No corner while nothing is open: one appears in
  every tab within a second of the first item, wherever it came from (`tabrail-todo`, another session,
  a hand edit of the file), and the corners go when the last one is done. Any change shows in every
  corner within a second. `prefix t` (tmux's clock mode) hides them in every tab and shows them again,
  current, and the hide state (`@corner_hide`) outlives `tabrail-tmux restart`. A corner is created,
  resized, moved, hidden and shown with the active pane left alone; only a click into it gives it the
  keyboard, which grows it (below). A tab left with only its sidebar, the reader pane or
  its slot and its corner closes as before. A terminal resize and a sidebar border dragged wider put
  it back in the corner at the width that is left; a tab switch, the reader bar swapping places and
  every other layout change cost it a tmux format and nothing more (`@corner_on`, `@corner_at`).
  Nothing is added to a tab switch; an idle corner makes no
  tmux call and forks nothing, and reads the list's file and its terminal's size at most once a second.
  A corner pane holds no bash: `tabrail-corner run` execs the binary in its place (0.2 MiB a corner, where
  a bash with its five sourced files was 1.2), and `tabrail-corner ensure` asks a corner to fit itself
  again with C-r, as the hooks ask it to grow with C-g and shrink with C-n. While no corner is left
  to see a change, one small process per tmux server watches the file the same way
  (`tabrail-corner watch`, one through a lock) and goes within a second of its server. Its locks and
  stamps go beside the menus' files in `$XDG_RUNTIME_DIR/tabrail`; with no `XDG_RUNTIME_DIR` they go
  to `/tmp/tabrail-$UID`, which it makes at mode 700 and leaves alone — no corner at all, quietly — if
  that name is already a symlink, someone else's or open to anyone. With tmux-resurrect a corner
  pane is saved with no command (its program is its pane's only process), so no entry of
  `@resurrect-processes` can match it; a restore sometimes leaves a bare tiled shell where it was (close
  it) and `tabrail-tmux ensure` makes the corners again once the restore is done. The program closes
  any pane it finds is not floating, as `tabrail-corner run` typed into that shell would.
- Working the list in the corner (`src/corner/`): a click into a corner gives it the keyboard
  and grows it (`@corner_big`) to the whole open list — the selected item marked `❯`, the keys on the
  last row — as wide as it may be (at most 60 columns, and the room beside the sidebar; the third of
  the window is the small form's, and would cut the keys row) and at most half the window high,
  scrolling with the selection. Only the tab clicked grows;
  a click back into the work pane, a tab switch or `esc` makes it small again and hands the keyboard
  back to the pane that had it. In the grown list the arrows or `j`/`k` select, `a` adds, `e` edits,
  `x` finishes, `d` deletes, `1 2 3` set the level and `Enter` shows where the selected item came from
  (`me · time`, or `tag session id · time`) with its detail line under it, `Enter` again hides it.
  `a` and `e` open a one-line field on the keys row (Enter keeps, Esc drops it); an add of Lynn's is
  normal, origin `me`, tagged with the tab's group, with no cap. A right click on a row opens a menu
  for that item (Edit…, High, Normal, Low, Done, Delete, Show detail), and one on the keys row adds.
  Every change goes through `tabrail-todo`, so a line typed by hand is kept byte for byte and a
  refusal of its — a duplicate text, a hand-typed line's level — shows on the keys row until the next
  key with nothing written. The selection stays on the same item while the list changes under it, and
  a change from anywhere still shows in every corner within a second. The pane asks tmux for mouse
  reporting, so a click picks the row it lands on.
- Fast: only the sidebar shown works. The sidebars of a session share one tmux control-mode connection,
  held by a hub process (`tabrail --hub`, which `ps` shows as `/proc/PID/exe --hub`; started by the first sidebar that finds none and ended three
  seconds after the last, one per session and build of the binary, its socket in the folder of the menu
  files, which tabrail makes private to you); the sidebar of the tab shown (current in its session, a
  terminal attached) redraws when tmux reports a change and every second, listing only the tabs' own
  panes. The others neither draw nor tick until their tab is shown (a tab switch, an attach,
  `switch-client`), then draw at once, and the hub passes them only what they follow: their tab
  becoming current, a layout change of their own tab, a terminal attaching, detaching or switching
  sessions (each costs the sidebar one `list-clients`, a layout change one `display` and a `resize-pane`
  if its width is off). Where one notification used to wake every sidebar and its own tmux client, it
  now wakes the sidebar shown and the one to be. If the hub is killed the sidebars dial again within a
  second or two and start a new one, and ask the terminals anew, as the switches that went by are lost. Nothing is spawned on a tab switch but,
  with the reader pane, the helper that moves it, in two tmux calls (one to look, one to move).
  `tabrail-perf-test`, reader bar on and a todo corner in every tab: a tab switch shows its sidebar
  current after ~8 ms at 5 tabs and ~22 ms at 50 (~9 and ~20 ms before the corners, so they cost
  nothing at 5 tabs and a few ms at 50), the bar is in the new tab after ~25 ms at 5 tabs and ~55 ms
  at 75 (medians of three runs; it read the restore mark in its one query, where a `pgrep` over every
  process of the machine came first before, ~80 and ~130 ms), and tmux idles at 0.1% and 0.4% of a core.
  tabrail's panes keep no tmux scrollback: every sidebar, every slot and the reader pane has tmux's
  `scroll-on-clear` off and drops its pane's history when it starts, and a sidebar leaves the cursor
  at home after a repaint, so a repaint, a resize, the bar grown and the text a resurrect restore
  writes back leave nothing in a pane's history (the tabs' own panes keep theirs).
  At 75 tabs (`tabrail-perf-test 5 75`) tabrail runs for a server one control client (`ctl=1`, 75 before:
  one per sidebar) and `pss` reads 51.6 MiB (78.6 before): the sidebars 24.3 (0.32 each on average after
  the test's switches, 0.19 each on a server never switched through), the `sleep` that lets resurrect save
  each of them 8.4, the slots 16.6 (two sleeps each), the hub and its tmux client 2.1. The sleeps are
  what resurrect needs and cost 0.11 MiB each; the todo corners count apart.
  A `swap-window` onto the tab shown tells the control connections nothing: that tab's sidebar shows
  its last frame until the next tab switch or a click on it (the reader bar does not follow either). Rust, standard
  library only.

## Setup

Needs tmux (tested with 3.8), `fzf` for the pickers and name fields, and Rust to build.

```bash
cargo build --release --offline           # target/release/tabrail and tabrail-chat
cp groups.conf.example groups.conf        # or set @tabrail_groups to a file of your own
ln -s "$PWD/tabrail-todo" ~/.local/bin/   # optional: the todo list for the shell and for agents
```

`tabrail` with no argument is the sidebar of the tmux pane it runs in: `tabrail-tmux` starts it, you do not type it. `tabrail --version`
prints `tabrail VERSION` and `tabrail --help` the usage, both exit 0; any other argument (a typo such as `--verison`) prints
`usage: tabrail [--version|--help]` and the other programs' modes on stderr and exits 2, all before anything touches tmux or the terminal
(`src/args.rs`; it needs no `TMUX_PANE`). A bare `tabrail` typed into a work pane of a window that already has a sidebar in another pane
prints one line and exits 2 and sets nothing: neither turns a work pane into a sidebar (GitHub issue #96: `tabrail --version` once fell
through to sidebar mode, marked the pane `@sidebar`, took the tab out of every sidebar, and the next `tabrail-tmux restart` respawned
it as a sidebar and killed its shell). Only a sidebar that really starts sets `@sidebar` on its pane, and a restored sidebar, the
foreground job of a shell that resurrect typed into, and one respawned in its own pane are not refused. A bare `tabrail` typed into a tab
whose sidebar is gone still starts one, as that is what it is. A pane already marked wrongly is mended with
`tmux set -pu -t %N @sidebar \; respawn-pane -k -t %N -c DIR '/usr/bin/zsh -l'`: do that before `tabrail-tmux restart`, which
respawns every pane marked `@sidebar`, and a window with two of them has its sidebars refuse each other (find them with
`tmux list-panes -a -F '#{pane_id} #{@sidebar} #{pane_current_command}'`: a mark on a shell is one).

In `~/.tmux.conf`:

```tmux
set -g mouse on
set -g status off                          # optional: the sidebar shows tabs and the time
set -g @tabrail_groups "$HOME/.config/tabrail/groups.conf"   # optional
set -g @tabrail_todo "$HOME/.config/tabrail/todo"            # optional: the todo list's file
set -goq @sidebar_width 26                 # optional: the starting width (-o: a reload keeps a dragged one)
set-environment -g TABRAIL_PALETTE "text=e8e2dd,current=bfa2d6"   # optional: own colours, see below
source-file ~/src/tabrail/tabrail.tmux
```

Colours are a theme (look story 3, `src/theme.rs`, `themes/`): the sidebar, the corner, every panel of the dashboard and the picker (`tabrail-pick`) draw from one set of ten keys, resolved once when
the process starts, so run `tabrail-tmux restart` after a change. The default is `catppuccin-mocha`, the colours tabrail has always drawn, byte for byte. The settings page's `Theme` row (settings file line `theme NAME`) picks
one of `catppuccin-mocha`, `catppuccin-latte` (light), `tokyo-night`, `gruvbox` and `terminal` (the host terminal's own ANSI colours: palette entries 0 to 15, `38;5;N`, no hex, so they follow the terminal's own palette); a name that is
no theme is its row's own default (Mocha for `Theme` and `Dark theme`, Latte for `Light theme`: what the page shows for it), with one line on stderr (a sidebar's is its pane's terminal, which its first frame overwrites: run `tabrail --theme` in a shell to see it). `Auto switch` `on` takes `Light theme` (default
`catppuccin-latte`) or `Dark theme` (default `catppuccin-mocha`) instead of `Theme` by the terminal's background, asked once when a process starts and never per redraw: tmux's `#{client_theme}` (3.8: `light` or `dark`; empty
where the client's terminal reports nothing), else `COLORFGBG` (its last field: 0 to 6 and 8 dark, 7 and 9 to 15 light; the environment of the process, so for a sidebar the terminal the tmux server was started in, and for `tabrail --theme` in a shell that shell's), else dark. One question to tmux, bounded to a second, and none outside tmux. One colour is changed by a line of the settings file `theme.KEY HEX` (`theme.current ff0000`; a bad hex is
ignored with a line on stderr and the rest still applies; a `theme.` line of a key that is none of the ten is ignored without a word), and `TABRAIL_PALETTE` in tmux's global environment wins over all: `key=hex` pairs separated by commas (`set-environment -g TABRAIL_PALETTE "text=e8e2dd,current=bfa2d6"`, a pair
whose colour is not six hex digits is ignored, the first pair of a key wins). The keys: `text`, `current` (the current tab, a corner's tags), `tab`, `busy`, `pin` (a pinned tab), `wait` (waiting, and a failed row's text), `done`, `dim` and `dark` (the text on a
lit group header's band, a dark colour in every theme), and `failed` (the failed chat's mark, peach `fab387` in Mocha: `fail` is `wait`); each file in `themes/` names all ten, one `KEY VALUE` a line (a line that starts with `#` is a comment, and a note after a value makes the line none: write it on a line of its own; a value is six
hex digits or `ansi:N`) and is compiled into the binary, so there is no folder to find at run time and no theme of your own without a rebuild. `tabrail --theme` prints what a process resolves, a `key value` line each, and `tabrail-pick` reads that once
(Mocha's file where the binary is not built). Not seen: a group's tint (`groups.conf`) is no theme key and stays as written, so under `catppuccin-latte` a tinted header is the theme's dark text on a dark tint, hard to read, and under `terminal` a header lit by a drag over a group with no tint is black on dark grey; `terminal` names palette entries 15, 12, 7, 3, 6, 1, 2, 8, 0 and 9, so on a terminal whose palette puts its background on one of them (a light terminal's 15 and 7, a dark Solarized's 8) that colour is gone: use another theme there (`Light theme`); `tabrail-colour`'s swatches write `#cdd6f4` themselves; the tmux
branch of Auto switch is only unit-tested (this machine has no terminal that reports its background); a terminal that flips between light and dark changes nothing until the next restart.

Notifications (look story 4, `src/hub/chats.rs`, `notify.rs`, `desktop.rs`): a chat that needs you or is done on a tab that is not in view says so once, by the settings page's `Notify` row (`notify` in the settings file; `off` by
default and for any word the row does not know). The hub makes it, never a sidebar: it subscribes to tmux (`refresh-client -B`, one subscription `tabrail-chat` over the windows of its session, a window's value whenever it changes, a second
at the soonest: the first look at every window is the starting state, so a hub's start tells nothing) and compares each window's last value with its new one. It reads what the hook and the gate wrote, `@claude` (the window's), `@gate_wait` and `@notify_done` (pane
options, any pane of the window) and `@finished`. A window with no `@claude` is no chat to the hub: a mark on its pane is no note, though the sidebar still draws its mark (the state hook that sets `@claude` runs on every tool call, so only a Claude without that hook is meant), the state is compared and never sent whole (`waiting`, `done` or any other word), and `@notify_done` is read only of a done chat. What the subscription costs is tmux's, which evaluates it for every window once a second: about 0.12% of a core at 75 tabs with no chat, 0.15% with 10 chats and 0.22% with 30 (the format it replaced cost 0.93%), measured on a throwaway server. A note is a change into **needs you** (`@claude` `waiting`, or a refusal's mark `@gate_wait` in the form the sidebar reads, and not that already) or into **done** (`done` from another state, nothing
that needs you, no pane of the window with `@notify_done off`: that option, which the chat menus' entry `Tell me when it is done` sets (the sidebar's right-click menu of a Claude tab and Ctrl+Space's Chat section, Chat gate above; by hand `tmux set -p -t %N @notify_done off`), silences a chat's done note and never its needs-you). `failed` is not notified. None for the window in
view (the session's current window with a client attached that is no control client: tmux's `session_attached` counts the hub's own control client, so it cannot say), none while `Notify` is off, none for a window's first sighting. Delivery: `message` shows
`NAME: needs you` or `NAME: done` for 5 s on every attached client of the server (a `display-message` the hub asks tmux for through `run -C` and a `#{L:}` loop over the clients; the name is the window's `window_name` cut to 30
columns and expanded by tmux when it shows, never part of a command's text, so a name with quotes, `;`, `#(…)` or `%` shows as it is and runs nothing); `bell` writes a BEL into the chat window's pane (`run -b`), which tmux's own `bell-action`, `monitor-bell` and `visual-bell` take from there: the
bell reaches the clients of the chat's session only, whether and how it sounds is the terminal's and tmux's setting and tabrail has no sound of its own; `desktop` runs `notify-send -a tabrail -- tabrail 'NAME: needs you'` (one process a note, started with its arguments and no shell,
killed after 8 s: `TABRAIL_NOTIFY_WAIT`, 1 to 8, shortens it for a test; the name has its control characters taken out and `<`, `>` and `&` blanked, as the tool reads markup). With no client attached nothing is in view, a message goes nowhere and the desktop one still goes.
The hub also writes **`@finished`** (the Done mark of look story 1, the window's, which `after-select-window` clears: tmux 3.8 runs it for `select-window`, `next-window` and `last-window`) where a chat's `@claude` goes to `done` on a window not in view, whatever `Notify` says, and clears it where the
window is in view with a chat (a `new-window` brings its window into view and runs no such hook; the others the hook does not cover are not probed); a tab with no chat (`@claude` empty) keeps the shell hook's `@finished` untouched. A done chat on the tab in view is not marked. The sidebar's rows, the agents panel and the block read `@finished` as they did
(a done chat is `Done` where it is set): story 1's `unseen`, which now has its writer. Not seen: the session record's corrections (status.rs: `⧉ agents`, `⚙ shell`, an Esc that ended a turn) are invisible to the hub, so a done with agents still running is notified done while the row shows working; a waiting that clears inside the
second is never seen; a change made while no hub runs (the hub ends 3 s after its last sidebar) is missed; a tmux without the `-B` subscription (before 3.2) refuses it and the hub runs on and never notifies; two hubs of two builds in one session (a rebuild with old sidebars alive) and
grouped sessions each notify, so twice; a `notify-send` that is running when the hub ends (3 s after its last sidebar) is left to end by itself; a refusal's mark that nothing cleared (a push that later went through leaves it) keeps the chat in needs you for the sidebar and for the hub alike, so that chat gets no further note until the mark goes; a terminal that is only a control-mode client (`tmux -CC`) is no client for "in view"; the format reads `@gate_wait` by a regex of its own (a count beyond 64 bits or a mark on a pane that is not the chat's reads as a mark here and as none in the sidebar); the name is cut at 30 columns by tmux for the message and at 30 characters for the desktop; an attached terminal that is not looked at counts as in view; `notify-send` needs a bus and a display in the environment of the tmux server the hub inherits, which no test can show (the tests use a fake).

After a rebuild, `tabrail-tmux restart` restarts every sidebar; after an update, re-source tmux.conf
as well (`tmux source-file ~/.tmux.conf`, prefix R where bound so), as the mouse bindings change with
the sidebar.

tabrail-mouse.tmux binds the left button's press, second and third click, drag and release
(`MouseDown1…`, `SecondClick1…`, `TripleClick1…`, `MouseDrag1…`, `MouseUp1…`, `MouseDragEnd1…`, their
`S-`, `M-` and `C-` forms in tabrail-mouse-mod.tmux and copy mode's) at every location, reproducing tmux 3.8's own bindings
around the drag mark `@sidebar_drag`, and a press into a dashboard panel (that one is `MouseDown1Pane` alone: it gives the panel the
keyboard and goes on to its program, and resizes nothing). Such a key bound before tabrail.tmux is replaced; one bound
after keeps the mark as tabrail-mouse.tmux does: a press, second or third click over a sidebar sets
it to 1 first (the second and third press replace `MouseDown1…`), every other press clears it with
`run -C "#{@tabrail_no}"`; a release over a sidebar is passed on, then cleared the same way; while
the mark is set, a drag or release anywhere else runs `run -C "#{@tabrail_out}"` (out, the sidebar
drops the drag) and nothing else, no copy, no resize. Else a sidebar drag copies or resizes, or a
mark outlives its drag and a later drag neither copies nor resizes. The sidebar drops a held drag on
any mark but 1, and clearing a mark that was set redraws the sidebars, so a binding that leaves the
mark anything but 1 ends the drag there rather than holding it.

`set -g @tabrail_mouse_after ~/.config/tmux/mouse.conf` (before tabrail.tmux) names a file of your own mouse bindings that
tabrail-mouse.tmux sources after its own, so re-sourcing tabrail alone does not replace them. Such a file keeps the drag
mark as described above.

A rebuilt `tabrail-chat` goes live when the reader pane restarts: kill it
(`tmux kill-pane -t <the reader>`) and tabrail starts it again.

For agent items on the todo list, with `tabrail-todo` on PATH, in `~/.claude/CLAUDE.md`:

```markdown
## Todo list (tabrail-todo)
Notice something outside your task worth doing later (a stale config, a flaky test, an expiring
token)? Read `tabrail-todo list`; if nothing there says the same, add it unasked, never ask first:
`tabrail-todo add "<one line>" --detail "<file, command, why>"`.
Your items are low, tagged by project, at most 3 per session; a duplicate is refused.
Never level, edit, finish or delete an item: the list is its owner's.
```

Optional inputs, shown when present:

- The hub reads progress. tmux drops OSC 9;4 for a terminal, but a control client that does not ask for `no-output` is sent every pane's output as
  `%output %N DATA` (bytes under 32 and the backslash as `\ooo`, the rest raw, so not always UTF-8; with `no-output`, `refresh-client -A '%N:on'` brings
  nothing back: tmux 3.8, probed). The hub's reader (`src/hub/out.rs`, one thread) scans each line in the thread itself, never queued, forwarded or
  written anywhere (`osc.rs`: `ESC ] 9 ; 4 ; STATE [; PERCENT]` ended by BEL or `ESC \`, across lines, two in one line; another OSC, a malformed one and one
  over 64 bytes are skipped; the percent is at most 100, none keeps the last one reported), and sets the pane's `@progress` as `tabrail-progress` does (`pane.rs`: a
  change of state or percent, at most twice a second per pane, the last report of a burst last and a clear never lost, an unchanged one again after a
  minute so the sidebar's five minutes do not end it: a program that reports once and then works silently loses its mark after 5 minutes, as with the
  helper). A pane whose program is `claude` is scanned and not acted on (it reports its own state): the same `if` that sets or unsets the option asks tmux.
  Its commands are the hub's own (`State::own`: each is followed by a marker command, because an `if` in control mode is answered twice when its condition
  holds, and no sidebar's reply may be taken for it). A pane that sends over 1 MiB a second for two seconds (`yes`, `cat` of a big file; `flood.rs`, which
  counts the bytes as tmux sends them, escapes included) is paused with `refresh-client -A '%N:pause'` (never `off`: tmux stops
  reading a pane every client has turned off, and with no terminal attached the hub is the only client, so the program would block on its write; a paused pane
  is read on and only not sent, and `on` does not lift a pause). Why at all: tmux sends a control client its
  notifications behind the output it has queued, so a flood the hub drains at some 13 MB/s holds back every sidebar's redraw for as long as it runs (measured:
  10 s per tab switch). The reader then asks tmux once a second whether the pane's window has had no output for a second (`window_activity`, in the command
  itself, as a paused pane sends the hub nothing) and continues it (`:continue`) then, or when its wait is up: a minute, and twice as long each time it is flooding again within seconds of being continued so (2, 4
  and then 5 minutes; `pane.rs`), back to a minute once a flood is over. A flooding pane that is continued costs the sidebars a stall each time (measured: `yes` for 200 s, one tab switch of 0.5 to 1.4 s at about 1, 63 and 185 s, every
  other one 6 to 31 ms). Limits: the window's activity is the window's, so whatever writes in it after a flood (the program itself printing a line every second or more
  often, another pane of the tab, and in the tab shown a sidebar row that counts seconds: a Claude or a command in its first minute) keeps the pane paused until
  a second passes without output or the wait is up, at most 5 minutes, and what the pane reports meanwhile is lost (with nothing else writing it was read again 7 s after Ctrl+C). A flood with gaps of a second or more is
  continued at each gap and costs the first stall again. The guard looks at one pane at a time (ten panes at 900 KB/s each trip nothing); tmux's `pause-after` would
  bound the lag for them and is untried. If a program that sends OSC 9;4 itself runs under `tabrail-progress run`, the two write the option and the later one wins.
  Cost at 75 tabs, measured once by a throwaway script (not `tabrail-perf-test`; the numbers are in the story's notes): the hub's idle CPU 0.020% of a core against 0.019% without the reading, its PSS and its tmux client's 0.2 MiB more (2.3 MiB against 2.15), eight panes streaming 4 KB/s each 0.038% against 0.019%; `tabrail-perf-test 5 75` switches with the same 27.5 ms median as before.
- Claude Code's state: a hook that sets the window options `@claude` (idle, thinking, writing, running,
  reading, searching, delegating, waiting, done, failed), `@claude_since` (epoch of the prompt),
  `@claude_took` (e.g. `3m12s`), `@claude_at` (epoch of that state, which the session records are
  judged newer than) and `@claude_error` (what a failed turn ended on), then runs
  `tmux set-buffer -b sidebar-refresh x`. With several Claudes in one tab (a split tab) each also keeps its own state in the options of its pane,
  `@pclaude`, `@pclaude_at`, `@pclaude_since`, `@pclaude_took` and `@pclaude_error` (other names than the window's on purpose: a pane's own option
  shadows the window's in every format the sidebar reads, so the same names would show the active Claude's state, not the most urgent one's), and
  the window's `@claude*` become those of the pane that needs you most: waiting, failed, done, working, idle, the oldest `@pclaude_since` first on a
  tie. The hook's one tmux call does it (no read: vmConfig's `tmux-claude-state-winner.conf` is sourced in that call, and only when another Claude
  runs in the tab or `@claude_multi` is set; a tab with one Claude is written as it always was); `@claude_multi` holds the winner's pane id while two
  or more Claudes run, so a pane killed with no `SessionEnd` is dropped at the next event. Only a pane whose command is `claude` counts. Shown only while
  `claude` is the foreground program of one of the tab's work panes: after a crash the options stay set, and
  the sidebar ignores them until `claude` runs in the tab again.
- Command timers: the shell's OSC 133 marks (`\e]133;C\a` before a command, `\e]133;D;$?\a` after).
- The connections panel's egress pair: `set -g @tabrail_egress 'jump:5050 privoxy:8118'` (`name:port` words: the SOCKS
  tunnel's Host and the proxy behind it, or what leaves your machine), and for a test `TABRAIL_SSH_CONFIG` (the ssh
  config's path), `TABRAIL_NET_DIR` (the interface dir) and `TABRAIL_CONN_MARK` (a word: the panel then lists only the
  processes whose command line has it, so the machine's own ssh sessions are no rows; the stand-ins add it) in the
  environment of tmux's server.
- The connections panel's control command: `set -g @tabrail_conn_ctl "$HOME/Dev/vmConfig/tabrail-conn/ctl"` (words: the program,
  then what it takes before the verb), run by `u` and `d` as `CMD up|down NAME`, read through the hub at each key, so a change
  needs no restart; its last line is the message and its exit code 0 means it worked. The script there refuses a name that is
  not `jump` or a `tun-*` host of the ssh config; it needs tmux's own environment to reach her ssh agent (`SSH_AUTH_SOCK`: try
  one by hand first, `tmux run-shell "…/tabrail-conn/ctl up tun-NAME"`), and never prompts: a host that needs a password
  says `run "tun NAME" in a shell`.
- The CI panel's source: `set -g @tabrail_ci '<command>'` (a command line for `sh -c`, any source that prints the lines
  of the CI panel above; none: the panel says so) and, for a test, `set -g @tabrail_ci_every <seconds>` (30).
  `~/Dev/vmConfig/tabrail-ci/source` is that command for GitHub (the repos in `tabrail-ci/repos`, through `gh`) and, when
  `~/.config/tabrail/jenkins` has a `url=https://HOST` line (and `view=NAME` lines for the views to list, else the top level), for a Jenkins
  (`tabrail-ci/jenkins`: the builds that run with their stage, the queue, the builds finished in the last 7 days, two levels of folders or
  branches deep, from `curl` with `tree=` filters and a 5 s limit each; the credential is the user's own API token in `~/.netrc`, which only `curl`
  reads). Each part's failure costs only its rows; the command fails when every part did. `tabrail-ci/ctl` has the Jenkins side of the control command
  for a URL under that address (`detail`, `log`, `rerun`, `cancel`, with the CSRF crumb Jenkins asks of a POST); a build with a parameter whose value
  Jenkins masks is not restarted from the panel. Its control
  command: `set -g @tabrail_ci_ctl '<command>'` (the program and any leading arguments, split on blanks, run as `CMD detail URL`
  and `CMD log URL` by an open run, `CMD rerun URL` and `CMD cancel URL` by `r` and `c`, never through a shell; none: an open run shows
  what the list gave and `r` and `c` say so). `~/Dev/vmConfig/tabrail-ci/ctl` is that command for GitHub runs (`gh`).
- Downloads outside the terminal in the CI panel (qBittorrent and Steam never send OSC 9;4, so no tab's row can show them):
  `~/.config/tabrail/downloads` with `qbittorrent=URL` (the Web UI: `https://HOST[:PORT][/PATH]`, or `http://` for localhost, 127.x and `[::1]` only; no
  user or password in it) and/or `steam=DIR` (a `steamapps` folder, usually `~/.local/share/Steam/steamapps`, `~/` for your home; other libraries are not
  followed) makes `tabrail-ci/source` print their downloads after the GitHub and Jenkins rows (`tabrail-ci/downloads`): the id `qb:HASH` or `steam:APPID`, the
  name, the ref `qBittorrent` or `Steam`, a stage such as `43% 2.1 of 4.9 GB 3 min` (the percent rounded down: 99 until a torrent is complete; sizes in
  powers of 1024; the eta from qBittorrent), `running`, `queued` (waiting or paused), `passed` (done: only for 15 minutes after it completed, older ones are left
  out) or `failed` (an error or missing files), and for qBittorrent the Web UI address you wrote as the link. The start of a row is when it was added, except a
  `passed` row's (its completion) and a `failed` one's (its last activity): the panel keeps a finished run for 15 minutes from its start when it never saw it
  run (the page was hidden, a restart), so these two are the times that make it show and then go. An address or folder the script cannot use is said on stderr
  and ignored; nothing usable configured: the source's output is what it was. The downloads never change the exit status of `source`, which stays GitHub's
  (and Jenkins') alone: a folder read or a local Web UI answering must not make the panel forget runs it could not refresh. qBittorrent is asked through
  `curl -q` (`GET /api/v2/torrents/info`, no proxy, no redirect, one 8 s limit shared by all calls of the part and the Steam scan); a 403 makes a login with the
  user and password of `~/.netrc` for that host (`machine HOST login USER password PASS`, its first entry as curl takes it, no quoted word; the file owner-only,
  mode 600): the form goes to `curl` on its standard input, never in an argument or the environment, and the cookie into a mode-600 file of its own temp folder.
  A login that fails is not tried again for 10 minutes (the time of the failure is in `$XDG_STATE_HOME/tabrail/downloads-login`): the panel asks every 30 s and
  qBittorrent bans an address for a few wrong logins. Steam is read as data, with no network, files under 1 MB only: a manifest whose `StateFlags` has the
  UpdateRunning (256) or Downloading (1048576) bit and not UpdatePaused (512) is a running download, its percent `BytesDownloaded` of `BytesToDownload`, its
  start `LastUpdated` (when the game was last updated: a running update can read days old). **Unverified against the real programs**: neither was at hand, and
  Valve publishes no table of the flags (the bits are the community's: `downloads-steam.jq` is the one place to change); a download that runs and shows no row
  is told by `grep StateFlags` of its manifest. The panel's keys do nothing to a download: a Steam row has no address (the panel says so) and qBittorrent's is
  no run `tabrail-ci/ctl` knows (`unknown run URL`): tabrail controls no download.
- The reader pane: `set -g @tabrail_reader '~/Dev/vmConfig/journal-reader/start'`, the command it
  runs (here the agent journal's reader chat). Unset, tabrail starts no pane or slot and spawns
  nothing for it, and `tabrail-tmux ensure` removes the slots left. If its program ends, the next
  tab switch or closed pane starts it again in the shown tab's slot, at most every 10 s.
  tabrail.tmux binds no `DoubleClick1Pane`; drop a `tabrail-reader grow` branch from a binding of
  your own (that command is gone). With tmux-resurrect, add
  `"~tabrail-slot->/path/to/tabrail/tabrail-slot"` to `@resurrect-processes` so that restored slot
  panes are slots again: the slot waits as a plain `sleep` whose child carries the name
  `tabrail-slot` for that, and a restored one respawns its pane as itself, so no shell stays behind
  it. The reader
  pane is saved as its `claude -p --input-format stream-json …`: make it a slot too
  (`"~--input-format stream-json->/path/to/tabrail/tabrail-slot"`) and keep an entry for Claude
  Code's own TUI off it (`"~^claude( --(continue|resume)|$)->claude --continue"`, not `~claude`), as
  resurrect types the command of every entry that matches. While resurrect restores this tmux server,
  tabrail-reader does nothing (it reads the restore's mark, below, and spawns nothing to look);
  `tabrail-tmux ensure` starts the reader once it is done. Load tmux-continuum with
  `run-shell -b`: without it, its restore at tmux's start holds tmux's command queue until it ends
  (no hook runs: the bar follows no tab switch), and for good once resurrect's spinner hangs.
  A sidebar holds no tmux client of its own any more, and resurrect restores a pane from the first
  child of its process: the sidebar starts a `sleep` named like itself (`…/target/release/tabrail
  infinity`), which an entry `"~release/tabrail->/path/to/tabrail/target/release/tabrail"` in
  `@resurrect-processes` turns back into a sidebar. The older entry for the control client
  (`"~attach-session -f ignore-size,no-output->…"`) matches nothing a sidebar runs now, but the last save
  made before this build still names it: keep it until a save has run on this build.

Restore after a reboot (GitHub issue #96): tmux-continuum (`@continuum-restore on`) restores the saved tabs only when it
finds no other tmux process of yours. It counts the lines of `ps -u UID -o "command pid" | grep '^tmux' | grep -v '^tmux source'`,
leaves out the server's own, and skips the restore when more than one is left; your own attach client is one. The hub's control
client (`tmux -C attach-session`, one per session) was another, so the restore was skipped and the next autosave replaced the
saved state with the one new tab. The hub now starts it under the name `tabrail-hub-tmux` (`CommandExt::arg0`): still the tmux
executable (`/proc/PID/exe`), its arguments unchanged, but no long-lived process of tabrail's has a command line starting with `tmux`, so continuum counts
what it would count without tabrail's one long-lived tmux process (tmux names its process after the argument, so its `comm` reads
`tabrail-hub-tmu`); the short `tmux` commands of tabrail's scripts show in a `ps` for their few milliseconds, as any script's do. Anything
that looks for that client goes by `-f attach-session` or by its parent, the hub (`pgrep -P HUB`), never by a `tmux` prefix.
A server with no session exits at once (`exit-empty on`), so a wrapper that runs `tmux start-server` and waits for the restore
waits for nothing: a start script that owns the restore must set `exit-empty off` until the restore is done; none ships here.
`test/tabrail-hub-continuum-test` copies continuum's pipeline and, where the plugin is installed, calls its own
`number_tmux_processes_except_current_server`, both through a `ps` that shows only the throwaway servers' processes.

With tmux-resurrect, the todo corners need no entry: resurrect saves a floating pane like any other and
restores it tiled, but a corner pane has no child process, so it saves no command for it and nothing can
type one back (see the Todo corner bullet); `tabrail-tmux ensure` makes the corners over once the restore
is done.

What resurrect does not save is a user option, so a tab's group (`@group`) would die with the server:
after a restart every tab that a folder in the groups file does not name would come back in Default,
the hand-sorted ones all of them. `tabrail-groups-keep` keeps them in
`$XDG_STATE_HOME/tabrail/groups`, written on every save resurrect makes and read back when its restore
is done, before `tabrail-tmux ensure` gives the tabs still without a group the one of their folder.
tabrail.tmux sets the hooks it needs, `@resurrect-hook-post-save-all`, `@resurrect-hook-pre-restore-pane-processes` (the width,
below) and `@resurrect-hook-post-restore-all`, unless one already holds a command of yours — then call `tabrail-groups-keep save`,
`width` or `load` from it yourself (and `tabrail-claude-keep save` or `load`, below).

The sidebars' width is such an option too: a dragged border sets the global `@sidebar_width`, and after a server restart (a reboot) the
restored sidebars went back to 26. `tabrail-groups-keep save` keeps it in `$XDG_STATE_HOME/tabrail/width`, and `tabrail-groups-keep width`,
first in the `@resurrect-hook-pre-restore-pane-processes` hook (with a hook of your own there, call it from it), sets it before resurrect
types anything. A restore gives back what was saved: a `@sidebar_width` your tmux.conf sets is saved like a dragged one, so after editing
that line, save once before the next reboot. Nothing is saved while a restore runs.

A split tab comes back split: resurrect restores its panes, their folders and the layout, with the sidebar and the reader bar or its slot
where they were, and each Claude pane resumes its own conversation (below). `tabrail-tmux restart` renews only the sidebars, slots, corners
and panels: every work pane of a split tab keeps its process and its screen.

A Claude tab comes back in its own conversation. Resurrect types the `@resurrect-processes` entry that matches a pane's saved
command, and `claude --continue` picks the newest conversation of the folder: eight tabs in one folder came back as one
(GitHub issue #96). `tabrail-claude-keep save`, the third command of the post-save hook, writes
`$XDG_STATE_HOME/tabrail/claude`: resurrect's name for each pane that runs an interactive Claude (`SESSION:WINDOW.PANE`), a tab,
and the session id of Claude's record (`$CLAUDE_CONFIG_DIR/sessions`, else `~/.claude/sessions`). A record counts when it is
interactive (the reader bar's `claude -p` and its `@reader` pane are no tab's conversation), its id is 36 hex digits and
dashes, its process runs under that pane's shell and it is the pane's newest; no save is made while a restore runs or when tmux
fails. `tabrail-claude-keep load`, a hook of every resurrect restore that runs once every pane exists and before anything is typed, gives each
pane the file names the pane option `@resume_claude` (the indices are exact then; a sidebar that `tabrail-tmux ensure` splits in later
moves them). `tabrail-claude-resume claude` is what the restore types: it reads its own pane's option, once, and execs
`claude --resume ID`, else `claude --continue`. It assumes one thing about Claude: a conversation is the file
`$CLAUDE_CONFIG_DIR/projects/*/ID.jsonl` (else under `~/.claude`), which it only looks for, never opens; one Claude has cleaned up
is no file, and the tab gets `--continue`. If Claude ever moves its transcripts, every id reads as gone and the tabs silently get
`--continue`, as before: two Claude tabs of one folder showing the same conversation after a restore is how you would notice.
Nothing of the helper stays between the pane's shell and Claude, so Ctrl+Z, the pane's program name (the sidebar's mark and
the tab's name go by `claude`) and the next save's command line are Claude's own. vmConfig's entry, with `withproxy` first because it
is a function of the pane's shell and no script can call it (`->~/Dev/tabrail/tabrail-claude-resume claude` where there is none):

    set -g @resurrect-processes '... "~^claude( --(continue|resume)|$)->withproxy ~/Dev/tabrail/tabrail-claude-resume claude" ...'

A missing or unreadable file, a pane without a line, a line that is no id: `--continue`, as before. The save runs in tmux's
environment and the helper in the pane's shell: if you set `XDG_STATE_HOME` or `CLAUDE_CONFIG_DIR`, set it for both, or the helper
reads another file or looks for the transcripts elsewhere and the tabs get `--continue`.

The reader bar idles while a restore runs, and learns of one from a mark, not from a process scan:
tabrail.tmux also sets `@resurrect-hook-pre-restore-all` (unless it holds a command of yours), which
stores the restore script's pid in the global option `@tabrail_restore`, and the post-restore hook
above clears it. A mark counts only while that pid is alive and is a `restore.sh` of tmux-resurrect: one
a restore left by dying, or one that a post hook of your own never clears, holds the bar for no longer
than that restore lived. With a pre hook of your own, run `tmux set -g @tabrail_restore $$` in it, or
the bar moves while the restore still builds the tabs.

## Keys

Every key of tabrail is one row of `tabrail-keys.list`: the bindings of the tmux files it sources (`tmux`), the letters of Ctrl+Space's menu (`menu`) and the keys that a program reads, a dashboard panel, a popup or the todo corner (`pane`). Five fields with a TAB between them (the first line says so: an editor that turns a TAB into spaces fails the test and names the line). The keys page shows the rows by group in a popup: Ctrl+Space then `?`, or `?` in the tab walk (`sidenav`) and the pane keys (`panes`), which are the two keys that open it (every Alt letter is taken, by the shell's own keymap or by tabrail). `j` and `k`, the arrows or the wheel scroll a line, Space and `b` a page, `g` and `G` the ends, `q` or Esc close it; nothing wraps (a line is cut at the width), a terminal of 10 rows scrolls, and the screen, the mouse reporting and the terminal modes are put back on every way out. `tabrail --keys FILE` is the page (`src/keypage.rs`), `tabrail-keys-page CLIENT` the popup, `tabrail-keys-page --md` the table below.

`test/tabrail-keys-test` fails for a keyboard binding that `tabrail.tmux` makes or changes (a server that sourced it against one that did not) with no row of `tmux`, for a row of `tmux` with no binding, for a letter of the menu with no row of `menu` and a row with no letter, for a line of the list of another shape, and for a README table that is not what `tabrail-keys-page --md` makes of the list. The mouse bindings of the sidebar (155 on tmux 3.8: clicks, drags, the wheel; the test pins the number) are plumbing and have no rows: the test leaves them out by the name of the key, proves each one a mouse key and counts them. The rows of `pane` cannot be looked up (a program reads those keys), so they are kept by hand; the user's own entries of Ctrl+Space's Tools section are in no list of this repo. A new key gets a row, and `tabrail-keys-page --readme` rewrites the table below after any change of the list.

<!-- keys:begin -->
| Group | Key | What |
|---|---|---|
| Tabs | Alt+Up | the previous tab of this tab's group, in the order the sidebar draws |
|  | Alt+Down | the next tab of the group |
|  | Alt+Left | the first tab of the previous group that is drawn and not folded |
|  | Alt+Right | the first tab of the next group |
|  | Alt+0 | the Claude that waits longest: its tab, the keyboard in its pane |
| Tab walk (table sidenav: Ctrl+Space s) | Up or k | the previous tab of the group; the table stays |
|  | Down or j | the next tab of the group |
|  | Left or h | the first tab of the previous group |
|  | Right or l | the first tab of the next group |
|  | Space | fold or unfold this tab's group |
|  | Enter, Escape, q | leave the table (any other key leaves too) |
|  | ? | this page |
| Panes (table panes: Ctrl+Space p) | Left or h | the work pane to the left; never the sidebar, the bar, a slot or a corner; the table stays |
|  | Right or l | the work pane to the right |
|  | Up or k | the work pane above |
|  | Down or j | the work pane below |
|  | v or \| | split the pane side by side, the new one has the keyboard |
|  | - | split the pane stacked |
|  | x | close the pane (never the last one: close the tab) |
|  | Enter, Escape, q | leave the table (any other key leaves too) |
|  | ? | this page |
| Dashboard | Alt+v | open the dashboard; in it, back to the tab left |
|  | Alt+e | in the dashboard, the keyboard to the next panel (elsewhere the key goes on to the pane) |
|  | Alt+o | in the dashboard, the panel with the keyboard takes the whole page, or gives it back |
| In a dashboard panel | j k, wheel | move the selection, never out of the panel |
|  | Up Down | move the selection; past the first or last row the keyboard goes to the panel above or below |
|  | Left Right | the keyboard goes to the panel to the left or right (in an open CI run or a backup page: back) |
|  | Enter | act on the row: show the tab, open the run or the details in place |
|  | Esc | give a grown page back, leave an open run |
|  | l c r | in the CI panel: the log of an open run, stop and restart the selected or open run |
|  | u d | in the connections panel: take a host up or down (d asks) |
| Chat gate | Alt+r | the chooser for this tab's Claude: Push and Merge values, and the review |
|  | 1 2 3 4 | in the chooser: Push blocked, once, allowed, default |
|  | 5 6 7 8 | in the chooser: Merge blocked, once, allowed, default |
|  | 9 | in the chooser: the review in lazygit, for a chat with commits waiting |
|  | r | on an agents row whose chat has a mark: the same review |
| Settings | Alt+i | the settings page |
|  | j k, Enter, Space, q | in the page: move (the arrows too), switch a row, close it (Esc too) |
| With a prefix (yours may be None) | prefix M | move this tab to a group |
|  | prefix t | show or hide the todo corners |
|  | prefix & | close this tab, asks first |
|  | prefix Space | the next layout, the sidebar stays where it is |
| Ctrl+Space menu | w | the Claude waiting longest |
|  | Tab | the tab tree |
|  | c | a new tab |
|  | m | move this tab to a group |
|  | x | close this tab, asks first |
|  | s | the tab walk (table sidenav) |
|  | 1 | the chat's Push: cycles blocked, once, allowed, default (greyed with no Claude) |
|  | 2 | the chat's Merge, the same |
|  | 3 | the chat's Review (N): lazygit on what waits (greyed where nothing does) |
|  | 4 | the chat's done switch: Tell me when it is done, on or off (greyed with no Claude) |
|  | v | split beside |
|  | b | split below |
|  | k | close this pane, asks first |
|  | p | the pane keys (table panes) |
|  | y | copy mode |
|  | d | open or leave the dashboard |
|  | n | the dashboard: next panel |
|  | z | the dashboard: this panel full |
|  | i | the settings page |
|  | ? | this page |
|  | u | restart the sidebars |
|  | r | reload tmux.conf |
|  | C-Space | send Ctrl+Space on to the pane |
| Sidebar (mouse) | click | a tab: go there; a group's name: fold it; the time of a group or tab: its timer |
|  | drag | a tab or a group, onto another row |
|  | right click | the menu of a tab, a group or the empty space |
|  | wheel | scroll a list longer than the pane |
| Todo corner (a click grows it) | j k, arrows | select an item |
|  | a e x d | add, edit, finish, delete |
|  | 1 2 3 | the item's level: high, normal, low |
|  | Enter or i | show where the selected item came from, again hides it |
|  | Esc | shrink the corner and give the keyboard back (a click elsewhere or a tab switch does too) |
<!-- keys:end -->

## Files

The tests are in `test/`, beside the file each one covers in the rows below. Run them from the
repo root, one at a time: `./test/tabrail-reader-test`. A test reaches the scripts it drives through
`$R` (the repo root) and its own sibling files through `$D`, both set by `test/tabrail-test-lib`, whose `check LABEL COND` and `checkp LABEL NAME COND …` (a check of several parts, a FAIL naming those that did not hold) print one line each.

| File | Job |
|---|---|
| `src/*.rs` | The sidebar: `main.rs` loop, `args.rs` its arguments (which mode it is, `--version`, `--help`, `--theme`, an unknown one refused with exit 2, a second sidebar in a window refused; tests in `args/tests.rs`), `control.rs` its tmux connection (commands with their replies, notes, which `link.rs` carries to `hub.rs`, with `link/dial.rs` finding or starting the hub, `hub/state.rs` who is connected and whose reply is whose, `hub/out.rs` tmux's output (the panes' `%output` goes to `hub/osc.rs` the OSC 9;4 scanner, `hub/watch.rs` and `hub/pane.rs` what each pane has set and the commands that follow (`hub/watch/waits.rs` after a wait), `hub/flood.rs` the flood guard; `hub/side.rs` what the hub does with what tmux says) and `route.rs` which notification a hidden sidebar gets; `hub/state/tests.rs` and `hub/state/tests/own.rs`, `hub/out/tests.rs`, `hub/osc/tests.rs`, `hub/watch/tests.rs`, `hub/watch/tests/holds.rs`, `hub/watch/tests/backoff.rs` and `hub/watch/floods.rs`, `hub/flood/tests.rs`, `route/tests.rs` their tests), `model.rs` the tabs themselves (one per window: its active content pane's fields, how many content panes there are and which runs claude; `model/tab.rs` the Tab and the pane its record and a jump into it go by, `Tab::record_pane` and `Tab::jump_pane`; `model/tests.rs` and `model/tests/winner.rs` its tests), `groups.rs` the group tree from the groups file (`groups/tests.rs` its tests), `name.rs` tab names, `ssh.rs` ssh tab names and destinations, `program.rs` the program after a name, `draw.rs` screen (`draw/tests.rs` its tests: what `changes` writes, the cursor left at home), `draw/pin.rs` the dashboard's pinned row (`draw/pin/tests.rs`), `draw/block.rs` the agents block pinned under it (`draw/block/tests.rs`, `tests/{cells,rows,screen}.rs`), `draw/diff.rs` `changes`, `drag/agent.rs` a click on its line, `draw/view.rs` the window onto a list longer than the pane (`draw/view/tests.rs` and `tests/{world,sweep,follow,wheel}.rs`; `draw/view/wheel.rs` the view as a frame knows it and the offset a wheel's notches lead to; the ghosts' side in `ghost/tests/scrolled.rs`, `scrolled/groups.rs`), `draw/tree.rs` the groups that show and their guides (`draw/tree/tests.rs`, `draw/tree/tests/look.rs` its tests), `head.rs` a group's header row (`head/tests.rs` its tests), `row.rs` a tab's row (`row/tests.rs` its tests, `row/tests/progress.rs` the progress ones, `row/tests/count.rs` the split tab's count, `row/tests/idle.rs` and `status/tests/idle.rs` an idle Claude giving way to the active shell, `status/tests/split.rs`, `agents/rows/tests/split.rs` and `draw/pin/tests/panels.rs` a split tab's state, list row and pinned row), `progress.rs` what a tab's `@progress` makes of the row (its parse, the glyph, the percent, when it ends), `input.rs` mouse (the wheel is `Event::Wheel`, never a click; `input/keys.rs` the panels' keys and clicks read whole, `input/pump.rs` Esc told from the head of a sequence, `input/tests.rs`, `input/pump/tests.rs` their tests), `grown.rs` a panel with the whole page, its back mark and Esc (`grown/tests.rs` its tests), `agents.rs` the dashboard's agents panel with `agents/rows.rs` the rows, their order and what a row says (`agents/rows/tests.rs` its tests) and `agents/select.rs` the selection and what the keys and clicks do, `backup.rs` its backup panel (`tabrail --backup`, the git panel's twin: `backup/parse.rs` the lines `kind id name ref state since [url [note]]`, `backup/rows.rs` the table and its order (failed, late, running, ok), `backup/source.rs` the options (`@tabrail_backup`, `@tabrail_backup_every`) and the command's turns, `backup/screen.rs` the rows, `backup/select.rs` the keys and presses and Enter's note and URL or the page it asks for, `backup/open.rs` and `backup/open/screen.rs` a backup's page of items, `backup/turn.rs` a turn's keys and lines; `backup/*/tests.rs`, `backup/screen/hint.rs`, `backup/select/opens.rs`, `backup/open/tests.rs`, `backup/open/screen/tests.rs`, `backup/turn/tests.rs` and `backup/turn/lines.rs` their tests), `git.rs` its git panel (`tabrail --git`, the CI panel's twin: `git/parse.rs` the lines `kind id name ref state since [url [note]]`, `git/rows.rs` the table and its order, `git/source.rs` the options and the command's turns, `git/screen.rs` the rows, `git/select.rs` the keys and presses; `git/*/tests.rs` their tests), `ci.rs` its CI panel with `ci/source.rs` the options, the command's turns and how old the rows are, `ci/job.rs` the command run with a limit and killed with its children, `ci/select/act.rs` and `act/plan.rs` the keys `r` and `c` (`ci/select/act/tests.rs`, `act/plan/tests.rs`), `ci/open.rs` the run opened in place with `ci/open/{read,keys,screen,stage,clean}.rs` (the reads of its stages and log, its keys, its screen, the stage lines, a log's escape sequences cut out whole; `ci/open/*/tests.rs` their tests), `ci/select/press.rs` a press on a row (`ci/select/press/tests.rs`), `ci/turn.rs` a turn's run to open and its lines, `ci/runs.rs` the lines, the table and what shows, `ci/screen.rs` the rows, `ci/age.rs` the times and `ci/select.rs` the selection and the URL (`ci/*/tests.rs` their tests), `conn.rs` its connections panel with `conn/config.rs` the ssh config as text, `conn/procs.rs` the user's ssh processes from `/proc`, `conn/net.rs` the listening sockets, the ports a process holds and the VPN interfaces, `conn/scan.rs` one scan of the machine, `conn/rows.rs` the rows and their order, `conn/screen.rs` the screen and the details and `conn/select.rs` the selection (`conn/*/tests.rs` their tests), `turn.rs` a turn of the loop (a drag's moves without tmux; `turn/wheel.rs` the wheel's notches of a turn as one write of the offset, `turn/wheel/tests.rs`) and `frame.rs` what a turn asks tmux (both covered by `tabrail-tab-drag-test`), `drag.rs` left button, `ghost.rs` a dragged row's ghost with `ghost/tab.rs` a tab's spot, `ghost/group.rs` a group's folded-header ghost and `ghost/level.rs` the levels a row offers it and the column's pick, `drag/tab.rs` and `drag/group.rs` their drops (`drag/tests.rs`, `drag/tests/moves.rs`, `drag/tests/plus.rs`, `drag/tests/tree.rs`, `ghost/tests.rs`, `ghost/tests/home.rs`, `ghost/tests/order.rs`, `ghost/tests/pinned.rs`, `ghost/tests/tree.rs` their tests), `menu.rs` right-click menus, `menu/group.rs` a group's menu, `timer.rs` group timers (`timer/tests.rs` its tests), `record.rs` what each Claude's session record says, per pane (`record/tests.rs` its tests), `status.rs` what a tab shows right of its name, the record correcting the state no hook reported (`status/tests.rs` its tests, one per row of the rules, `status/tests/edges.rs` the cases around them), `width.rs` one width for all, `shown.rs` whether its tab is shown (`shown/tests.rs` its tests) |
| `src/ctl.rs`, `src/ctl/` | The commands a panel's keys run, with no panel in it: `ctl.rs` a `Req` (program, arguments, limit), one at a time, the last row's line (question, message, what runs), `ctl/ask.rs` the question `y` answers and which keys cancel it, `ctl/job.rs` the command under `timeout` in a session of its own (never killed by a drop, output capped, a stream held by a detached process no stall), `ctl/note.rs` its end in words; the connections panel's `u` and `d` (`conn/select/act.rs`) and the CI panel's `r` and `c` (`ci/select/act.rs`) use it |
| `src/chat/` | `tabrail-chat`: `main.rs` loop and drawing, `chat.rs` keys and claude's events, `session.rs` claude across restarts (`--resume`, and letting it go when idle; `session/tests.rs` its tests), `claude.rs` the claude process, `stream.rs` its stream-json lines, `json.rs` JSON, `view.rs` the conversation, `input.rs` the input, `keys.rs` keys, `mouse.rs` wheel and clicks, `term.rs` the terminal and its pane's history, `idle.rs` when to let claude go (`idle/tests.rs` its tests), `opts.rs` the options a restart is given, `bar.rs` the reader bar's height and buttons, `tmux.rs` its pane and `tabrail-reader size` |
| `tabrail.tmux` | What tmux.conf loads: the mouse (`tabrail-mouse.tmux`), hooks, prefix M, & and t, Alt+0, the dashboard's keys (`tabrail-dash.tmux`), the tab-walking keys (`tabrail-keys.tmux`), the pane keys' table (`tabrail-panes.tmux`), and the resurrect hooks (`tabrail-resurrect.tmux`) |
| `tabrail-resurrect.tmux` | The hooks tmux-resurrect calls, set unless a command of yours holds one: post-save, pre-restore and post-restore for each tab's group and the sidebars' width (`tabrail-groups-keep`), post-save for each Claude tab's conversation (`tabrail-claude-keep save`), pre-restore-pane-processes for giving each pane its id (`tabrail-claude-keep load`), pre-restore for the reader bar's restore mark (`@tabrail_restore`, post-restore clears it) |
| `tabrail-mouse.tmux`, `tabrail-mouse-mod.tmux` | The mouse bindings: clicks and drags passed to the sidebars without moving the keyboard there, a press into a dashboard panel that gives it the keyboard and goes on to it (`MouseDown1Pane` only), their right-click menus, the drag mark `@sidebar_drag` (1 from a press, second or third click in a sidebar; out once that drag is seen outside it or let go outside it, kept until the next press; unset by every other press and by a release over a sidebar; while set, a drag or release outside a sidebar neither resizes, copies nor reaches a pane), `@tabrail_out` the command that marks it out and `@tabrail_no` the one that clears it and redraws, for configs that rebind these keys; `-mod`: the same keys with shift, meta or ctrl held, which tmux leaves unbound or hands to its move-pane and new-pane overlays |
| `tabrail-tmux` | Housekeeping from the hooks: a sidebar (and a reader slot, and a todo corner) for every tab, a new tab's group (the longest folder holding it), restart (sidebars, then every slot renewed and the corners' and the dashboard panels' programs), a second dashboard closed, close tabs with only a sidebar (and the reader pane or its slot, and the corner), the menus' Close |
| `tabrail-corner`, `tabrail-corner-run` | The todo list in every tab's top-right corner, the bash side: a borderless floating pane (`@corner`) made (as wide as it may be and one row: its program fits it), hidden (`@corner_hide`, prefix t) and shown with the active pane left alone, `ensure` deciding it all from one `list-panes` and one awk pass, asking each corner to fit again (C-r) and keeping `@corner_on` for the hooks; `run` execs `tabrail --corner` in place; `-run` (sourced): the folder of the locks and stamps and the one watcher per tmux server that makes the corners again once the list stops being empty |
| `src/corner.rs`, `src/corner/` | A corner's own program (`tabrail --corner`): `corner.rs` its loop (the list's file once a second, the terminal's size, a key), `state.rs` the list as `tabrail-todo list` prints it and the selection, `block.rs` the Small block and `cap`, `big.rs` the Grown block (scrolled, with the detail, the field or a refusal on the keys row), `tmux.rs` the fit (resize, `move-pane -P top-right`, `@corner_at`), `keys.rs` the keys and mouse reports it reads, `act.rs` and `field.rs` what they do (every write through `tabrail-todo`), `menus.rs` the row menus (one file per row, as `src/menu.rs` writes the sidebar's), `list.rs` and `term.rs` the list and the terminal; unit tests beside each |
| `test/tabrail-corner-restore-test` | The todo corners across a real resurrect save, kill-server and restore, with the entry the README names for them: every tab one floating corner before and after, none left tiled, no pane more than before but the saved reader's |
| `test/tabrail-corner-test`, `test/tabrail-corner-test-fit`, `test/tabrail-corner-test-big`, `test/tabrail-corner-test-edit` | The todo corner on throwaway tmux servers with the list in a temp file and every tmux call of `tabrail-corner` and `tabrail-todo` logged: no corner while the list is empty and one per tab of both sessions within a second of the first add, the Small block, a multibyte tag measured in characters, an add and a hand edit of the file, a new tab, prefix t (hidden, an add and a restart while hidden, shown current), what it leaves alone (a tab's own panes, Duplicate with the corner active) and the calls an idle corner and a tab switch cost it (none), and the watcher letting go of its lock with its server; `-fit` (sourced): a zoomed pane, a third session resized 160 → 100 → 60 → 41 → 160 columns with the block it cuts to at 33 and 20, a corner's program in a tiled pane, a tab left with only its sidebar, slot and corner; `-big` (sourced): a real click into tab 1's corner and the keys, the field, the row menus and the detail in it, a hand-typed line's level refused, an agent adding underneath, 40 items scrolling, and the small form back after a click into the work pane, a tab switch and Esc; `-edit` (sourced): the states the matrix does not name, over a list written whole so every row is at a known index — the arrows, `e` writing the item its field was opened on and not the one an arrow moved to, `e` on a hand-typed line refused, a click selecting the row it lands on, the detail line of an item that has one, a text starting with a dash, a row menu for an item whose text carries a quote and a brace, and a corner with its field still open made small by a tab switch and by a click into the work pane |
| `tabrail-dash`, `tabrail-dash-keep`, `tabrail-dash-grow`, `tabrail-dash-go`, `tabrail-dash-build`, `tabrail-dash-panel` | The dashboard tab: `toggle` (show the session's one, or make it under a lock: one `new-window` that also sets `@dash`, then agents, CI and git side by side over connections and backup (`-build`, sourced: the panes and their sizes, `bottom` and `widths` for the bottom row, 35% of the rows and half the width each, the top panels a third of the page each), each tagged `@dash_panel` and `@dash_told`), `focus` (the next panel, a grown one back first), `restart` (every panel again; a pane of the old system panel is closed); `-go` (sourced): `go PANE DIR`, the keyboard to the panel that lies that way (the panes with a `@dash_panel` of the window, the cells that touch, the most shared; nothing for a grown panel or one that no longer has the keyboard); `-grow` (sourced): `grow` (a panel takes the page by `resize-pane`, `@dash_big` on it, the axes where the panel in its row or the other row is), `shrink` (the layout back, scaled to the window's size now) and `regrow`; `-keep` (sourced): `save` and `load`, which resurrect's hooks call (the panels' session, window and pane indices in a file, as `tabrail-groups-keep` does for groups; a restored panel is a plain shell with no option and a title its prompt overwrites), and `ensure` (a session's second dashboard closes); `-panel`: the stand-in a panel runs where the binary is older than its mode (the agents panel is `tabrail --agents`, the CI panel `tabrail --ci`, the connections panel `tabrail --conn`, the backup panel `tabrail --backup`), its name, ❯ while it holds the keyboard and what it was told |
| `tabrail-dash.tmux` | The dashboard's keys, Alt+v, Alt+e and Alt+o as root bindings, the `window-pane-changed[51]` hook that tells a panel it gained or lost the keyboard, the `session-window-changed[52]` one that gives a grown page back (it unsets the old `[51]`, which also swapped the old system panel's program), and `window-resized[51]` that grows it again |
| `test/tabrail-dash-row-test` | The dashboard's pinned row on a throwaway tmux server with prefix None and real SGR presses, moves and releases: no row without a dashboard and a work tab called `dashboard` an ordinary one, the row second above both groups with its glyph, no program mark with a panel active hidden or shown, the window still in Default and no Default header for it, a click on it, on a group's header and on the tab row under it, a drag from it and a tab let go on it or on the blank row under it (nothing moves, no ghost), its menu (Close only) and Close |
| `test/tabrail-dash-test`, `-keys`, `-edge`, `-restore` | The dashboard on throwaway tmux servers with prefix None and every key a real one sent to the outer server, no mouse event: Alt+v from tab 3 and again, ten presses and four at once, the layout (the bottom row 35% of the rows, half the width each), the keyboard in the agents panel, Alt+e through the five panels and out of a program that reads every key, what each panel was told, the key in a work tab reaching its pane, a work tab called dashboard left alone, the sidebar row, a corner kept out of the dashboard and closed if one lands there, a restart, a second dashboard closed, a failing `new-window` leaving nothing, all panels closed; `-restore` (sourced): a real resurrect save and restore, the panels found again from the saved file and respawned, none a stray, a second ensure changing nothing |
| `test/tabrail-dash-agents-test`, `-marks`, `-keys` | The agents panel (`-marks`: the mark of each class in its colour, `marks shapes` and back) on throwaway tmux servers with stand-in Claudes (`@claude` and `@claude_waits` set by hand, no record) and prefix None: the rows in Alt+0's order with Alt+0 walking the same tabs, each state text the sidebar row's, a change and an exited claude within a second, a Claude started in a shell tab, a click on a row and one below them, then (sourced) `j`, `k`, the arrows and Enter with no mouse event, `❯` only while the keyboard is in the panel, the selection kept on its tab as the rows reorder, a hidden page drawing and ticking nothing, no `@sidebar` and no child of the panel, one control client, the line of a session with no claude |
| `test/tabrail-dash-old-test` | What an older dashboard leaves behind, on throwaway tmux servers with prefix None: a dashboard with the old sixth panel (a pane tagged `system`, a `sleep` for its program) after `tabrail-tmux restart` (that pane closed, nothing run in its place, the sidebar, the other tabs and `@sidebar_width` as they were), closed and opened again (five panels, half the page each), a save made with six panels and `tabrail-dash load` (the system line's restored shell closed, five panels respawned, no stray), `tabrail-dash.tmux` sourced twice over the old `session-window-changed[51]` hook (unset, one `[52]`), and no old process under the server |
| `tabrail-panes`, `tabrail-panes.awk`, `tabrail-panes.tmux` | Split, close and move between a tab's work panes from the keyboard: `tabrail-panes ACTION WINDOW PANE [CLIENT]` looks once (`list-panes`, one line a pane: place, size, the sidebar, bar, slot, corner and dashboard marks), `tabrail-panes.awk` decides (the pane to split or close, the nearest work pane that way, a refusal's message), then one `split-window`, `select-pane` (with `kill-pane` behind it) or `display-message`; `tabrail-panes.tmux` (sourced by `tabrail.tmux`) is the key table `panes` and no root key. Never a resize or layout command |
| `tabrail-menu`, `tabrail-menu-items`, `tabrail-menu-chat` | Ctrl+Space's menu (above): `tabrail-menu CLIENT PANE` reads the option, the client's rows and the window's panes in one tmux process (`display -p` and `list-panes`), puts the sections of `tabrail-menu-items` (the entries as tmux.conf text, sourced) and the Chat section of `tabrail-menu-chat` (sourced: the chat's Push, Merge, Review and done switch from what the gate's own functions say) under greyed headings, adds the lines of the `@tabrail_menu_extra` file as Tools (blank, `#` and trailing backslash handled, nothing else read by bash) and sends the text to `source-file -`; headings, then the separator before `send Ctrl+Space`, then the done switch, are left out of a client too short for them, tmux rejecting the text opens it without Tools and says why; status 0 for all that can happen in use (a call with no pane id exits 1) |
| `tabrail-keys.list`, `tabrail-keys-page`, `src/keypage.rs`, `src/keypage/` | The keys page (Keys, above): `tabrail-keys.list` is the one list of tabrail's keys (five fields with a TAB: WHERE `tmux`, `menu` or `pane`, GROUP, KEY, REF, WHAT), `tabrail-keys-page CLIENT` opens it in a popup (`display-popup`, `run-shell -b`, the menu's `?` and `?` in the tables `sidenav` and `panes`) and `--md` makes README's table of it; `tabrail --keys FILE` (`keypage.rs`, `keypage/lines.rs`: the rows and the lines at a width, none wider than it) draws it, reads the keys with `input::keys` (the wheel, `j k`, arrows, Space, `b`, `g G`, `q`, Esc), writes a frame in one write and puts the screen, the mouse reporting, the cursor and the terminal modes back on every way out; no tmux call, no sidebar, no hub |
| `tabrail-nav`, `tabrail-nav.awk`, `tabrail-keys.tmux` | Alt+Up, Alt+Down, Alt+Left, Alt+Right (and Alt+i, the settings page: `tabrail-settings`, and Alt+r, the chat gate's chooser: `tabrail-gate-pick`) and the key table `sidenav`: `tabrail-keys.tmux` (sourced by `tabrail.tmux`) binds them as root keys and the table's, each running `tabrail-nav tab\|group -1\|1 WINDOW CLIENT` or `fold WINDOW CLIENT` (`run-shell` without `-b`, so a quick press reads the window the last one chose); `tabrail-nav` looks with one `list-windows -a` (window, `@dash`, `@group`, the global `@sidebar_fold`) and `tabrail-groups tree`, `tabrail-nav.awk` works out the order the sidebar draws (`src/draw.rs`, `draw/tree.rs`: change them together) and `tabrail-nav` makes at most one `select-window`, a one-second `display-message` on the client at an end, or `tabrail-act fold` |
| `src/look.rs`, `src/look/class.rs`, `src/look/text.rs` | The chat's class and mark (look story 1), the text of its line in the agents block (story 2: `text.rs`, `text/tests.rs`): `look.rs` the settings keys `marks` and `agents` (`TABRAIL_AGENTS`), `shapes(file)` and `agents(file, force)`, `class.rs` `of(tab, now)` (one of five classes or none, from `status::status`, `@finished` and the gate's mark, `unseen` the one place that decides done) and `mark(class, shapes)` (the glyph and the palette key); `class/tests.rs` the table of every state `status.rs` knows, `class/tests/marks.rs` the marks |
| `src/settings.rs`, `src/settings/` | `tabrail --settings`, the settings page: `settings.rs` the keys and the loop (a process of its own in a popup, no hub), `file.rs` the settings file (its path, its lines kept, an atomic write), `rows.rs` the rows (a feature, a value of the gate or a `Choice` with a list of its own) and what each reads, writes and needs, `env.rs` what it reads of the machine once (`jq`, `lazygit`, settings.json, the `@tabrail_*` options), `page.rs` the lines; `tests.rs` and `tests/{rows,page}.rs` their tests |
| `tabrail-gate-pick`, `src/menu/chat.rs` | Alt+r (`tabrail-keys.tmux`) and the entries at the end of a Claude tab's right-click menu: `tabrail-gate-pick WINDOW CLIENT` finds the tab's chat (the one Claude pane, else the pane `@claude_multi` names, else the first: `Tab::chat`, `tabrail-jump`'s rule), says so on the client if there is none or `Chat menu` is off, and shows Push and Merge, blocked, once, allowed and default, numbered, in `tabrail-pick`'s popup (a ninth choice, `Review (N)`, for a chat with a mark: the pick leaves a word in a file and this call, which the chooser's popup returns to, starts the review); `menu/chat.rs` writes the same eight into the tab's menu file (and after them the done switch, `menu/chat/done.rs`), with the chat's values and what default resolves to (`File::project`, the origin of the chat's repo from `git remote get-url origin`: `menu/chat/origins.rs` keeps the answers, starts a thread from the frame for the stale or missing ones and wakes the loop once if one is new) read once per write |
| `src/menu/chat/review.rs`, `src/menu/chat/done.rs`, `src/menu/chat/lazygit.rs`, `src/agents/select/review.rs`, `src/agents/select/keys.rs` | The review's Rust side: `Chat` (a tab's gate entries, its Review entry and its done switch apart: the Review entry needs 23 rows, the eight 22, the switch 24 and 25 with the Review entry: `TALL_DONE`), `done_entry` (the separator and `Tell me when it is done: on|off`, key 0, for a `%N` pane and nothing else), `review_on` (some tab marked, `review` and `menu` not off, lazygit on PATH), `review_entry` (`Review (N)`, `Review` for a merge's mark, key 9), `Lazygit` (the PATH look kept a minute: one `stat` per folder on the frame, the one thing of the menu that is not on a thread), the agents panel's `r` (`review`: the command for tmux, once a second at most) and `keys.rs` (one key of that panel as a function of the rows and the time: what it asks of tmux, a key behind a pending move dropped); tests beside them |
| `tabrail-gate-review` | Sourced by `tabrail-gate review PANE CLIENT [WINDOW]` and `--label PANE`: the mark read strictly, the terminal client, the popup of `env -u CLAUDECODE lazygit -p REPO`, the recount after it, and a message (a tmux format, so `#` and `%` doubled) for what is only not so; never an error status |
| `src/model/wait.rs` | `@gate_wait` as the model reads it: `parse` (strict: `COUNT;REPO` above 0, or `merge;REPO`), `Wait::mark` (`⇡2` for `row.rs`) and `Wait::note` (`push blocked, 2 commits` for the agents panel); `Tab.wait` is the chat's own |
| `tabrail-settings`, `tabrail-settings-read` | `tabrail-settings CLIENT` opens the page in a popup (Alt+i, the empty-space menu's Settings…); `tabrail-settings-read` is the file's reader for bash, sourced by the gate's scripts (`settings_get`, `settings_project`, in `REPLY`, no fork) |
| `tabrail-gate`, `tabrail-gate-resolve`, `-words`, `-self`, `-forms`, `-gh`, `-check`, `-prepush`, `-review`, `tabrail-gate-hooks/` | `tabrail-gate check\|value\|set\|setup\|project\|review` (the chat gate, above); `-review` is the review's popup and recount; `tabrail-gate-resolve` is the resolution (`gate_value`, `gate_file`, `gate_origin`) and the refusal's two functions (`gate_refuse`, `gate_wait`: the mark of what waits) that the hook and the git side source, `-words` the cutting of a command, `-self` the speed bump against changes of the gate, `-forms` the command forms (`gate_forms`), `-gh` its `gh` and `glab` part (`gate_gh`: which repo a merge names, from the words that are no option's value), `-check` the PreToolUse hook, `-prepush` the git side's gate and `tabrail-gate-hooks/` its folder (one dispatcher, `hook`, and a link to it for each hook name git runs); all are bash and `jq`, sourced files have no mode bit |
| `tabrail-jump` | Alt+0: this session's Claude tabs (`claude` running in any of the tab's content panes, as `model.rs` counts them), waiting before done and failed together, each oldest first by `@claude_waits` (none or not a number last, ties by index); goes to the one after the tab shown, wrapping, else the first; one tmux call to look, at most one to move: `select-window`, with `select-pane` of its Claude behind it in the same call for a tab of two or more panes (the pane `@claude_multi` names when it is a work pane of that tab that runs `claude`, else the first one, as `Tab::jump_pane` says) |
| `tabrail-reader`, `tabrail-reader-size`, `tabrail-reader-move` | The reader pane, a bar across the bottom (idle while a resurrect restore of this server runs, by the `@tabrail_restore` mark that `follow` and `fit` read in their one query): a slot in every tab, swap places with the shown tab's slot, start in it (keeping no scrollback, as a slot does), move away before its tab closes; every slot respawned with the current `tabrail-slot` (`renew`, for `tabrail-tmux restart`); its height as tabrail-chat asks (`size`); back across the bottom when tmux moved it or a slot; `-move`: what a tab switch decides on in one tmux call, the move in one more |
| `tabrail-slot` | A tab's slot: drops its pane's history and keeps tmux from moving a cleared screen into it (`scroll-on-clear`), marks its pane, then waits as a plain `sleep`, no shell, with a child named `tabrail-slot` (for resurrect); restored into a shell, it respawns its pane as itself |
| `test/tabrail-reader-test`, `test/tabrail-slot-test` | The reader bar's tests and its slots' (with ~/Dev/vmConfig's mouse config, and a resurrect save and restore that captures pane contents as her config does, so what the save really took is measured), on throwaway tmux servers; `-restart` (sourced): `tabrail-tmux restart` renewing the slots -- the bash of before story 5 replaced, a current slot respawned under its own pane id, the reader and a slot that just became one left alone, nothing done while `@tabrail_reader` is unset; `-save` (sourced): that save and restore, and the rows it took from each sidebar and slot |
| `test/tabrail-settings-test`, `-more` | The page by its real key on throwaway tmux servers with `XDG_CONFIG_HOME` and `CLAUDE_CONFIG_DIR` of the test's own and a stub jq and lazygit: the rows, q and Esc, a switch and a cycle in the file, the file over a server restart, the page and the bash reader on one file, a write that fails, a row that needs jq, lazygit or the hook, the menu entry |
| `test/tabrail-gate-test-wait` (+ `-more`) | What waits after a refusal, on a throwaway server with the real sidebars: a refused push of 2 and of 12 commits, a refused merge, an overwrite, nothing waiting, the repo of `-C`, `cd` and the cwd, the git side's refusal of a script, a merge that only names its repo, no pane, a pane that is gone, no commit, a path ending in `;`, junk, two Claudes in a tab, and the agents panel's note in a real dashboard |
| `test/tabrail-gate-test-review` (+ `-more`) | The review (above) on a throwaway server with the real sidebars and a fake lazygit first on PATH; one line per check |
| `test/tabrail-gate-test-menu` (+ `-more`: a real right click on a Claude tab, the key and its chooser, two Claudes in a tab, `Chat menu` off, a scrolled list, default as the hook resolves it, and the chooser's guards: a pane value that is none of the three, a popup whose environment names the chat's pane, a chat whose directory is gone), `test/tabrail-gate-test-slow` (a `git` that takes 1.5 s: the menu file has the entries with a plain default at once, a rename and another row's menu show at once, the chooser opens with a plain default, the label comes later, one lookup per path; a `git` of 3 s, which `timeout` kills, leaves default plain for good), `test/tabrail-gate-test-git`, `-git-more`, `-git-pins`, `-pins`, `test/tabrail-gate-test`, `-dirs`, `-more`, `-forms`, `-named`, `tabrail-test-lib-gate` | The chat gate: the forms, the speed bump, the merges that name a repo (`-named`) and the hook's exit codes with no tmux server (`-forms`), the values of two chats on a plain throwaway server, a merge's once in one tmux call (a `tmux` stand-in in a folder of its own counts them) and in a race of eight, the repo a form runs in (`-dirs`), the project line by origin URL in a worktree too, a restart, `project`, `setup`, and the settings page on the real `setup` output; `-git` runs git with Claude's env (CLAUDECODE=1 and the hooks folder) in scratch repos: refused, hers, allowed, once, the forms, the repo's own hooks first and in its own folder, up to date, no pane, a dry run, `--no-verify`, a broken setup; `-pins` pins what story 2's mutants left open; `tabrail-test-lib-gate` makes the scratch repos and runs the hook |
| `test/tabrail-args-test` | What `tabrail` does with its arguments and with a work pane, on a throwaway tmux server: outside tmux `--version`, `--help` and an unknown flag exit 0, 0 and 2; typed into a work pane they print a line each and leave `@sidebar` unset, so `tabrail-tmux restart` leaves its shell and history alone; a bare `tabrail` in a work pane of a window with its sidebar prints one line, exits 2 and sets nothing, the real sidebar untouched; the sidebar's own pane respawned by `restart` and a killed sidebar's window after `ensure` are sidebars again |
| `test/tabrail-ensure-test` | `tabrail-tmux ensure`'s wait during a resurrect restore, on throwaway tmux servers: a `tail` on `restore.sh` (a command line that only names it) holds nothing, a `bash …/tmux-resurrect/scripts/restore.sh` holds the next new tab's sidebar back until it ends |
| `test/tabrail-hub-continuum-test` | The hub's tmux client and continuum's restore decision on throwaway tmux servers: continuum's process pipeline (copied, and its own `number_tmux_processes_except_current_server` where the plugin is installed), run through a `ps` that shows only the test's own servers and clients (their environment names its `TMUX_TMPDIR`; your live tmux is never looked at), lists the server and its one attached client and no line of tabrail's, the number it compares with 1 is 1 (2 before the hub's client was renamed), the client is still the tmux executable with its arguments under the name `tabrail-hub-tmux`, a second session's hub changes nothing |
| `test/tabrail-hub-test` | One tmux control connection per session, on throwaway tmux servers: three sidebars, one hub, one control client and no tmux child of a sidebar's own; a switch through the hub; the hub killed (TERM, then -9, with a switch while it was gone): the sidebars draw again within 2 s, one new hub; restart; a second session with a hub of its own and the hub ending after its last sidebar; tmux gone, no hub and no socket left |
| `test/tabrail-osc-test` | The hub's reading of OSC 9;4 on a throwaway tmux server (a sequence written to a pane's tty is the program's output to tmux): set, ended by BEL and ST, cut over three lines, a percent over 100 or none, cleared, another OSC / a state 7 / malformed ones / a 100-byte garbage OSC set nothing and the scan goes on, reports faster than twice a second (the last stands, a clear is not lost), bytes that are no UTF-8, a claude pane left alone, a pane gone before the hub acts, the sidebars' replies not taken for the hub's own (100 commands of a client of the hub's socket while reports run), no output byte in any file, and a flooding pane (the sidebars answer as before, the hub reads next to nothing of it, the pane is read again once its window is quiet); the hub never restarted |
| `test/tabrail-osc-detached-test` | The flood guard with no terminal attached (the hub is tmux's only client): a flooding program's own counter keeps advancing while its pane is held back and the hub is sent next to nothing of it, and the pane is read again when the wait is up and, once its window is quiet, long before |
| `test/tabrail-move-test` | The reader bar's move in tmux calls, counted by a logging `tmux` first in PATH: a tab switch at most 4, `fit` with the bar or slot in place 1; a slot out of place and a zoomed tab without a slot switched to, and not one `pgrep` run by `tabrail-reader` (a logging one first in PATH too), on throwaway tmux servers |
| `test/tabrail-restore-test` | The reader bar idling while resurrect restores the server, with a stand-in `restore.sh` that evals the hooks as resurrect does: a restore running (the mark holds its pid; a tab switch, `slots`, `fit` and the layout hook do nothing), done (the post hook cleared it, `fit` and `slots` work again), killed without its post hook, a mark whose pid another process took, one that is no pid, and a restore of another server; the real restore is `test/tabrail-slot-test`'s, which notes the mark from a hook of its own mid-restore |
| `test/tabrail-chat-test`, `test/tabrail-chat-session-test` | `tabrail-chat`'s tests on a throwaway tmux server: what it shows and its keys; its claude's options, restarts and the way out |
| `test/tabrail-bar-test` | The reader bar sized by `tabrail-chat` in it (its height, buttons, away, tab switch, zoom), against the fake claude on throwaway tmux servers |
| `test/tabrail-groups-keep-test` | `tabrail-groups-keep` on a throwaway tmux server, state in a temp `XDG_STATE_HOME`: what save writes and leaves out, load back onto a tab without a group, a group a tab has kept, a window that is gone, a garbled line, no file, the sidebar width saved and set again, usage |
| `test/tabrail-progress-test` | `tabrail-progress` and the row it makes on a throwaway tmux server with the real sidebar: bad calls touch no server, the option's value and kept percent, the glyph and percent of each state in the shown tab's row, the shell rule, `run` (its exit statuses, the pane's command during it, Ctrl+C, TERM, stdin, the heartbeat, outside tmux); the age rules and the layout are in `cargo test` |
| `test/tabrail-claude-keep-test` (with `-hooks` and `-restore`) | The two scripts on a throwaway tmux server with a stand-in `claude` and `withproxy` as an exported bash function: what the save writes and refuses to trust (kind, `@reader`, id, pid, newest), what `load` and the helper do and when it falls back to `--continue`, the hooks, the entry (patched copy of vmConfig's `tmux.conf`, `stories/3-vmconfig.patch`), and three real resurrect save, kill-server and restore cycles (the third with slow shells and a sidebar split into the tab) |
| `test/tabrail-timer-test` | The group timers in the sidebar on throwaway tmux servers, state in a temp `XDG_STATE_HOME`: the menu's items (Default's, none for a name with quotes), start, stop, resume and reset by right-click, the time's colour, two groups, a second session, rename, folded, kill-server, a narrow sidebar, a garbled file, a group's last tab closed |
| `test/tabrail-colour-test` | A group's colour on throwaway tmux servers, the groups file a symlink to a temp copy: Colour… in the menus (none for Default or a name `clean()` changes), New group…'s palette tint (the first unused, in any case; Mustard once the old 25 are), the picker's swatches, current mark and search on colour names only, the pick in column 2 alone (link and mode kept), every sidebar, Esc, a hand-written tint, the group renamed meanwhile, the same tint again, a 50x20 client |
| `test/tabrail-timer-click-test` | A click on a group's time on throwaway tmux servers, real SGR presses: stop and resume (both sessions, fold state kept, folded too); beside it, the name, off the time, no time, a drag from it and a tab row as before; a nested header's time after its guide |
| `test/tabrail-tree-test` | Nested groups on throwaway tmux servers, the groups file a symlink to a temp file: a flat file drawn as before (a drag still moves its line), the tree's guides two columns per level, a click on a nested tab row, a folded parent counting its tree, a subgroup's fold kept, an empty leaf, an indented first line, `tabrail-groups tree`, Move to group…'s tree and a tab moved into a subgroup in every sidebar, a parent without tabs, rename keeping the indent (link and mode kept) |
| `test/tabrail-subgroup-test` | Creating a subgroup on throwaway tmux servers with real SGR clicks, the groups file a symlink to a temp file: the `+` on every header but Default's, New subgroup… and its field, the line after the parent's subtree with an unused tint and icon (link and mode kept), a new tab in it, a second session's sidebar showing it, the `+` opening the field in the terminal clicked, one level deeper, Esc and a blank name, a name that exists, no item on Default, a tab or empty space, a click on the name, off the `+` and a drag from it, a file indented by hand |
| `test/tabrail-nest-test` | Move into group… on throwaway tmux servers with real SGR clicks and keys, the groups file a symlink to a temp file: the item after Rename group and none on Default, the picker's rows (Top level, the tree without the group's own, indented) and its current mark at depth 0, 1 and 2, a nest (the file, link and mode kept, and main's sidebar), a move to the top level (the file and every sidebar of both sessions), the current parent, a top-level group to the top level, `nest` without PARENT, Esc, the group renamed while the picker is open, a last top-level tree of two lines, a nested last tree to the top level, a hand-written Default line left out, a group without a line, a 50x10 client |
| `test/tabrail-tree-drag-test`, `test/tabrail-tree-drag-test-writer` | The groups file's group writers as the sidebar calls them, with no drag involved, on throwaway tmux servers with the file a symlink to a temp file: what `move-group`, `nest` and `place` refuse (a non-sibling, Default, its own tree, a missing group, a `BEFORE` of another parent), the link and the mode kept; `-writer`, sourced by it: those refusals, a comment and a blank line moving with a tree, files indented by hand |
| `test/tabrail-group-drag-test`, `test/tabrail-group-drag-test-tree` | Dragging a group with its ghost on throwaway tmux servers with real SGR presses, moves and releases, the groups file a symlink to a temp file, every command the sidebars send logged by a tmux first in PATH: into the folded group above the ghost or after it by the pointer's column (the ghost's guides, that header lit), out to top level, one level out, each with the file diff the drop leaves, and 50 moves without a command to tmux; `-tree`, sourced by it: a whole tree moving together, the top blank row, last before Default, a row offering no level, let go at its start, let go in the next pane (no resize), every sidebar of both sessions after a drop, and a press and release on a header still folding it |
| `test/tabrail-tab-drag-test`, `test/tabrail-tab-drag-test-mark`, `test/tabrail-tab-drag-test-plain` | Dragging a tab with its ghost on throwaway tmux servers with real SGR presses, moves and releases (~/Dev/vmConfig's mouse config sourced if there, copies into a file, never the X selection), every command the sidebars send logged by a tmux first in PATH: into another group after a tab (the ghost's guides and reverse video, the header lit, a title change meanwhile, 50 moves without a command, two other sidebars after), first under a header, last in a folded group, a group without tabs of its own, no spot, back home, out into the next pane (no resize, no copy mode, the mark left out), a click, Default, let go on another row than the last move's; `-mark`, sourced by it: after a sidebar click and after a sidebar drag a drag in a pane (in copy mode or not) copies and a border drag resizes, the mark unset (after a double click too); a sidebar drag let go in the sidebar or in a pane in copy mode keeping a selection copies nothing; out over the border into a pane in copy mode, over the status line, skipping the border, let go right after leaving, started by a second click (no resize) and a tab switched by key mid-drag: no ghost, nothing run, out until the next press after a release outside; a double click and a press held still: the clock still ticks; the dragged tab's window killed mid-drag: the ghost goes, the clock ticks, nothing runs; `-plain`, sourced last with tabrail's own bindings re-sourced over vmConfig's copy: a drag let go in a pane copies nothing, a drag started by a third click resizes nothing over the border, a release carrying a modifier bit ends the drag, and a mark unset under a held drag ends it by the next frame |
| `test/tabrail-folder-test` | The folder a new tab joins a group by and opens in, on a throwaway tmux server, the groups file a temp file: the longest folder winning at any level whatever the line order, a name prefix, a tie after `~` expansion, a hand-written Default line never matched, a `new-window` in a subgroup's folder joining it, New tab in a group's own folder, in the first of its nearest ancestor with folders (one and two levels up) and at home, each in the group asked for |
| `test/tabrail-timer-state-test` | `tabrail-timer` and its state file alone, no tmux server: toggle, start twice, reset, rename, no file, usage, garbage dropped, racing writes |
| `test/tabrail-todo-test`, `test/tabrail-todo-test-item` | The todo list on a temp list file (`XDG_STATE_HOME`), the groups file and `@tabrail_todo` on a throwaway tmux server without sidebars: no folder before the first add, that add making folder and file, an agent's fields, a duplicate, a 4th add from one session and a 4th once its three are done, `--me` without a cap, `--tag`, a text and detail with a newline, a tab and an escape, 5 adds and 5 of one text at once from one session, 10 sessions at once, an add with no tmux server, the `sidebar-refresh` buffer, a symlink of mode 600 (its `.done` beside the target), `@tabrail_todo` plain and with `~`, the tag from the group and the git top-level, usage; `-item` (sourced last): `list`'s order and columns (a long tag cut), level, edit, done, the same text once done, delete, an unknown item, a line typed by hand (listed, kept, refused by level and edit, taken by done) and the last item leaving an empty list |
| `test/tabrail-hist-test` | tabrail's panes keep no tmux scrollback, on throwaway tmux servers: `scroll-on-clear` off on the sidebar, slot and reader panes and on no other, nine tabs shown again, the terminal resized to 120x30 and back, the reader bar grown and made small, one screen at most for a resurrect save to take, and 3000 lines written into every sidebar dropped by `tabrail-tmux restart` with a tab's own pane keeping its own |
| `test/tabrail-dash-arrows-test` | The arrow keys between the panels on a throwaway tmux server with prefix None and every key a real one, no mouse event, the real panels (two stand-in Claude tabs, a fake CI command, connections) and the reader bar: `→` and `←`, the row's end, the sidebar and the reader bar never getting the keyboard, `j` and `k` on the last and first row, `↓` and `↑` between agents and connections (with rows and with none), `→` through backup and no wrapping past it, a grown panel, a restarted page, a killed panel skipped, no bare arrow in the root table |
| `test/tabrail-dash-grow-test`, `-conn`, `-edge`, `-more` | A panel with the whole page on throwaway tmux servers with prefix None, every key a real one and a mouse report only for a press into a panel and the back mark, 40 fake CI runs: the small panel's `+N more`, Alt+o filling the page, `j` scrolling all 40, Esc, Alt+o again and the back mark each giving the layout back to the cell (`window_layout`, but for which pane was used last), the sidebar, the reader bar, the other tabs and `@sidebar_width` untouched, a press into a panel giving it the keyboard and resizing nothing, Alt+o in a work tab reaching its pane; `-conn` (sourced): the connections and backup panels grown, all five cells back exactly; `-edge` (sourced): a second session's page: the connections panel grown while the window is resized (the sizes scaled to the cell), then one whose saved sizes are junk, have three fields or a width in the old system slot (the default sizes) and one with no connections panel (the layout before this one: every panel grown on its own axes, the sidebar untouched); `-more` (sourced): the agents panel grown (a click on a row still shows the tab, the page back on the return), the press bindings naming no panel apart, the focus key giving a grown page back, a grown page left alone by switches between other tabs, a window resized while grown (the sizes scaled), the connections panel alone in the bottom row (no `-x` up to the sidebar) |
| `test/tabrail-dash-conn-test`, `-keys`, `-ctl`, `-more`, `tabrail-conn-fake`, `tabrail-conn-ctl-fake` | The connections panel on throwaway tmux servers with prefix None and every key a real one (a mouse report only for a press), the machine a stand-in: processes that rewrite their own command line to `ssh -o BatchMode=yes tun-a` and hold loopback listeners (`tabrail-conn-fake`: no ssh is run, nothing connects), a fake ssh config (`TABRAIL_SSH_CONFIG`), a fake interface dir (`TABRAIL_NET_DIR`), `TABRAIL_CONN_MARK` (the panel sees no ssh of the machine's own) and `@tabrail_egress` on test ports, synthetic names only: the pair first and its port unheld (red), up, degraded and down tunnels in their order with their ages counting, no row for a `-W` helper, a session with and without a pane, VPNs, no `-i` path or token on any pane, Enter's details and tab, 40 hosts (`+N more`, all of them grown), presses, no ssh config, no child ever forked per tick, a hidden page doing no work; `-ctl` (`u` and `d` with `tabrail-conn-ctl-fake`, which logs, prints, fails, hangs, holds the output and starts or kills a stand-in tunnel by files: no option, wrong rows and states, a failing command, up and the row turning up by the next scan, `d` with `y`, `n`, Esc and `j`, the jump host's question, one at a time, a hang killed at the limit with a process of its own session alive, a held output, a hidden page), `-keys` and `-more` are sourced |
| `test/tabrail-dash-ci-test`, `-keys`, `tabrail-dash-ci-fake` | The CI panel on throwaway tmux servers with prefix None, every key a real one (a mouse report only for a press) and a fake command that logs its starts and prints, hangs or fails by files: no option (one line, no command), three running runs and a failed one with the times counting each second, a run finishing within a refresh, a hanging and a failing command (rows kept, `stale` with an age, the agents panel updating meanwhile, the hung command and its sleep killed at the limit, a good answer clearing the mark), a hidden page running nothing and killing what runs, the default 30 s, no `@sidebar` and one control client; `-keys` (sourced): `❯` only with the keyboard, `j`, `k`, the arrows, Enter's URL on the last row and the next move taking it off, the mark kept on its run while the rows reorder |
| `test/tabrail-dash-ci-open-test`, `-keys`, `tabrail-dash-ci-ctl-fake` | A press into each dashboard panel and the CI panel's open run on throwaway tmux servers with prefix None, a real SGR press only where a click is the thing and a fake CI and a fake control command (`detail`, `log`, hang and fail by files): a press giving a panel the keyboard and resizing nothing, a press selecting a row, the one that gave the keyboard never opening, a second opening it, the list's own fields and `l` saying how to set the command, a press below the rows doing nothing; the stages refreshing with the running one counting and the mark moving, the log with every escape sequence cut out (the pane's title untouched) and scrolled, Esc back step by step, a failing and a hanging command (`stale`, killed at the limit), a run leaving the list (`gone`), a hidden page killing the read, a grown panel. No test contacts a CI, gh or GitHub. |
| `test/tabrail-dash-ci-ctl-test` | Restarting and stopping runs from the CI panel on throwaway tmux servers with prefix None, every key a real one, a fake CI and the fake control command (`tabrail-dash-ci-ctl-fake`: logs, prints, refuses with code 3, waits, hangs and leaves a sleep of its own session): no option, the wrong state, a restart once with the list read again at once, a stop only behind `y` (`n`, Esc and `j` cancel), a failing command, a busy panel, the same keys in an open run, a hang killed at its limit with its detached sleep alive, a hidden page that does not end a command. No test contacts a CI, gh or GitHub. |
| `test/tabrail-dash-git-test`, `-keys`, `tabrail-dash-git-fake` | The git panel on throwaway tmux servers with prefix None, every key a real one (a mouse report only for a press) and a fake source that logs its starts and prints, hangs or fails by files: no option (one line, no command), four pull requests and two repos in their order with the counts in the title and the ages counting each second, Enter's URL and path, a failing source and a hanging one (the rows kept, `stale` and an age, the agents panel updating meanwhile, the command killed at its limit), a hidden page running nothing; the keyboard and a press on a row, the focus order and `→` from CI, 60 rows scrolling, the grown page and Esc giving the layout back exactly, the way back of a four-field `@dash_big`, and a dashboard of four panels once the git panel is gone. No test contacts GitHub, gh or git. |
| `test/tabrail-dash-backup-test`, `-keys`, `-page`, `tabrail-dash-backup-fake` | The backup panel on throwaway tmux servers with prefix None, every key a real one (a mouse report only for a press) and a fake source (synthetic names, nothing contacted) that logs its starts and prints, hangs or fails by files: no option (one line, no command), five backups in their order in the panel's 30 columns with the counts in the title and the ages counting each second, lines that are no rows skipped and an error page no answer, a failing source and a hanging one (the rows kept, `stale` and an age, the agents panel updating meanwhile, the command killed at its limit), a hidden page running nothing and killing what runs; then the keyboard, Enter's note and URL, a press, the focus order and the arrows between the bottom panels, the grown panel and the layout back exactly (also from a value of five fields), a 231-column window, a dashboard of four panels (the backup panel killed) and the next one with five; `-page` (sourced): the list with the problems left out of it and its hint, a backup's page (its items in order, the orphan not there), Enter on an item, a press, `←` and Esc back with the selection kept, `↑` off the first item, the grown panel (Esc gives the dashboard page, `←` goes back, a press under the back mark), a page of 40 items, `←` and a key in one read, a refresh that takes the open backup away (the keyboard in another panel) or leaves it without items, another `@tabrail_backup`, a failing source, ages counting in a page, a source that still prints its problems as backups, the layout the same before and after |
| `test/tabrail-claude-test` | The sidebar correcting Claude's state from its session record, on throwaway tmux servers with `CLAUDE_CONFIG_DIR` in a temp dir and a stand-in Claude: a turn left streaming turning `◇` once an idle record is newer, the same state left alone while the record is older or of this very second, `⧉ agents` and `⚙ shell` outliving a finished turn, `✗` for a failed one with and without a record, and not one `@claude` option written |
| `test/tabrail-shown-test` | Only the sidebar shown works: which sidebars write per tab switch, hook burst, detach, attach, width set while hidden, new tab, second session and `switch-client`, on throwaway tmux servers |
| `test/tabrail-panes-test`, `-keys` | The helper and the table on a throwaway tmux server with the real sidebars, the reader bar and slots, prefix None, root keys standing for the menu's entries and every key a real one sent to the outer server: the invariant (the sidebar's and the bar's or slot's place and size, `@sidebar_width`, every other tab's `window_layout`) around a split, a stacked split, the close of the first, middle and last pane of three and of two in both directions in the tab with the bar and in one with a slot, a terminal resize with the tab split; the table's keys, the moves and their edges, the keyboard in the sidebar, the dashboard, the last pane, wrong arguments, the calls one action makes, the verdicts of the awk on synthetic panes, no resize or layout command in the code |
| `test/tabrail-panes-menu-test` | vmConfig's real `tmux-menu.conf` (`$TABRAIL_VMCONFIG`, else `~/Dev/vmConfig`; a copy without the pane entries skips) in a throwaway server: no letter twice, C-Space `v`, `b`, `k` (n and y), `p` and `h`, Escape, the sidebar and the bar never moving |
| `test/tabrail-menu-test-chat` (+ `-git`, `-more`) | The Chat section of the menu: through the stand-in tmux (`test/tabrail-test-lib-menu`) in scratch repos what the pane, the project's line and the global value say, the cycle, Review for a mark of 2 and a merge's, every greyed case with its reason, a hostile path or option, the `git` calls (none, one, bounded to 0.4 s); on a throwaway server fake Claude panes (the chat the pick finds on six tabs, the gate's own value and label on every combination), Ctrl+Space and the keys 1 2 3 4 (the cycle on screen and the hook's next call, the review through a fake lazygit, the done switch both ways and in a tab of two Claudes, a greyed key that does nothing); the done switch (key 4): its label and press for each value, live with the gate off, greyed with no Claude or the chat menu off, never for an id that is no `%N` |
| `test/tabrail-menu-test-24` | The text Ctrl+Space's menu sends tmux on a client of 24 rows (no headings, separator or done switch) as `tabrail-menu` made it before the done switch (4a66f45, a stand-in tmux and a lazygit on PATH): `tabrail-menu-test-size` compares byte for byte, so the menu of a short window stays what it was |
| `test/tabrail-menu-test` (+ `-size`, `-more`, `-panes`) | Ctrl+Space's menu: through a stand-in tmux (logs its calls, keeps the text it was given) the sections, every letter of the old menu with its command, no letter twice (and that the check sees one), a Tools file with comments, blanks and a separator, no section for no option, a missing, unreadable, empty or comment-only file, the calls (two), `-t` and `-x R -y P`, the cut-overs at the client's rows (headings, then the separator, then the done switch: the 24-row text byte for byte as `test/tabrail-menu-test-24` has it), a text tmux rejects (message, `#` doubled); on a throwaway server shown in an outer one the real Ctrl+Space (headings, place, twice, the letters c y x s Tab i u and a synthetic Tools entry, v b k p, a broken Tools line, a missing file, a client of 24 rows), and the user's vmConfig lines read only |
| `test/tabrail-keys-test` (+ `-more`) | The keys page and its list: every line of five fields with a TAB (a line of spaces, four fields, a bad WHERE, a pane with a REF named by line), no wide character; the drift both ways between the keyboard bindings that `tabrail.tmux` makes or changes (a server that sourced it against one that did not; mouse bindings left out by the key's name, each proved a mouse key, counted) and the `tmux` rows, and between the menu's letters and the `menu` rows; README's table against `tabrail-keys-page --md`; on a throwaway server shown in an outer one the real keys: Ctrl+Space `?`, `?` in `sidenav` and `panes`, `j G g q`, Esc, the wheel; in a pane of 10 rows by 40: nothing wider than 39, the end reachable, the screen and terminal modes put back after `q`, no call of tmux |
| `test/tabrail-jump-pane-test` | Alt+0 and the agents panel's Enter and click into a split tab on a throwaway tmux server with stand-in Claudes: two Claudes and a flag naming the second, the first, a shell, another tab's Claude or a hostile text, one Claude with no flag or a stale one, a tab of one pane (no `select-pane` command), the current tab alone (nothing moves), one list-panes and one tmux call to move |
| `test/tabrail-scroll-test`, `-wheel`, `-follow` | The sidebar's view onto a list longer than its pane on throwaway tmux servers with prefix None (40 tabs in 8 groups, 44 lines of the list showing): the markers and the rows they hide at the top, in the middle, at the end, too far and with junk in `@sidebar_scroll`, a list that fits, a real click, a fold click and a right click on a scrolled row (the menu's file by the screen row), then the wheel (real SGR reports: 3 lines a notch, a burst, both ends, a list that fits, a modifier, a held button, a work pane, another tab's sidebar), then the follow: Alt+Down from the last visible tab, a tab in view, ten seconds of ticks, a switch out of view, a new tab and a restarted sidebar |
| `test/tabrail-nav-test`, `-keys` | The tab-walking keys on a throwaway tmux server with prefix None, every key a real one sent to the outer server and a synthetic groups file (a subgroup, a folded group, one with no tab, Default), tabs created out of order, a tab of an unknown group, a dashboard window and a pane that logs every key it gets: the walk by Alt+Down and Alt+Right equals the tab names `capture-pane` reads from the sidebar (not `window_index`'s order), the ends and their messages, the subgroup, the folded and the empty group, the unknown tab and the dashboard, two presses in one `send-keys` losing no move, no key reaching a pane, one `list-windows` and one `select-window` per move (a `tmux` stub counting); then the table (every key, `Escape`, `Enter`, `q` and a stray key leaving it, Space folding) |
| `test/tabrail-jump-test` | Alt+0 on throwaway tmux servers with real M-0 keys and stand-in Claudes (`exec -a claude sleep 1d`), a failed one among the done ones, `@claude` and `@claude_waits` set by hand: waiting before done, oldest first, wrapping, from an idle tab and from one in the order; a waiting tab running a shell never; two presses at once; the sidebar the same but for `❯`; no or a non-numeric `@claude_waits` last, ties by index (9 before 10); claude in a pane not active counted (a shell active and claude first; a shell first and active, claude second), in a reader or a slot pane not, behind an active sidebar counted; another session's older Claude at the same index never; only the current tab (the others busy) or none left: no `select-window`; no pane in a mode, no `returned`; `run-shell` of the helper silent, exit 0 |
| `test/tabrail-split-test` | A split tab on a throwaway tmux server with the real sidebar and reader bar: no mark for a tab of one pane (the reader bar, a slot and the sidebar are no panes), `▥2`, `▥3` and `▥+` (ten) on the one row of a window whose work area is split, in a hidden tab and in the shown one (the sidebar and the reader bar where they were); a stand-in Claude (`exec -a claude sleep 1d`) in the inactive pane gives the row its state (`● waits`, `✓ 5s`) with either pane active, the row as wide as the sidebar; Alt+0 finds that tab and not one whose second pane is only named `claude-code`; a killed Claude pane takes state and mark away; closing one of two work panes, by `kill-pane` or by the shell exiting (`tabrail-tmux reap`), keeps the tab and takes the mark, closing the last closes the tab |
| `test/tabrail-split-restore-test`, `-restart` | Split tabs (two shells and a stand-in claude, three stand-in claudes) through a real tmux-resurrect save, kill-server and restore on throwaway tmux servers, then `tabrail-tmux restart`: every work pane's place, folder and program, the sidebar, the reader strip and slots, `@sidebar_width`, the groups and each claude's conversation as before; after the restart the same processes and screens, new sidebars and slots |
| `test/tabrail-perf-test [N…]` | Speed at N tabs (default 5 and 50; `hub=` after `idle=` is the hub's CPU, `idle=` the server's) on throwaway tmux servers, the reader bar on and a todo corner in every tab: per N one line with the tab switch median and max (until the new tab's sidebar marks it), the same under Claude hook calls (one every 100 ms unless 4 run) and the rate they reached, the reader's median (until it is in the new tab), idle tmux CPU, ms per hook call and, from `tabrail-perf-test-mem`, the sidebars' history lines after the switches, the inner server's RSS growth over them, the PSS of every process tabrail runs for it apart from the todo corners, its control-mode clients and the corners' own PSS, which it also checks are in the line (with no `HOOK` a count makes one pass, so the history lines and the growth span that one). `SETTLE=` seconds to wait before measuring (60 + 2 per tab), `IDLE=` seconds of idle measured (60), `HOOK=` the hook (`~/Dev/vmConfig/tmux-claude-state`; missing: n/a), `DASH=1` the dashboard opened first with its page left hidden (`panel=` and `ci=`: its agents panel's and its CI panel's PSS, which `pss` leaves out as a tab's own pane), `CLAUDES=N` a stand-in Claude in a repo with an origin in tabs 2 to N+1 (`tabrail-perf-test-claude`; with the agents block on, `TABRAIL_AGENTS=` set empty, the outer grows by the block's lines); `5 50` takes ~12 min. On stderr: waits timed out after 10 s (their values near 10000 ms) and idle halves too far apart to be steady; exit 1 when setup times out or a check fails, 2 when a helper does not source |
| `test/tabrail-perf-test-claude` | Sourced by `tabrail-perf-test` (which is full): `CLAUDES=N` (default 0) gives tabs 2 to N+1 a split pane running a stand-in Claude (`exec -a claude sleep 1d`) in a repo of its own with an origin, so the chat gate's menu is on the path the speed test measures, and `GATEWAIT=1` gives each of those panes a mark (`@gate_wait` `2;REPO`) as well, so the menu's Review entry and the row's `⇡2` are on it too, and `CLAUDESTATE=STATE` sets the window option `@claude` to STATE on each of them (`done`: the hub's subscription then takes its chat path, which `idle=` measures; without it these tabs have no `@claude` and take the plain one); `rows` is the outer's height, the list's N+10 rows and, where the agents block is on, its lines (AGENTS, PROJECTS, a line per Claude, a note line each with `GATEWAIT`): a list taller than the outer scrolls and the setup never sees the last tab (`tabrail-perf-test-mem-test` runs `bash -n` over it) |
| `test/tabrail-perf-test-cpu` | Sourced by `tabrail-perf-test` (which is full): `hubticks` and `hubpct`, the hub's CPU over the idle window, `hub=` on the line (`idle=` is the tmux server's: the notifications' subscription costs the server and the hub). |
| `test/tabrail-perf-test-mem` | The memory fields of `tabrail-perf-test`, sourced by it: `hist` the sidebar panes' history lines, `grow` the inner server's VmRSS over the passes in MiB (`n/a` unless both reads are there), `pss` and `corner` the MiB of the two sets `pset` tags — `pss` the server's sidebar, reader and slot panes with their children plus any other process whose `TMUX` names that server, `corner` its `@corner` panes with their children and the processes outside the panes whose command line names `tabrail-corner` (the watcher), the two disjoint and the tabs' own panes and the test's own in neither, PSS so the shared libraries count once over all the sidebars — and `ctl` its control-mode clients; `memok` checks a line carries the five, each a number, with a control client at least |
| `test/tabrail-perf-test-mem-test` | `tabrail-perf-test-mem` on a throwaway tmux server with a corner in every tab: `bash -n` over the helper (only ever sourced, so no run of the speed test parses it), a pid gone before the read counting 0 with nothing on stderr and no server at all, the set `pset` holds against the same set worked out by the pane marks, `pgrep -P`, the watcher's name and a job planted with `run-shell` (a fork of theirs gone again by then is in neither and counts 0), its split into the `pss` and `corner` sets (the corners and the watcher in the second, nothing in both, a planted job in the first), a tab's own shell and the test's own child with the server in its `TMUX` left out, `pss` and `corner` in MiB above 0, `ctl` against the server's control-mode clients, `hist` and `rss` numeric, `mem`'s five fields and its `grow=n/a` when a read comes back empty, and `memok` on a full line and on one without `corner` |
| `test/tabrail-chat-test-lib`, `test/tabrail-chat-fake` | A 120x4 pane for `tabrail-chat` and helpers for rows, keys and the wheel on pane `C` (`main`; only the helpers with `HELPERS_ONLY=1`); the fake claude, canned stream-json per question |
| `test/tabrail-agents-block-test`, `-more`, `-note` | The agents block in a 30-row sidebar on throwaway tmux servers with stand-in Claudes: a sidebar with no chat as before, 12 chats of 6 groups (order, the cut and `+5 more`, the state texts, a refused push's note line, `Status marks`, the setting off, 19 and 20 rows), real SGR clicks (a chat's line and its note's, a split tab's Claude pane, a tab whose sidebar was left active), right clicks (an entry, a heading, `+N more`), drags that move nothing (an entry onto a group, a tab or a group onto an entry) with the same drags landing elsewhere, the list scrolled by 10 |
| `test/tabrail-test-lib-look` | `TABRAIL_AGENTS=off` for every test, and `TABRAIL_PALETTE` and `COLORFGBG` unset (the user's colours and terminal background must not reach a throwaway server; a test of the themes sets what it wants after sourcing the lib) (sourced by the lib) |
| `test/tabrail-test-lib` | What the tests share: the throwaway servers, clicks, checks, slots and their processes, a tab's own panes (sidebar, reader, slot and corner skipped), the history lines of tabrail's panes (`hsize`) and the ones holding more than one screen, what a resurrect save would take from them (`over`), and what one really took, read out of its `pane_contents` archive (`savedrows`: a pane resurrect found blank, a slot or a hidden sidebar, is no file and saved nothing), and tmux's own socket directory inside the test's temp dir (`TMUX_TMPDIR`), so a tmux call that names no server of ours finds an empty default one and never the user's |
| `test/tabrail-lib-test` | The lib's guard: a bare `tmux`, an empty socket in `TMUX` and no `TMUX` at all find no server (read-only calls: `display -p`), the test's own server is found by its name and its socket is under the test's dir; `checkp` says which part of a check did not hold |
| `tabrail-act` | What the menus do outside the groups file: new tab, duplicate, fold (the groups file: tabrail-groups) |
| `tabrail-groups`, `tabrail-groups-new`, `tabrail-groups-move` | The groups file: its tree (`tree`: depth, name and icon per group, the pickers showing depth and name; `folder`: where a group's new tab opens, its first folder, else the first of its nearest ancestor that has folders) and its writers, for the menus and group drags: rename group (only the name: indent and spacing kept), new group, move group, nest, place; rename and move write through a symlink, keep the mode and rename into place; `-new` (sourced): new group, at the end or with a parent as its subgroup after the parent's subtree (written as rename and move are, if exactly that line was added); `-move` (sourced): `move-group` (a group's tree next to a sibling's: above it or below its tree), `nest` (a group's tree after another's, one level deeper; no parent: top-level after the last group line) and `place` (a group's tree into a parent or top level, right before a group line of that parent or last in it: where a drag's ghost stood), only the moved group lines re-indented, 2 spaces per level, written if the lines but for leading whitespace stayed the same |
| `tabrail-groups-keep` | Every tab's group and the sidebars' width across a tmux server restart (`width` sets the saved width, before a restore types anything): `save` writes session, window index and group per tab that has one (Default and the tabs without one left out, renamed into place), `load` gives every tab without a group the one the file holds for its session and index, so a restore's folder groups and later hand moves stay; a set `@sidebar_width` goes to a second file and is set again. resurrect saves no user options; tabrail.tmux hands it to its post-save-all and post-restore-all hooks, a hook set by hand kept |
| `tabrail-progress` | A pane's progress for its tab's row: `STATE [PERCENT]` sets the pane option `@progress` (`STATE;PERCENT;EPOCH`, 0 unsets it), `run -- CMD...` shows `◌` while CMD runs, leads under CMD's own name, stamps the report every minute and clears it at the end with CMD's exit status (a failed one: `✗` for 10 s); a bad call says so on stderr and exits 2 before it asks tmux |
| `tabrail-claude-keep`, `tabrail-claude-resume` | A restored Claude tab's own conversation: `tabrail-claude-keep save` (a hook of every resurrect save) writes `$XDG_STATE_HOME/tabrail/claude`, `SESSION:WINDOW.PANE`, tab, session id of each pane's interactive record; `tabrail-claude-keep load` (before a restore types) sets the pane option `@resume_claude` from it; `tabrail-claude-resume CMD...` is what vmConfig's `@resurrect-processes` entry types, `exec CMD --resume ID` (the pane's `@resume_claude`) if that conversation's transcript still exists, else `exec CMD --continue` |
| `tabrail-timer` | The group timers' state file, its only writer: start, stop, toggle, reset, rename (under flock, renamed into place) |
| `tabrail-todo`, `tabrail-todo-add`, `tabrail-todo-item` | The todo list's file (`@tabrail_todo`, else `~/.local/state/tabrail/todo`), its only writer: the paths, the line form, the lock and the write beside the file (mode kept, renamed into place through a symlink); `-add` (sourced): a new item with its tag and origin, the duplicate and the 3-per-session cap; `-item` (sourced): `list` (high first, then oldest first), `show` (an item's origin, time and detail, for the grown corner), `level`, `edit`, `done` (into the `.done` file with the time it was done) and `delete`, each on the item an id or a hand-written line's whole text names |
| `tabrail-move`, `tabrail-pick` | Move a tab to a group in a picker (the tree, indented); the picker (Claude Code's option-list style, fzf, in the theme's colours: `tabrail --theme`, Mocha's file `themes/catppuccin-mocha` where the binary is not built), or a name field with `-q` |
| `themes/` | The five themes (`catppuccin-mocha`, `catppuccin-latte`, `tokyo-night`, `gruvbox`, `terminal`): ten `KEY VALUE` lines each, compiled into the binary by `src/theme.rs` and read by `tabrail-pick` |
| `src/theme.rs`, `src/theme/*.rs` | The theme loader: `resolve` (the default theme, the chosen one, the settings file's `theme.KEY` lines, `TABRAIL_PALETTE`; pure, tests in `theme/tests/`), `auto.rs` (the terminal's background) and `start.rs` (`init` at the top of `main`, `tabrail --theme`); `src/draw/colour.rs` is the lookup every `fg("key")` goes through |
| `test/tabrail-theme-test`, `test/tabrail-theme-test-more` | The themes on throwaway tmux servers: the sidebar's colour escapes with no line, under tokyo-night, with an override and a bad hex, under `TABRAIL_PALETTE`, `terminal`, an unknown name and Auto switch by `COLORFGBG`; then the dashboard's agents panel, a corner and the picker (a stand-in fzf logs its `--color` arguments: today's strings byte for byte with no line) |
| `src/hub/chats.rs`, `chats/format.rs`, `src/hub/notify.rs`, `src/hub/desktop.rs` | The notifications (look story 4): the subscription's format (`chats/format.rs`, with what each part costs tmux) and `change` (one place that compares a window's old value with its new one), the delivery (`plan`: tmux commands for the message, the bell, `@finished`, a text for the desktop) and the one `notify-send` process (killed at its limit); tests in `chats/tests.rs`, `notify/tests.rs`, `desktop/tests.rs`. |
| `test/tabrail-notify-test`, `test/tabrail-notify-test-more` | The notifications on throwaway tmux servers with a fake `notify-send` in a folder of its own at the front of PATH: message, done and its mark, the tab in view, desktop (one call for three sidebars), the done switch, a refusal's mark and the done switch (also on a pane that is not the tab's active one), off, the bell, `@finished` cleared, a hostile window name through all three, a tool that never ends, a hub's restart, a second session, no client. |
| `tabrail-nest` | The group menu's Move into group…: Top level and the tree but the group's own in a picker, the pick through `tabrail-groups nest` |
| `tabrail-colour` | The group menu's Colour…: `palette` as swatches in a picker, the pick written into column 2 of the group's line (through a symlink, mode kept, renamed into place) |
| `palette` | The group colours, `#rrggbb Name` per line: Colour…'s swatches and New group…'s tint (the first no group uses) |
| `tabrail-name` | The menus' Rename, Rename group, New group… and New subgroup…, and a header's `+`: a name field in a popup, Esc cancels whatever `status-keys` is; for the `+` (no client given) on the terminal showing the sidebar's tab |
| `groups.conf.example` | The groups file format, subgroups by indentation |
