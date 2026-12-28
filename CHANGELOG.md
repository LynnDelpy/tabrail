# Changes

One line per change, in English, from the user's side. A release branch `lde/release-YYYY-MM-DD` collects what
is done and reviewed (one PR per story into it); Lynn merges the release PR into main. README has the details.

## 2026-12-27 (in progress)

Eighth release: Ctrl+Space as tabrail's one menu, with sections, the chat's push and merge values and a keys page (spec-tabrail-menu, part of GitHub issue #128). Merged: story 1 (`tabrail-menu`: the sections, the Tools file, `i` and `u`, `c` and `x` that no folder or window name can turn into a command), story 2 (the keys page: one list of every key, `?` in the menu and in the two key tables, a drift test), story 3 (the Chat section: `1` Push, `2` Merge and `3` Review of the current tab's Claude chat, a key cycles the chat's value; the menu's height budget is now the window's rows, so a client with a status line no longer loses the last row of the menu).

- Ctrl+Space as tabrail's menu, in sections: `tabrail-menu` builds it when it opens, under the greyed headings Tabs, Panes, Dashboard and tabrail, then Tools (the entries of the file the new option `@tabrail_menu_extra` names: your own scripts and plugins, in the `display-menu` item syntax of a tmux.conf, one per line, as you write them), and `send Ctrl+Space` last. Every entry of the menu it replaces keeps its letter and what it does (`w Tab c m x s`, `v b k p y`, `d n z`, `r`), its command word for word but for `c` and `x`, which no longer put the folder's or the window's name into the command text (tmux expands an item's formats when the menu opens, so a folder named with a quote and a `;` ran as commands: fixed here, the old two lines in vmConfig go with the move), and the tabrail section has two more, `i` the settings page and `u` restart the sidebars. The menu sits where the old one did, costs two tmux calls and never redraws the sidebar; the menu exists about 30 ms after the key, so a letter typed in that gap reaches the pane (the old binding had no gap), a client too short for the headings gets the menu without them, and a Tools line tmux cannot read leaves Tools out with a message that says why, so the key is never lost. tabrail binds nothing: the root binding is yours (below), and nothing here edits your tmux-menu.conf.
- **Check (menu):** this changes nothing until you change your tmux config (vmConfig): in `tmux-menu.conf` replace the `bind -n C-Space display-menu …` and its entries by `bind -n C-Space run-shell -b "#{@tabrail_dir}/tabrail-menu '#{client_name}' '#{pane_id}'"`, add `set -g @tabrail_menu_extra ~/path/to/tools-file`, and move the entries that run your own scripts and plugins into that file, one per line as they were (`"name"  key  { command }`, the trailing backslash may stay); the entries that run tabrail's or tmux's own commands (`w Tab c m x s v b k p y d n z r C-Space`) are in the menu now. Pull, reload (Ctrl+Space `r`: the old menu's last use), press Ctrl+Space: the headings Tabs, Panes, Dashboard and tabrail with your entries under Tools, `send Ctrl+Space` last; `c` opens a tab, `i` the settings page, `v` and `p` as before, Ctrl+Space twice sends the key to the pane, and Ctrl+Space then a letter typed fast still lands in the menu. A letter in the file that the menu already uses stays the menu's: pick another. A format in a command of the file is put into its text when the menu opens: one that a folder or a name controls (`#{pane_current_path}`, `#W`) needs `##` there, as in `-d "##{pane_current_path}"`, which the command expands when it runs. Break a line of the file on purpose (`"x" z { no-such-command }`): the menu opens without Tools and the last line says `tabrail-menu: the Tools file is not menu text…`. Unset `@tabrail_menu_extra` (or point it at a file that is not there): no Tools heading, no message.
- A keys page: Ctrl+Space then `?` (or `?` in the tab walk `sidenav` and the pane keys `panes`, which now leave and open it) shows every key of tabrail by group in a popup (`tabrail-keys-page`, `tabrail --keys`): the Alt keys, the two key tables, the dashboard and its panels, the chat gate's chooser and review, the settings page, the prefix keys, the menu's letters, the sidebar's mouse and the todo corner. `j` and `k`, the arrows or the wheel scroll, Space and `b` a page, `g` and `G` the ends, `q` or Esc close; a terminal of 10 rows scrolls and nothing wraps. The keys are one file, `tabrail-keys.list`, and README's table (`## Keys`) is made from it; the test fails when a key has no row, a row no key, a menu letter and its row differ or README's table is not the list's.
- **Check (keys page):** after the pull and a build (`cargo build --release --offline`), reload (Ctrl+Space `r`, the menu's old `r`) so the two tables get their `?`; then Ctrl+Space `s` and `?` (the tab walk's table) and Ctrl+Space `p` and `?` (the pane keys') open the page, which works with your Ctrl+Space as it is today: it lists Tabs, the tab walk, Panes, Dashboard, the dashboard's panels, the chat gate, Settings, the prefix keys, the Ctrl+Space menu, the sidebar and the todo corner; `j` moves one line, `G` goes to the end, `g` back, the mouse wheel scrolls, `q` closes it and your terminal is as it was (type something: echo is on), and the key table was left. Ctrl+Space and `?` in the menu itself needs the vmConfig change of the menu check above (the binding that runs `tabrail-menu`): then the menu has the entry `keys page`.
- The menu's Chat section: Ctrl+Space shows, after Tabs, the Claude chat of the current tab (the only Claude pane, else the one `@claude_multi` names, else the first, as Alt+r finds it): `1` `Push: blocked (global)`, `2` `Merge: …` (what the hook reads: the pane's own value, else the project's line for the repo's origin, else the global value, with where it came from in the brackets) and `3` `Review (2)` (`Review` for a merge's mark), which opens lazygit on what waits. `1` and `2` set the chat's own value one on (blocked, once, allowed, then `default`, which takes the option away, then blocked again) with `tabrail-gate set`, so the next hook call sees it. A tab with no Claude, the gate or the chat menu switched off in the settings page grey the three, and Review is greyed where nothing waits, its row is off or lazygit is missing; the greyed `Review: …` line says why. tmux cuts a menu taller than the window (the client's rows less its status line), so the headings and then the separator before `send Ctrl+Space` go where the menu does not fit: tabrail's own entries are 22 rows and show whole on a client of 24 rows, of 25 with a status line; the menu used to budget the status line's row too, so with one it could lose its last row (`send Ctrl+Space`) on a client of exactly the rows it needed. The menu still costs two tmux calls (one process asks for the client's rows, your file and the tab's panes) and exists about 30 ms after the key (28 to 40 ms measured); where a chat has no value of its own and the settings file has a project line, one `git remote get-url origin` (stopped after 0.4 s: `Push: default` then) is the only look at a repo.
- **Check (menu, chat):** after the pull and the vmConfig binding of the menu check above, in a tab that runs Claude press Ctrl+Space: `Push: blocked (global)` (`(project)` where your settings file has a line for the repo); press `1`: `tmux show -pv -t PANE @gate_push` prints `blocked` (PANE is the Claude pane) and Ctrl+Space again says `Push: blocked (pane)`; `1` again: `once`, then `allowed`, then `default` (the option is gone and it says `(global)` again). On a tab with a refused push `Review (2)` is there and `3` opens lazygit in a popup; on a shell tab the three are greyed and the last says `Review: no Claude in this tab`. Undo: `1` until it says `(global)` or `(project)`, or `tmux set -pu -t PANE @gate_push`. If an entry of your Tools file uses `1`, `2` or `3`, the menu's own wins (the first entry with a letter wins): move yours to another key. On a client of 24 rows the menu shows tabrail's own entries but no Tools line (tmux shows no menu taller than the client). On a throwaway server: `./test/tabrail-menu-test-chat` from the repo root.

## 2026-12-26

Seventh release: what a Claude chat may push, and a place to review it (spec-chat-gate, part 1 to 4 of GitHub issue #128). Merged: story 1 (the settings file and the settings page), story 2 (the PreToolUse hook `tabrail-gate check`, a chat's own values, `project`), story 3 (the git side: a hooks folder whose `pre-push` refuses a Claude process's push, the repo's own hooks still run), story 4 (the chat's menu and key: eight entries in a Claude tab's right-click menu and Alt+r, the origin of a chat's repo looked up on a thread so a tab switch never waits for git), story 5 (what waits is on the tab: a refused push or merge marks the chat's tab `⇡2`, `⇡+` from ten, `⇡` for a merge, and the agents panel's row says `push blocked, 2 commits`), story 6 (review in lazygit: a marked tab has `Review (N)` in its menu, as a ninth choice of Alt+r and as `r` in the agents panel; lazygit opens in a popup in that repo without `CLAUDECODE`, so a push there is yours, and closing it recounts what waits; also a merge nested over four `bash -c` levels is now judged as a merge).

- A settings page: `tabrail --settings` in a popup (Alt+i, or Settings… in the menu of the sidebar's empty space) lists what the chat gate adds as rows, `Push gate` with its global `push default` and `merge default` under it, `Chat menu` and `Review`, each on, off or off with what it needs (`needs jq`, `needs lazygit`, `needs hook in settings.json` and the command that fixes it), then the `@tabrail_ci`, `_git`, `_backup`, `_conn_ctl`, `_egress` and `_reader` of your tmux.conf read only (`not set` where unset), and says that the gate is not a security boundary. Enter or Space switches a row or cycles a default, `q` or Esc leaves. The choices are kept in tabrail's own file, `$XDG_CONFIG_HOME/tabrail/settings` (else `~/.config/tabrail/settings`), which a tmux restart does not touch; nothing edits your Claude settings.json or git config. The gate itself comes with the next stories: until the hook of the next bullet is wired (and then only for what it covers) a row only keeps its setting.
- **Check (settings page):** press Alt+i (or right-click empty space in the sidebar and choose Settings…): the page lists the rows and your commands, `j` three times moves to `Chat menu`, Enter switches it `off`, `cat ~/.config/tabrail/settings` shows `menu off`, `q` closes the page; after a `tabrail-tmux restart` (or a tmux restart) the page still says `off`. A row that needs `jq`, `lazygit` or the hook says so and does not switch. Nothing to undo: Enter on the row again, or delete its line from the file. On a throwaway server: `./test/tabrail-settings-test` from the repo root.
- The chat gate's hook: `tabrail-gate check` refuses a Claude chat's `git push` (also `-C DIR`, `cd DIR &&`, `bash -c`, `--force`, `--delete`, `--dry-run` and the rest of the forms in README), `gh pr merge`, a `gh api` PUT to `/merge` and `glab mr merge` with exit 2 and a reason that says to commit and leave it to the user. Each chat has its own value for a push and for a merge, `blocked`, `once` or `allowed` (`tabrail-gate set push allowed`, a pane option, read at the next call, gone after a tmux restart), then the project's line in the settings file by the repo's origin URL (`tabrail-gate project allowed allowed` appends it for the repo you are in; every clone and worktree is one project), then the file's global value, then `blocked`; `tabrail-gate value push` prints the one in force. A merge's `once` lets one merge through and is spent (a push's `once` is let through here and spent by the git side, below). The git side catches what the hook cannot see (a push inside a script, an alias): `tabrail-gate setup` also prints three `env` pairs for your Claude `settings.json` that make git, in Claude's processes only, run `tabrail-gate-hooks/` as its hooks folder. The folder runs each repo's own hooks as before (the repo's own `pre-push` first, its refusal stands) and refuses a push of a chat whose value is `blocked` (the commit stays), spends a `once`, lets `allowed` through; a push of yours, `git push --no-verify` and a push with `CLAUDECODE` unset pass. A commit in a chat takes about 50 ms more. A merge that names its repo (`--repo O/R`, a PR URL, `gh api repos/O/R/…`, `GH_REPO=`) is judged by the project line whose URL ends in `/O/R`, so a chat in another directory can merge your own repos by their project defaults. The hook also refuses a command that changes the gate (`tabrail-gate set` or `project`, `tmux set @gate_…`, a redirection to the settings file) with `changing the gate is left to the user`: a speed bump, not a boundary. `tabrail-gate setup` prints the hook's entry for your Claude `settings.json`; nothing wires it, and the settings page's `Push gate` row says `needs hook in settings.json` until you have. The chat's menu comes with the next stories.
- The chat's menu and key: the right-click menu of a tab whose pane runs Claude has eight more entries after its own, `Push` and `Merge` with `blocked`, `once`, `allowed` and `default (…)`, the chat's current value ticked, and Alt+r opens the same eight as a numbered chooser for the current tab's chat (a split tab with two Claudes acts on the one the hook calls the winner, else the first). `default` means the chat has no value of its own (a new pane, a restarted tmux, or after `unset`) and shows what then decides: the project's line for the chat's repo, else the file's global value, else `blocked`; the repo's origin is looked up on a thread, never in a redraw, so a new Claude tab's menu says plain `default` for the moment the answer takes (the chooser's `default` is plain too if its own lookup takes over 0.4 s). `tabrail-gate set push|merge unset` takes a chat's value away, the way back from a spent merge `once`. The settings page's `Chat menu` row off hides the entries and the key says so. A tab with no Claude draws and menus as before.
- **Check (chat gate, menu):** right-click a tab that runs Claude: the menu ends in `Push blocked … Merge default (…)`; choose `Push allowed` (or press 3) and `tmux show -pv -t PANE @gate_push` prints `allowed` (PANE is the Claude pane: `tmux list-panes -F '#{pane_id} #{pane_current_command}'`), a right click again ticks it; Alt+r on that tab shows the same eight, `4` is `Push default`, which takes the option away (`tmux show -pqv -t PANE @gate_push` prints nothing). On a tab with no Claude, Alt+r says `no Claude in this tab`. Undo: choose `default` for both, or `tmux set -pu -t PANE @gate_push`; to give Alt+r back to your panes, `unbind -n M-r` after `tabrail.tmux` in your tmux.conf. Test files can move the settings file with `TABRAIL_SETTINGS` (a path that wins over `XDG_CONFIG_HOME`). On a throwaway server: `./test/tabrail-gate-test-menu` and `./test/tabrail-gate-test-slow` (a `git` that takes 1.5 s) from the repo root.
- **Check (chat gate, git side):** `./tabrail-gate setup` prints an `env` object with `GIT_CONFIG_COUNT`, `GIT_CONFIG_KEY_0` (`core.hooksPath`) and `GIT_CONFIG_VALUE_0` (this repo's `tabrail-gate-hooks`); nothing edits your settings.json. After the pull that brings the folder, in a scratch repo with a local bare remote (`S=$(mktemp -d); git init -q --bare $S/r.git; git init -q $S/w; cd $S/w; git remote add origin $S/r.git; git commit -q --allow-empty -m x`): `env CLAUDECODE=1 GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hooksPath GIT_CONFIG_VALUE_0=$HOME/Dev/tabrail/tabrail-gate-hooks TMUX= git push origin HEAD` is refused with `git push is blocked for this chat` (with a `project` line of allowed for that origin in your settings file, or `push allowed`, it goes through), and the same line without `CLAUDECODE=1` pushes. Nothing to undo (`rm -r $S`). In a real chat, once wired, `git config core.hooksPath` run by the chat prints the folder. On throwaway servers: `./test/tabrail-gate-test-git` from the repo root.
- **Check (chat gate hook):** `./tabrail-gate setup` prints the entry (a `PreToolUse` hook for `Bash` whose command ends in `tabrail-gate check`); in a scratch repo, `printf '%s' '{"tool_name":"Bash","cwd":"'"$PWD"'","tool_input":{"command":"git push"}}' | env -u TMUX -u TMUX_PANE ~/Dev/tabrail/tabrail-gate check; echo $?` prints the reason and `2`, and the same with `git status` prints `0` and nothing. In a tmux pane, `tabrail-gate set push allowed`, then the same line with that pane's `TMUX_PANE` and `TMUX` in place of the `env -u` prints `0`; `tabrail-gate value push` prints `allowed`, and `tmux set -pu @gate_push` undoes it. On throwaway servers and scratch repos: `./test/tabrail-gate-test-forms` and `./test/tabrail-gate-test` from the repo root.
- What waits is on the tab: after a refused push or merge the chat's pane carries `@gate_wait` (`2;REPO`, `merge;REPO`), the tab's row shows `⇡2` (`⇡+` from ten, `⇡` for a merge) in front of its status where the name keeps its 8 characters, and the dashboard's agents panel says `push blocked, 2 commits` (`merge blocked`) after that agent's topic; a refusal with nothing left to push clears it, a tab that never had one is drawn as before. A refusal costs one tmux call more than before and one or two `git` calls (a merge one, a push two); a command that is let through costs none. The mark is the last refusal's and stays until the next one: a push of your own, or an allowed one, does not clear it (the review, below, recounts when you close it).
- **Check (what waits):** nothing here pushes or merges: in a scratch repo with two commits and no remote (`git init -q /tmp/w && git -C /tmp/w commit -q --allow-empty -m a && git -C /tmp/w commit -q --allow-empty -m b`), PANE the pane that runs Claude in a tab (`tmux list-panes -a -F '#{pane_id} #{pane_current_command}'`) with its push `blocked` (right-click the tab, `Push blocked`), from a shell in tmux: `printf '%s' '{"tool_name":"Bash","cwd":"/tmp/w","tool_input":{"command":"git push"}}' | TMUX_PANE=PANE ~/Dev/tabrail/tabrail-gate check; echo $?` prints the reason and `2`; `tmux show -pv -t PANE @gate_wait` prints `2;/tmp/w`, that tab's row ends in `⇡2` before its status and Alt+v's agents panel says `push blocked, 2 commits` after the chat's name; the same with `gh pr merge 5` as the command gives `merge;/tmp/w`, `⇡` and `merge blocked`. Undo: `tmux set -pu -t PANE @gate_wait`, `rm -rf /tmp/w` and the menu's `Push default`.
- The review: a tab whose chat has a mark (`⇡2`) has `Review (2)` in its right-click menu (key 9, after the gate's eight, in a window of 23 rows or more), a ninth choice 9 in Alt+r's chooser, and `r` on its row in the dashboard's agents panel: lazygit opens in a popup in that repo, started by tabrail without `CLAUDECODE`, so a push you make there is yours and the gate lets it through (a chat's own push is still refused). When you close it the commits no remote has are counted again: none left takes the mark off, fewer lowers it, the same leaves it. A merge's mark says `Review` with no count, and the recount is of commits only, so it becomes the count, or goes where none waits (lazygit cannot merge a pull request: the merge is yours elsewhere). `Review` off on the settings page (Alt+i) or no `lazygit` on PATH: no entry (the sidebar asks for lazygit once a minute at most, and only while a tab has a mark), and `r` and the script say so on the terminal and open nothing; a repo that is gone loses its mark with a message. A chat's own `tabrail-gate review` is refused like the commands that change the gate. A merge nested over four `bash -c` levels is now judged as a merge (it passed before); the README says what else the gate does not see. Nothing is pushed for you. Undo: switch `Review` off on the page. Go live: `cd ~/Dev/tabrail && git pull --ff-only && cargo build --release --offline && tabrail-tmux restart` (nothing to configure).
- **Check (review):** in a scratch repo with a local bare remote and two commits no remote has (`S=$(mktemp -d); git init -q --bare $S/r.git; git init -q -b main $S/w; git -C $S/w remote add origin $S/r.git; git -C $S/w commit -q --allow-empty -m a; git -C $S/w commit -q --allow-empty -m b`), PANE the pane that runs Claude in a tab with its push `blocked`: `printf '%s' '{"tool_name":"Bash","cwd":"'$S'/w","tool_input":{"command":"git push"}}' | TMUX_PANE=PANE ~/Dev/tabrail/tabrail-gate check` refuses and the tab's row ends in `⇡2`. Right-click that tab and choose `Review (2)` (or press 9, or Alt+r and 9): lazygit opens in a popup in that repo; push there (`P`; if lazygit asks for an upstream, give it `origin main`) and close it (`q`): the `⇡2` is gone, `tmux show -pqv -t PANE @gate_wait` prints nothing and `git -C $S/w ls-remote origin` lists the branch. Close it without pushing instead and the `⇡2` stays. In Alt+v's dashboard, `j` to that chat's row (its note says `push blocked, 2 commits`) and `r` opens the same popup. Undo: `tmux set -pu -t PANE @gate_wait` takes a mark away. On a throwaway server with a fake lazygit: `./test/tabrail-gate-test-review` from the repo root.

## 2026-12-25

Sixth release: scrolling in the sidebar (spec-sidebar-scroll). Merged: story 1 (the sidebar is a window onto its list: markers, the current tab brought into view, clicks and drags on the row on screen), story 2 (the wheel over the sidebar scrolls it, 3 lines a notch, to both ends).

- The sidebar scrolls: a list longer than the pane was cut at the pane's height, the tabs below it unseen and unclickable. Now the groups and tabs are a window onto the list, the header line, the dashboard's row and the clock stay, a dim
  `▲ N more` and `▼ N more` say how many tab and group rows are out of view, and a click, a fold click, a right-click menu and a drag act on the row drawn where you point. The place is the global tmux option `@sidebar_scroll` (lines above the window, shared by
  every tab's sidebar); a switch to a tab out of view (Alt+Down, Alt+0, a new tab, `tabrail-tmux restart`) scrolls it into view by the least, its group's header too where both fit, and a tab in view moves nothing. A list that fits looks as before. The wheel
  over the sidebar scrolls it, 3 lines a notch, to both ends; it does nothing where the list fits, with shift, ctrl or meta held, while you drag a tab or group, or over a work pane (that pane's own). Go live: `cd ~/Dev/tabrail && git pull --ff-only && cargo build --release --offline && tabrail-tmux restart` (nothing to configure).
- **Check (sidebar scroll):** with your real list, longer than the sidebar: the list ends in a dim `▼ N more` on the last row above the clock, N the tab and group rows below it; `tmux set -g @sidebar_scroll 10` and `tmux set-buffer -b sidebar-refresh x`
  show `▲ N more` on the first row under the header and the list from its eleventh line, a number past the end is the end (only `▲`, the last tab right above the clock), `x` or `-4` the top; a click, a click on a group's arrow and a right
  click act on the row you point at, a tab dragged onto a row lands under the tab drawn above it. Alt+Down on the last visible tab of a group shows the next tab one line further, a switch to a tab out of view (Alt+0, `tmux select-window -t NAME`)
  brings it into view (`tmux show -gv @sidebar_scroll` is the offset it wrote), a switch to one in view leaves it as it was, and ten seconds of waiting do too. On a throwaway server (40 tabs): `./test/tabrail-scroll-test` from the repo root.
  Nothing to undo: `tmux set -gu @sidebar_scroll`.
- **Check (sidebar wheel):** with more tabs than rows, the wheel over the sidebar moves the list 3 lines a notch (`▼ N more` falls, `▲ N more` appears and grows) and draws within a second; at the end another notch down does nothing, nor does one up at the top; every other tab's
  sidebar shows the same place after a switch to a tab in view. With every group folded (the list fits) the wheel does nothing, nor with shift, ctrl or alt held, nor while a tab is held with the left button (a drag); over a work pane or the reader it is that pane's, as always. If the wheel does nothing: `tmux list-keys -T root | grep -i wheel` shows what your tmux config binds it to.
  On a throwaway server (40 tabs, real wheel reports): `./test/tabrail-scroll-test` from the repo root. Nothing to undo.

## 2026-12-24

Fifth release: the dashboard trimmed, fewer pull requests in the git panel, the CI run's keys in view, no btop (spec-dashboard-trim). Merged: story 1 (the git panel lists only the pull requests that concern you; its source is vmConfig PR #75, merged after the check below), story 2 (the open CI run names its keys), story 3 (no btop: five panels, connections and backup half the page each), story 4 (the backup panel lists one row per backup, a row with problems opens a page of them with Enter), story 5 (the backup source prints the problems as item rows; vmConfig PR #76, merged only once the panel of story 4 is live).

- The git panel lists only the pull requests that concern you: your own, the ones that ask you personally for a review or are assigned to you, and the ones that ask a team you name, all created within the
  last 30 days (`days=`), no longer every one that asks a team you belong to. `~/Dev/vmConfig/tabrail-git/source` reads `~/.config/tabrail/git` (`days=30`, `team=ORG/SLUG`, up to five; README);
  the asked rows have the state `review` and a note, `asks you`, `assigned to you` or `asks ORG/SLUG`. Your own pull requests older than the days drop out too. Go live: pull vmConfig (the source's
  PR), then write the config (it is optional: without it 30 days and no team).
- **Check (git panel):** with the proxy (`withproxy`), `Q="is:pr is:open archived:false created:>=$(date -d '30 days ago' +%F)"; gh api -X GET search/issues -f q="$Q review-requested:@me" --jq .total_count` against the same with
  `user-review-requested:@me` replacing `review-requested:@me` (the second is the smaller number: what is asked of you personally); `~/Dev/vmConfig/tabrail-git/source | awk -F'\t' '$8 == "asks you"' | wc -l` is that second number
  (at most 50), `source | grep -c '^pr'` is a handful and `source | awk -F'\t' '$1 == "pr" && $6 < systime() - 31*86400'` prints nothing; with `team=ORG/SLUG` in `~/.config/tabrail/git` (`gh api user/teams --jq '.[]|.organization.login+"/"+.slug'`
  lists yours) that team's pull requests appear with the note `asks ORG/SLUG`, and none of the `review` rows is a pull request you opened (`source | awk -F'\t' '$5 == "review" {print $2}'`). A count that differs from the web
  search's says the GraphQL search reads a qualifier differently (the docs do not say); so does a panel that says `stale` with `source > /dev/null; echo $?` printing 1: the `-author:@me` that leaves your own pull requests out of the three
  asked searches is GitHub's exclusion syntax, and whether its GraphQL search takes it is what this run shows (a team gh cannot search fails the whole call the same way).
- A run opened in the CI panel (Enter) names its keys: a dim row above the URL row reads `l log  c stop  ← back` for a run that runs or waits, `l log  r restart  ← back` for one that is over (`l stages` in the log's view),
  and `← back` alone where `@tabrail_ci_ctl` is not set; only the keys that act are named, and a panel of four rows or fewer has no legend. No key changed. Go live: `cd ~/Dev/tabrail && git pull --ff-only && cargo build --release --offline && tabrail-tmux restart`.
- **Check (CI legend):** open a run in the CI panel (Enter), with `@tabrail_ci_ctl` set as in vmConfig: the second to last row reads `l log  c stop  ← back` for a run that runs or waits and `l log  r restart  ← back` for one that is over, the
  last row the URL; `l` turns it to `l stages ...`; `c` asks `stop NAME? y/n` (answer `n`), and the legend stays; Alt+o grows the panel with the legend above the URL row and `←` goes back to the list.
- The dashboard has no system panel any more: btop is out, and with it its "too small" line in a window under about 165 columns. A fresh dashboard is five panels, agents, CI and git over connections and backup;
  the bottom row is connections and backup, half the page's width each (connections 24 columns at least, backup 30, 24 where the page is narrower) and 35% of the page's rows, the top row never under 8. Alt+e walks
  agents, CI, git, connections, backup. A dashboard that is open keeps its old sixth pane until `tabrail-tmux restart` closes it or the dashboard is closed and opened again; a restore of a save made with six panels brings back five.
  `tabrail-dash-system` and its tests are gone. Go live: `cd ~/Dev/tabrail && git pull --ff-only && cargo build --release --offline && tabrail-tmux restart` (the old system pane closes, its layout given back first if it had the page, so no btop of the dashboard remains; a reload of tmux.conf puts the new hook in, the old one is harmless until then), then
  close the dashboard tab (Alt+v back to a tab, kill the dashboard tab) and open it with Alt+v, which sets the bottom row half and half again.
- **Check (no btop):** after the go-live steps `pgrep -a btop` shows no btop of the dashboard (one you started yourself in another tab aside); Alt+v opens a dashboard of five panels with connections and backup side by side,
  about half the page each, and no "too small" line; Alt+e walks agents, CI, git, connections, backup and back to agents; Alt+o grows a panel and gives it back (the layout exactly as it was).
- The backup panel's list is an overview now: one row per backup, and a row that has problems opens a page of them with Enter: the backup's own line on top, then its items (failed, late, running, each oldest first) with
  the name, state, age and where there is room the note, Enter on an item puts its note and URL on the last row, `←` or Esc goes back with the selection kept (in a grown panel Esc gives the dashboard page back and `←` goes back to the
  list). While the selected backup has items its last row says `Enter: the 3 problems`. The line format gains the kind `item` (`item id name ref state since [url [note]]`, `ref` the id of its `backup` row); the source in vmConfig
  prints no item yet, so until its own story is live the panel is as before: Enter on a row shows its note and URL. Go live: `cd ~/Dev/tabrail && git pull --ff-only && cargo build --release --offline && tabrail-tmux restart`.
- **Check (backup page):** note `tmux show -gv @tabrail_backup`, then `D=$(mktemp -d); printf 'backup|k1|backup-a|daily|failed|18000|https://boards.example/a|2 hosts failed\nbackup|k2|backup-b|weekly|ok|9000|https://boards.example/b|all fine\nitem|j1|ns-a/data|k1|failed|3600||backup job x failed\nitem|j2|ns-b/data|k1|late|7200||no success for 40 h\nstat|failed|failed|1||\n' > $D/rows; tmux set -g @tabrail_backup "$HOME/Dev/tabrail/test/tabrail-dash-backup-fake $D"`
  and open the dashboard (Alt+v): within a refresh the list shows the two backups and no item, its last row says `Enter: the 2 problems` on `backup-a`; Enter on it opens its page (its own line, then `ns-a/data` failed and `ns-b/data` late, the older failed one first); `j` and Enter on an item shows its note and URL
  on the last row; `←` (or Esc) is back on `backup-a`; `j` and Enter on `backup-b`, which has no item, shows `all fine · https://boards.example/b` as before; Alt+o, Enter, Esc gives the dashboard page back with the items' page still open, `←` then goes to the list. Undo: `tmux set -g @tabrail_backup 'the value you noted'`, or `tmux set -gu @tabrail_backup` if there was none.
- The default backup source (`~/Dev/vmConfig/tabrail-backup/source`) prints the problems as `item` rows: one for each CloudNativePG cluster, K8up path or Solr collection that failed, is late or runs (its `ref` the id of
  its summary row, `prod-cnpg`, its note why), no longer as more `backup` rows, so the list shows the summary rows only and Enter on one opens its problems (the page of the entry above). The summary rows and the counts
  are as they were. Go live in this order: the panel first (`cd ~/Dev/tabrail && git pull --ff-only && cargo build --release --offline && tabrail-tmux restart`: a panel from before the page skips `item` rows, so the problems
  would vanish from the list), then `cd ~/Dev/vmConfig && git pull --ff-only` (the source's PR); the next refresh brings the rows. Nothing to set: the source is inert until `@tabrail_backup` names it.
- **Check (backup source items):** first the panel: the Check of the backup page above passes with the fake source (an older panel skips `item` rows). Then, with the proxy and your Teleport login, run the source once into a file and read it twice:
  `O=$(mktemp); ~/Dev/vmConfig/tabrail-backup/source > $O; cut -f1 $O | sort | uniq -c` shows `backup` (a summary per environment and kind, at most six for two environments: a kind with no series has none), `item` (one for each problem) and `stat` (one for each
  state that has items); `awk -F'\t' 'NR == FNR { if ($1 == "backup") b[$2] = 1; next } $1 == "item" && !($4 in b)' $O $O` prints nothing (every item's `ref` is a summary's id), and no item's id is one of a `backup` row. In the panel the list is the
  summary rows only, its last row says `Enter: the N problems` on one that has items, and Enter opens them with the note of each (`last backup failed`, `no success for 40 h`, `in progress`). Nothing to undo: the source is inert until `@tabrail_backup`
  names it; a list that shows no problems at all with the source set means the panel is older than the page: build it and `tabrail-tmux restart`.

## 2026-12-23

Fourth release: the backups on the dashboard (GitHub issue #114) (spec-backup-panel). Merged: story 1 (the backup panel: `tabrail --backup`, a sixth dashboard panel between connections and btop, its source set by `@tabrail_backup`), story 2 (the default source, `tabrail-backup/source` in vmConfig: CloudNativePG, K8up and Solr from each environment's Prometheus through the Teleport kube login, no Grafana login; vmConfig PR #74).

- The dashboard has a sixth panel, backup, between connections and btop: each backup's last run with its mark (`✗` failed, `◔` late, `↻` running, `✓` ok),
  its age counting each second and its state, the counts in the panel's title, and on Enter the row's note and URL on the last row. It runs the command the global
  option `@tabrail_backup` names (every 300 s while the page is shown, `@tabrail_backup_every`; `stale 2m` marks the rows while it fails) and lists the lines it prints
  (the format is in the README). Nothing sets the option yet: until the default source comes (vmConfig, a story of its own) the panel says `set @tabrail_backup (README)`.
  The bottom row is now connections (24 columns or more: it had about 50 in a window of 160), backup (30) and btop (the rest: in a window under about 164 columns btop shows its own
  "too small" line, the top row does not move); Alt+e walks agents, CI, git, connections, backup, btop; a dashboard that is open keeps its five panels until it is closed (kill its tab) and opened again. Go live:
  `cd ~/Dev/tabrail && git pull --ff-only && cargo build --release --offline && tabrail-tmux restart`.
- **Check (backup panel):** close an open dashboard and open it again (Alt+v): six panels, the keyboard walks to backup with Alt+e (four times from agents) and its line says `set @tabrail_backup (README)`;
  then `tmux set -g @tabrail_backup_every 5; tmux set -g @tabrail_backup 'printf "backup\ta1\tbackup-a\tdaily\tfailed\t$(date +%s)\n"'` shows `✗ backup-a  failed` and a count of seconds within 5 seconds, Enter on it
  says `no note, no URL`, Alt+o grows the panel and Alt+o gives the page back; `tmux set -gu @tabrail_backup; tmux set -gu @tabrail_backup_every` clears it.
- The backup panel has its default source, `~/Dev/vmConfig/tabrail-backup/source` (in vmConfig, not here): the last success and the failures of the CloudNativePG, K8up and Solr backups of each
  environment, from its Prometheus through the Teleport kube login that is open, no Grafana login. It reads `~/.config/tabrail/backup` (`env=NAME CONTEXT` per environment,
  `prometheus=NAMESPACE/SERVICE:PORT`, `maxage=26` hours and `maxage.cnpg|k8up|solr`; README). Go live: pull vmConfig, then the `tmux.conf` line in its own PR once the panel is live.
- **Check (backup source):** with the Teleport kube login open and the config written,
  `~/Dev/vmConfig/tabrail-backup/source | column -t -s $'\t'` prints one summary row per environment and kind (`prod cnpg`, `prod k8up`, `prod solr`, the same for the others) with its state and
  a `stat` line per state, and a row for each failed or late item, in under half a minute; with the login expired it prints nothing, exits 1 and says `tsh login expired?` on stderr (`~/Dev/vmConfig/tabrail-backup/source > /dev/null; echo $?`).

## 2026-12-19

Third release: saved tabs come back after a reboot (GitHub issue #96), a progress mark on a tab's row (#95) and a tab's work area split into panes (#94) (spec-restore, spec-progress, spec-split-tab). Merged: restore story 1 (tmux-continuum no longer counts the hub's tmux client, so its restore runs), restore story 2 (`tabrail --version` or a typo no longer turns a work pane into a sidebar), restore story 3 (a restored Claude tab resumes its own conversation), progress story 3 (qBittorrent and Steam downloads as rows of the CI panel, vmConfig only), progress story 1 (a tab's row shows the progress its pane reports: `tabrail-progress`), split story 1 (a split tab is one row with a pane count `▥N`, and Alt+0 finds a Claude in any of its panes), split story 2 (with two Claudes in a tab the row shows the most urgent one: the hook keeps each Claude's state in its pane, vmConfig PR #67 already live), split story 3 (split, close and move between a tab's panes from the keyboard, Alt+0 and the agents panel's Enter give the keyboard to the tab's Claude; vmConfig PR #68, the menu's four entries, is merged only after tabrail is pulled), progress story 2 (the hub reads OSC 9;4 from pane output, so a program that reports its progress with it needs no wrapper), split story 4 (a split tab and a dragged sidebar width survive a save, a restore and `tabrail-tmux restart`). Also in this release: `@tabrail_mouse_after` (PR #111; vmConfig PR #69 sets it).

- Saved tabs come back after a reboot: tmux-continuum restored nothing because it counted tabrail's own tmux client (the one
  tabrail keeps per session to hear tmux's notifications) as another tmux, skipped its restore, and the next autosave replaced
  the 21 saved tabs with one. That client now runs under the name `tabrail-hub-tmux`, so continuum counts what it counts without
  tabrail's one long-lived tmux process. Go live: `cd ~/Dev/tabrail && git pull --ff-only && cargo build --release --offline && tabrail-tmux restart`.
- **Check (restore):** `ps -u $UID -o command | grep '^tmux'` shows your own tmux processes and no `-C attach-session` line, and
  `pgrep -af tabrail-hub-tmux` shows the hub's client, one line per session (for about three seconds after `tabrail-tmux restart` an
  old hub may still show its old `tmux -C attach-session`); after the next reboot, with `@continuum-restore on`, the tabs are back.
- `tabrail --version` no longer turns the pane it is typed in into a sidebar: it prints `tabrail VERSION`, `--help` prints the usage, and
  any argument tabrail does not know prints the usage on stderr and exits 2, so the tab stays a tab. A bare `tabrail` typed into a tab
  that has its sidebar says so and exits 2. (Before, such a pane was marked as a sidebar, left every sidebar, and the next
  `tabrail-tmux restart` respawned it as one and killed its shell.) Go live:
  `cd ~/Dev/tabrail && git pull --ff-only && cargo build --release --offline && tabrail-tmux restart`; first mend a pane that the old
  behaviour already turned into a sidebar (`tmux list-panes -a -F '#{pane_id} #{@sidebar} #{pane_current_command}'` shows a mark on a
  shell; the repair is in the README), or its window's two sidebars refuse each other at the restart.
- **Check (no sidebar in a work pane):** in a tab, `tabrail --version` prints a version line, `tabrail --verison` the usage with `echo $?`
  saying 2, and `tmux show -pqv @sidebar` prints nothing there: the tab is still in the sidebar, also after `tabrail-tmux restart`.
- A restored Claude tab resumes its own conversation: after a restore every Claude tab of a folder used to start `claude --continue`, the
  newest conversation of the folder (eight tabs, one conversation). Every save now records which conversation each tab holds
  (`tabrail-claude-keep`) and the restore starts `claude --resume ID` for it (`tabrail-claude-resume`); a tab without a record, or one whose
  conversation Claude has cleaned up, gets `--continue` as before. Go live, in this order: `cd ~/Dev/tabrail && git pull --ff-only && cargo build
  --release --offline && tabrail-tmux restart`, then `git -C ~/Dev/vmConfig pull --ff-only` (its entry names the helper the first brings), then
  Ctrl+Space `r` (reloads tmux.conf: the new entry, and the save hook that now also keeps the conversations).
- **Check (Claude tabs):** two Claude tabs in one folder with their own conversations: after the next save `cat ~/.local/state/tabrail/claude`
  has two lines, `SESSION:WINDOW.PANE`, a tab and two different ids; after the reboot each tab shows its own conversation, not the folder's
  newest (two tabs of one folder showing the same conversation means the ids read as gone: Claude moved its `projects/*/ID.jsonl` transcripts),
  and `pgrep -a claude` shows `claude --resume ID` for each.
- Downloads in the CI panel: qBittorrent's torrents and Steam's running updates, which never send OSC 9;4, show as rows of the CI panel after the
  GitHub and Jenkins ones when `~/.config/tabrail/downloads` names them (`qbittorrent=URL`, `steam=DIR`: README), each with its name and a stage like
  `43% 2.1 of 4.9 GB 3 min`; a finished one stays for 15 minutes from its completion; qBittorrent's login, if it asks, comes from `~/.netrc` and is not
  retried for 10 minutes after a failure. Nothing in tabrail changed: `~/Dev/vmConfig/tabrail-ci/{source,downloads}`. Unverified against the real programs.
  Go live: `git -C ~/Dev/vmConfig pull --ff-only`, write the config, and the next refresh of the panel (30 s) lists them.
- **Check (downloads):** `qbittorrent=http://127.0.0.1:8080` (your Web UI) in `~/.config/tabrail/downloads`, a torrent downloading:
  `~/Dev/vmConfig/tabrail-ci/source | tail -3` lists it with its percent, and the CI panel (open the dashboard with Alt+v, then →) shows it as a
  running row; if the Web UI asks for a login, put `machine 127.0.0.1 login USER password PASS` in `~/.netrc` (`chmod 600`). Steam:
  `steam=~/.local/share/Steam/steamapps`: while a game updates the same command lists it; if it does not, `grep StateFlags
  ~/.local/share/Steam/steamapps/appmanifest_*.acf` shows the value it carries: tell the builder.
- A tab's row shows what its pane reports of its progress: `tabrail-progress 1 42` in a pane (or `tabrail-progress run -- CMD`, `◌` while CMD runs) puts a
  one-cell bar glyph and ` 42%` at the right of that tab's row, in front of its status (`✗` red for an error, `◌` indeterminate, `⏸` paused); it ends with the
  work: `tabrail-progress 0`, the shell back in the foreground, or 5 minutes without a report. A row with no progress is exactly what it was. Go live:
  `cd ~/Dev/tabrail && git pull --ff-only && cargo build --release --offline && tabrail-tmux restart`.
- **Check (progress):** in a tab, `tabrail-progress run -- sleep 5`: its row shows `◌` at the right edge for the whole 5 seconds (not only 3), then none;
  `tabrail-progress run -- false` leaves a red `✗` for 10 seconds and the exit status is still 1 (`echo $?`); and with `sleep 60`
  running in one pane, `tabrail-progress --pane %N 1 40` from another (`%N`: `tmux display -p -t THATPANE '#{pane_id}'`) shows `▄ 40%` on the first
  pane's tab until the sleep ends (a report from an idle shell ends after 3 seconds, as a shell's does).
- A program that reports its progress with OSC 9;4 (pacman and systemd tools, curl wrappers) shows on its tab's row without a wrapper: the hub reads it from the
  pane's output and sets the same mark as `tabrail-progress` (`printf '\e]9;4;1;57\a'` gives 57%, `printf '\e]9;4;0\a'` clears it); a `claude` pane keeps its own state. The hub no
  longer asks tmux to leave out pane output, so a pane that floods (`yes`, `cat` of a big file) is paused towards the sidebars for as long as it floods, or they
  would wait for it; the program itself runs on. The first moment of such a flood holds a tab switch back for about a second, and a flood that goes on does so again
  after a minute, then after 2, 4 and every 5 minutes. Go live:
  `cd ~/Dev/tabrail && git pull --ff-only && cargo build --release --offline && tabrail-tmux restart`.
- **Check (OSC 9;4):** in a tab, `bash -c "printf '\e]9;4;1;57\a'; exec sleep 60"` shows `▅ 57%` on its row within a second, and
  `bash -c "printf '\e]9;4;1;57\a\e]9;4;0\a'; exec sleep 60"` shows no mark; in another pane `yes` for 30 seconds (Ctrl+C ends it), and switching tabs meanwhile stays
  as quick as before once the first moment is over (a longer flood holds one more back after about 1 and 3 minutes, then ever more rarely); `pgrep -af tabrail-hub-tmux` shows `-f ignore-size` and no `no-output`.
- A tab split into panes is still one row, with a count: `tmux split-window` in a tab (the sidebar and the reader bar stay where they are) gives its row
  `▥2` after the name (`▥3`, up to `▥+` from ten panes), and a Claude running in a pane that is not the active one now gives the row its state
  (`● waits`, `✓ 3m`, `✎ 2m`) and Alt+0 and the agents panel find the tab. Name, program and progress are still the active pane's; a tab of one pane is
  exactly what it was. Go live:
  `cd ~/Dev/tabrail && git pull --ff-only && cargo build --release --offline && tabrail-tmux restart`.
- **Check (split tab):** in a tab run `tmux split-window -h`: the row gets `▥2` after its name and the sidebar does not move; `tmux kill-pane` in the new
  pane takes the mark away and the tab stays; start `claude` in one pane and click the other: the row still shows Claude's state, and Alt+0 from another tab
  goes to this one while it waits.
- With two Claudes in one tab the row shows the state of the one that needs you most: waiting, failed, done, working, idle, the oldest turn first on a tie
  (before, whichever Claude spoke last, and one finished session cleared the state of both). Each Claude now keeps its own state in the options of its
  pane (`@pclaude*`) and the hook, in its one tmux call, makes the tab's `@claude*` those of the winner (vmConfig's `tmux-claude-state` and its new
  `tmux-claude-state-winner.conf`); a tab with one Claude is written as before. An idle Claude in a pane that is not the active one now gives way, on the
  sidebar row, to the active shell's `⏱`, `✗` or `✓`. Go live: `cd ~/Dev/tabrail && git pull --ff-only && cargo build --release --offline && tabrail-tmux restart`, and
  the vmConfig change (`git -C ~/Dev/vmConfig pull --ff-only`, nothing to restart: the hook runs per event; a Claude already running carries over at its next event; if another Claude of its tab already has pane options, its running turn may restart its clock).
- **Check (most urgent Claude):** in a tab with two `claude` panes, let one ask for a permission and keep the other working: the row says `● waits` whichever pane
  is active; answer it and the row shows the other's `…` state; `tmux show -w @claude_multi` names the winner's pane while both run and nothing once one is left;
  close one pane and the next event of the other makes the row its own.
- Split, close and move between a tab's panes from the keyboard: Ctrl+Space `v` splits the pane you are in beside itself (in its folder, the keyboard in the
  new one), `b` splits it below, `k` closes it (after a yes/no, the last pane of a tab is refused: use Close), and `p` opens a key table: the arrows or `h j k l`
  move to the nearest pane that way, `v` or `|` and `-` split, `x` closes, Enter, Escape or `q` leave. The sidebar, the reader bar and every other tab stay exactly
  where they were (no resize is ever used), the sidebar and the bar are never entered, an edge says so in a message, and the dashboard is not split. Alt+0 and Enter or a
  click on the agents panel's row now also give the keyboard to the tab's Claude in a split tab (the pane the hook names as the winner while two run, else the first), so
  what you type after the jump reaches Claude; and with two Claudes the winner's session record corrects a state it no longer matches (Esc at a permission prompt no longer
  pins the row until that Claude's next event). Go live: `cd ~/Dev/tabrail && git pull --ff-only && cargo build --release --offline && tabrail-tmux restart`, then
  `git -C ~/Dev/vmConfig pull --ff-only` and reload the config (Ctrl+Space `r`) for the menu's four entries; the keys `v b k p` were free.
- **Check (panes from the keyboard):** Ctrl+Space `v`: a pane beside, in the same folder, the row's count mark `▥2`, the sidebar and the bar not moved; Ctrl+Space `p`,
  the arrows to move, `-` to split below, `x` to close, Escape to leave; at the last pane `x` says `the last pane: close the tab instead`; in the dashboard every key
  says `the dashboard is not split`; with two `claude` panes in a tab and one waiting, Alt+0 from another tab lands in that Claude's pane.
- Your own mouse bindings survive a reload of tabrail: `@tabrail_mouse_after` names a file that tabrail-mouse.tmux sources after its
  own (a re-source of tabrail alone had replaced them, so a dragged selection vanished on release). Go live: `git -C ~/Dev/tabrail pull
  --ff-only`, `git -C ~/Dev/vmConfig pull --ff-only` (sets the option), then `tmux source-file ~/.tmux.conf`.
- **Check (selection):** `tmux source-file ~/Dev/tabrail/tabrail.tmux`, then drag over text in a Claude pane: it stays highlighted
  after the release.
- A split tab survives a reboot and `tabrail-tmux restart`: its panes, their folders, the layout, the sidebar and the reader strip come back as saved,
  with the programs resurrect restores (its own list and `@resurrect-processes`; any other pane comes back as a shell, as before), each Claude pane in
  its own conversation once vmConfig's entry for that is pulled (the restored-Claude-tab line above). A sidebar width set by dragging the border
  survives a reboot too (before, the restored sidebars went back to 26). Go live: `cd ~/Dev/tabrail && git pull --ff-only`, then Ctrl+Space `r`
  (the hooks), before the next reboot.
- **Check (split tab, restore):** split a tab, drag the sidebar wider, then save: `tmux run-shell ~/.tmux/plugins/tmux-resurrect/scripts/save.sh`;
  `cat ~/.local/state/tabrail/width` shows the new width. After `tabrail-tmux restart` the panes and their programs are alive; after the next reboot
  the split is back, the sidebar as wide as you left it.

## 2026-12-18

Second dashboard release: arrow keys between panels, the dashboard as its own sidebar row, tunnels up and down from the page, clickable CI runs opened in place with restart, stop and log, Jenkins in the CI list, a git panel, sidebar keys (spec-dashboard stories 7 to 14, spec-sidebar-keys). Merged: story 7 (arrow keys between panels), story 8 (the dashboard as a pinned sidebar row), story 9 (tunnels up and down from the connections panel), story 12 (a click opens a CI run in place, no click grows a panel), story 13 (restart and stop CI runs from the panel), story 14 (Jenkins in the CI list), story 10 (the git panel), story 11 (the default git source), sidebar-keys story 1 (walk the tab list from the keyboard: Alt+arrows and the sidenav key table).

- Dashboard arrow keys: `←` and `→`, and `↑` on a panel's first row or `↓` on its last, move the keyboard to the panel that
  lies that way on the page (agents, CI, git and connections read them, btop gets the keyboard the same way); `j`, `k` and the
  wheel stay in their panel, a grown panel moves nothing, and btop is left with Alt+e, the menu's `n` or a click.
- **Check (arrow keys):** open the dashboard (Alt+v), `→` (CI), `↓` on its last row (btop), Alt+e (agents), `↓` on its last
  row (connections), `↑` (agents); `j` on a last row and `k` on a first one stay in their panel, and btop reads its own arrows.
- Dashboard row in the sidebar: the dashboard is one row of its own, ` ▦ dashboard`, right under the header and above every
  group (no longer a tab in Default with a `· btop` or `· sleep` mark); it cannot be dragged or dropped on, its right-click
  menu offers Close only, and Default shows no header for it.
- **Check (dashboard row):** open the dashboard (Alt+v) and another tab: the row ` ▦ dashboard` is second in the sidebar, a click
  on it and on the row under it goes where it says, drag it (nothing moves) and right-click it (Close only); rename a work tab
  `dashboard` and it is an ordinary row.
- CI run opened in place: a click on a CI row selects it (and gives the panel the keyboard), a second click on it or Enter opens the
  run inside the panel: the run's line on top, its stages under it with the running one marked and its time counting, the URL on the
  last row, refreshed every 5 s while it runs; `l` shows the end of its log (every escape sequence a log holds is cut out), `j`
  and `k` scroll, Esc or `←` go back (log, stages, list) with the selection kept. The stages and the log come from the command
  `@tabrail_ci_ctl` names (`CMD detail URL`, `CMD log URL`); without it the open run shows what the list has and `l` says how to
  set it. A click into any dashboard panel now only gives it the keyboard (it no longer grows to the whole page): Alt+o, the menu's
  `z` and Esc or the back mark are the ways to grow a panel and return.
- **Check (CI click):** open the dashboard (Alt+v), click a CI row (it is selected, nothing grows), click it again (the run opens: the
  list's fields, its URL last; set `@tabrail_ci_ctl` to a command that prints stages and a log to see them), `l`, Esc, Esc; click the
  connections or agents panel (the keyboard moves there, the layout stays) and Alt+o to grow one.
- Restart and stop CI runs from the dashboard: in the CI panel `r` restarts the selected run (or the open one) when it is over and `c`
  stops one that runs or waits after `stop NAME? y/n` (`y` runs it, any other key cancels), by `@tabrail_ci_ctl`'s command as `CMD rerun
  URL` or `CMD cancel URL` (the same command that reads the stages and the log): one at a time, never through a shell, 30 s and 15 s,
  and a hidden page does not end it; its last line is on the last row (`NAME: failed (code N): …`, `NAME: timed out`), the list is read
  again at once when it has ended. The wrong state says why and runs nothing. The command in your tmux.conf is
  `~/Dev/vmConfig/tabrail-ci/ctl` (GitHub runs through `gh`).
- **Check (restart and stop):** reload (Ctrl+Space `r`), then restart one of your own finished runs from the panel (`r`) and stop one that
  runs (`c`, `y`); tmux's environment can differ from your shell's, so first run `tmux run-shell "~/Dev/vmConfig/tabrail-ci/ctl detail URL"`
  once by hand with a run's URL.
- Jenkins in the CI list: when `~/.config/tabrail/jenkins` names a Jenkins (`url=https://HOST`, and `view=NAME` lines for jobs in views), the CI
  panel lists its builds after GitHub's: the ones that run (with their stage), the ones that wait in the queue and the ones that finished within
  15 minutes (folders and multibranch projects two levels deep; `view=` narrows the finished ones only, the running and queued ones are the whole
  Jenkins'); click one, Enter, `l`, `r` and `c` work on them as on a GitHub run (stages, log, restart of a build with its own parameters, stop;
  a build waiting in the queue cannot be stopped from here). The credential is an API token of your own in `~/.netrc` (`machine HOST login USER password TOKEN`, mode
  600), read by `curl` alone; Jenkins down costs only its rows. Nothing in tabrail changed: `~/Dev/vmConfig/tabrail-ci/{source,jenkins,ctl}`.
- **Check (Jenkins):** make an API token (Jenkins, your user, Configure, API Token), add it to `~/.netrc` (`chmod 600`), write
  `~/.config/tabrail/jenkins` with `url=` (the address Jenkins itself reports: Manage Jenkins, System, Jenkins URL) and, if your jobs live in views,
  `view=` lines, then `~/Dev/vmConfig/tabrail-ci/source | head` must show Jenkins rows beside the GitHub ones; if a folder or view is missing, tell
  the builder what `curl -g --netrc -s 'URL/api/json?tree=jobs[name,url]' | head` shows (the real layout is what the tests could not know); then
  open a big build in the panel and press `l`: the log must come at once (only its tail is fetched), else say so.
- Tunnels up and down from the dashboard: `u` and `d` on a connections row that is an ssh host of the config (a tunnel, the
  jump host) run the command `@tabrail_conn_ctl` names as `CMD up NAME` or `CMD down NAME` (`u` only where it is down, `d`
  only where it is up or degraded, and `d` asks `stop NAME? y/n` first: `y` runs it, any other key cancels). One command at a
  time, never through a shell, 45 s up and 15 s down, and the page hidden or the panel gone does not stop it; its last line
  is on the last row until the next key (`NAME: failed (code N): …`, `NAME: timed out`), the row itself still follows
  `/proc`, read again at once when a command has ended. Other rows and the wrong state say so and run nothing. The command in
  your tmux.conf is `~/Dev/vmConfig/tabrail-conn/ctl`.
- **Check (tunnels up and down):** tmux's environment can differ from your shell's (`SSH_AUTH_SOCK`, your ssh agent): before
  trusting `u`, start one tunnel by hand through tmux, `tmux run-shell "~/Dev/vmConfig/tabrail-conn/ctl up tun-NAME"`, then
  `d` and `y` on it from the connections panel; `jump` needs your agent too, and a host that needs a password says
  `run "tun NAME" in a shell`.
- Git panel: the dashboard has a fifth panel, beside CI in the top row (agents, CI and git over connections and btop), the CI panel's
  twin for your pull requests and repos: one line each, the pull requests first (review, failing, changes, approved, pending, open,
  draft) and then the repos (dirty, ahead, behind, diverged), the oldest first, the counts in the title (`git  3 PRs · 1 dirty`);
  `j`, `k`, the wheel and a click select, Enter shows the URL or path on the last row, nothing runs from the page. It reads the command
  `@tabrail_git` names every `@tabrail_git_every` seconds (120) and keeps its rows while the command fails or hangs (`stale`, with an age).
  Alt+e goes agents, CI, git, connections, btop; a dashboard open before this keeps its four panels until it is closed and opened again.
- **Check (git panel):** set `@tabrail_git` to a command that prints a few lines (`pr<TAB>id<TAB>name<TAB>ref<TAB>review<TAB>EPOCH<TAB>URL`,
  `repo<TAB>id<TAB>name<TAB>ref<TAB>dirty<TAB>EPOCH<TAB>/path`), open the dashboard (Alt+v): five panels, the git rows in their order
  after one refresh, `→` from CI lands in git, Enter on a row shows its URL, Alt+o grows it and Esc gives the layout back; with the
  option unset the panel says so and starts nothing.
- Default git source: `~/Dev/vmConfig/tabrail-git/source` prints the git panel's lines for you: your open pull requests and the ones
  waiting for your review (one `gh` call a refresh), the folders under `~/Dev` (or those listed in `tabrail-git/repos`) with changes
  or unpushed or unmerged commits, and the counts for the title; `tmux.conf` sets `@tabrail_git` to it. Go live:
  `git -C ~/Dev/vmConfig pull --ff-only`, then Ctrl+Space `r` (reloads tmux.conf), and close and open the dashboard if it was open before
  the git panel existed. Folders whose config names a filter driver (git-crypt, a local git-lfs) are left out of the scan: list them in
  `tabrail-git/repos` to show them. With no network the panel says `stale` and keeps the pull request rows and the counts, and the folders update.
- **Check (git source):** `~/Dev/vmConfig/tabrail-git/source | head` shows your pull requests and repos before you open the dashboard
  (`pr` lines, a `review` one for each that waits for you, `repo` lines with `dirty` or `ahead`, `stat` lines last). If none of your
  pull requests shows, `@me` was not taken by the search: set `@tabrail_git` to
  `TABRAIL_GIT_ME=YOUR_LOGIN ~/Dev/vmConfig/tabrail-git/source`. A repo you expect and do not see is left out for its filter driver
  (the line on stderr says so): add its path to `~/Dev/vmConfig/tabrail-git/repos`.
- Walking the tab list from the keyboard: Alt+Up and Alt+Down go to the previous and next tab of the current tab's group, Alt+Left and
  Alt+Right to the first tab of the previous and next group, in the order the sidebar draws (the groups file's order, Default last,
  a group's own tabs above its subgroups; a folded group is skipped by the group keys, a tab of an unknown group and the dashboard
  are in no group). At an end nothing moves and a message says so. The key table `sidenav` does the same without an Alt key: Ctrl+Space
  `s`, then the arrows or `k` `j` `h` `l`, Space folds or unfolds the current tab's group, Enter, Esc or `q` leave. Go live:
  `git -C ~/Dev/vmConfig pull --ff-only` (the menu entry), then Ctrl+Space `r`.
- **Check (tab keys):** reload (Ctrl+Space `r`), then press Alt+Down in a Claude tab: if it moves down the group, the direct keys reach
  tmux; if nothing happens (Konsole, xrdp, or Claude Code takes the key) use Ctrl+Space `s` and the arrows instead, and rebind the four
  keys in your tmux.conf after tabrail.tmux. Alt+Right at the last tab of a group goes to the first tab of the next one the sidebar
  draws; fold a group with Ctrl+Space `s`, Space.

## 2026-12-16

Dashboard page: agents, running CI, connections and btop on one tab, keyboard-only (spec-dashboard). Merged: story 1 (the tab and its keys), story 2 (the agents panel), story 3 (the system panel), story 4 (the CI panel), story 5 (a panel takes the whole page), story 6 (the connections panel).

- Dashboard tab: Alt+v opens it from any tab and goes back to the tab you left, Alt+e moves the keyboard through its
  agents, CI, connections and system panels, no mouse needed.
- Dashboard agents panel: every Claude tab of the session with its sidebar status, group and topic, the ones that wait
  for you first (Alt+0's order); `j`/`k` or the arrows move, Enter or a click goes to the tab.
- **Check (agents panel):** with a few Claude tabs running, open the dashboard (Alt+v) and compare its rows with the
  sidebar's, press `j`, `k`, Enter, and Alt+e away and back (`❯` only while it holds the keyboard).
- Dashboard system panel: btop runs in it while the dashboard is shown and is gone in every other tab (a `q` brings it
  back); it needs 80x24, so the panel is at least 24 rows tall.
- **Check (system panel):** on your real terminal open the dashboard: btop should fill its panel (it gets 45% of the
  page, at least 24 rows; on a terminal under about 37 rows or 132 columns it prints "Terminal size too small"), Alt+e
  leaves it (btop shows no `❯`), `q` brings it back, and `pgrep -a btop` shows none of tmux's in another tab.
- Dashboard CI panel: the runs running now and those finished in the last 15 minutes (repo, branch, stage, time counted each
  second, result), from the command in `@tabrail_ci` while the dashboard is shown; `stale` with its age when the command fails
  or hangs; `j`/`k` and Enter (the run's URL on the last row). The default source is `~/Dev/vmConfig/tabrail-ci/source`
  (gh, every run of the repos in its `repos` file, through privoxy), off until `@tabrail_ci` points at it (vmConfig's tmux.conf sets it already).
- **Check (CI panel):** `~/Dev/vmConfig/tabrail-ci/source | head` shows your runs (it is the panel's own command), then open the
  dashboard (Alt+v): runs appear within seconds; Alt+e to CI, `j`/`k` move `❯`, Enter shows a URL on the last row;
  with no network the rows read `stale`; `TABRAIL_CI_PROXY=` (empty) in the source's environment leaves the proxy alone.
- Dashboard panel with the whole page: Alt+o gives the panel that holds the keyboard (btop too) the page next to the sidebar,
  Alt+o again, Esc or a click on its top row (`◂ back`) gives the layout back (btop keeps Esc: its way back is the key or a
  click on another panel's strip); the CI panel grown scrolls every run, the one page for all running CI. A click into a
  panel grows it as well (not the agents panel while it has the keyboard, where it still shows the row's tab).
- **Check (grown panel):** in the dashboard, Alt+e to CI and Alt+o: it fills the page and `j` scrolls through every run, Esc
  gives it back (Esc answers after about half a second: tmux's `escape-time`); Alt+e to btop and Alt+o: btop fills the page (its
  own keys unchanged), the same key gives it back; another tab and back leaves the layout as it was.
- Dashboard connections panel: the SOCKS tunnel and privoxy first (`@tabrail_egress`, default `jump:5050 privoxy:8118`), then
  every tunnel of your ssh config that forwards a port as up, degraded (a forward not bound) or down, the VPN interfaces and the
  ssh sessions (a process with its age); Enter shows the hops, each forward bound or not and the pid, and takes a session to its tab.
  It reads `/proc` only: it never runs ssh, and no `-i` path or token reaches the screen. btop sits beside it, at 80 columns.
- **Check (connections panel):** a dashboard tab that is already open keeps its three panels, so close it (its sidebar row's menu: Close) and open it again, then Alt+e twice to the connections panel: the pair on top (`set -g @tabrail_egress 'jump:5050 privoxy:9'` shows a red `▼` for a port nothing holds, `set -gu` puts it back), your tunnels `▲` with their age, down ones dimmed last; `j`/`k`, Enter on a tunnel shows `via …`, each
  forward `bound` or `not bound` and the pid, Enter on a session goes to its tab; no `-i` path or option anywhere on the page.
- **Check:** reload the config first (Ctrl+Space r: `tabrail-tmux restart` alone does not bind new keys), then press Alt+v,
  Alt+e and Alt+o in a tab (the key reaches the pane) and in the dashboard; the keys are set in `tabrail-dash.tmux`.
- **Go-live:** `git -C ~/Dev/tabrail pull --ff-only && cargo build --release --offline`, then Ctrl+Space `r` (it sources
  tmux.conf and runs `tabrail-tmux restart`; the restart alone binds no new keys), and `git -C ~/Dev/vmConfig pull --ff-only`
  for the CI source script.
- **Migration:** none.
