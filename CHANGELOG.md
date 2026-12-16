# Changes

One line per change, in English, from the user's side. A release branch `lde/release-YYYY-MM-DD` collects what
is done and reviewed (one PR per story into it); Lynn merges the release PR into main. README has the details.

## 2026-12-16 (in progress)

Nothing merged yet. Dashboard page: agents, running CI and btop on one tab, keyboard-only (spec-dashboard).

- **Go-live:** `git -C ~/Dev/tabrail pull --ff-only && cargo build --release --offline && tabrail-tmux restart`, and
  `git -C ~/Dev/vmConfig pull --ff-only` for the CI source script.
- **Migration:** none.
