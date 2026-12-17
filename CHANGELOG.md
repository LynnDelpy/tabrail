# Changes

One line per change, in English, from the user's side. A release branch `lde/release-YYYY-MM-DD` collects what
is done and reviewed (one PR per story into it); Lynn merges the release PR into main. README has the details.

## 2026-12-16 (in progress)

Dashboard page: agents, running CI and btop on one tab, keyboard-only (spec-dashboard). Merged: story 1 (the tab and its keys), story 2 (the agents panel), story 3 (the system panel), story 4 (the CI panel), story 5 (a panel takes the whole page).

- Dashboard tab: Alt+v opens it from any tab and goes back to the tab you left, Alt+e moves the keyboard through its
  agents, CI and system panels, no mouse needed.
- Dashboard agents panel: every Claude tab of the session with its sidebar status, group and topic, the ones that wait
  for you first (Alt+0's order); `j`/`k` or the arrows move, Enter or a click goes to the tab.
- **Check (agents panel):** with a few Claude tabs running, open the dashboard (Alt+v) and compare its rows with the
  sidebar's, press `j`, `k`, Enter, and Alt+e away and back (`❯` only while it holds the keyboard).
- Dashboard system panel: btop runs in it while the dashboard is shown and is gone in every other tab (a `q` brings it
  back); it needs 80x24, so the panel is at least 24 rows tall.
- **Check (system panel):** on your real terminal open the dashboard: btop should fill its panel (it gets 45% of the
  page, at least 24 rows; on a terminal under about 37 rows or 106 columns it prints "Terminal size too small"), Alt+e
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
- **Check:** reload the config first (Ctrl+Space r: `tabrail-tmux restart` alone does not bind new keys), then press Alt+v,
  Alt+e and Alt+o in a tab (the key reaches the pane) and in the dashboard; the keys are set in `tabrail-dash.tmux`.
- **Go-live:** `git -C ~/Dev/tabrail pull --ff-only && cargo build --release --offline`, then Ctrl+Space `r` (it sources
  tmux.conf and runs `tabrail-tmux restart`; the restart alone binds no new keys), and `git -C ~/Dev/vmConfig pull --ff-only`
  for the CI source script.
- **Migration:** none.
