# Changes

One line per change, in English, from the user's side. A release branch `lde/release-YYYY-MM-DD` collects what
is done and reviewed (one PR per story into it); Lynn merges the release PR into main. README has the details.

## 2026-12-16 (in progress)

Dashboard page: agents, running CI and btop on one tab, keyboard-only (spec-dashboard). Merged: story 1 (the tab and its keys).

- Dashboard tab: Alt+v opens it from any tab and goes back to the tab you left, Alt+e moves the keyboard through its
  agents, CI and system panels (placeholders until the next stories fill them), no mouse needed.
- **Check:** reload the config first (Ctrl+Space r: `tabrail-tmux restart` alone does not bind new keys), then press Alt+v and
  Alt+e in a tab and in the dashboard; the keys are set in `tabrail-dash.tmux`.
- **Go-live:** `git -C ~/Dev/tabrail pull --ff-only && cargo build --release --offline`, then Ctrl+Space `r` (it sources
  tmux.conf and runs `tabrail-tmux restart`; the restart alone binds no new keys), and `git -C ~/Dev/vmConfig pull --ff-only`
  for the CI source script.
- **Migration:** none.
