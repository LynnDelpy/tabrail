---
id: SPEC-dashboard-trim
companions:
  - trim-layout.md
  - ../spec-dashboard/dashboard-layout.md
  - ../spec-backup-panel/backup-layout.md
  - ../../../README.md
  - ../../../AGENTS.md
sources: []
---

> **Canonical contract.** This SPEC and the files in `companions:` are the complete contract for what to build, test and validate. Derived from `.memlog.md`.

# Dashboard trim: only the PRs that concern Lynn, the CI run's keys in view, no btop

## Why

Lynn's own words (2026-12-23): btop out of the dashboard; in the CI panel Enter should show a run's stats and log and then the keys to restart or stop it; the git panel lists far too many pull requests (not older than about a month, only the ones assigned to her and not to her team, or the ones assigned to the infra team). Backup panel (said later the same day): the list is a mix of summaries and problem rows and says little; the problems belong on a page of their own, behind Enter. Most of the CI part exists since the second dashboard release (Enter, `l`, `r`, `c`, README) but nothing on screen names the keys, and the Jenkins rows need `~/.config/tabrail/jenkins` and `~/.netrc` (README): writing them is hers, not a story.

## Capabilities

- **CAP-1**
  - **intent:** The git panel lists only the pull requests that concern Lynn: her own, the ones that ask her personally for review or are assigned to her, and the ones that ask a team she names (the infra team), all created within the last N days (30).
  - **success:** With a stub `gh` and a config naming one team, the one GraphQL call carries `author`, `user-review-requested`, `assignee` and `team-review-requested:ORG/SLUG` searches each with `created:>=` the date 30 days back, and never the plain `review-requested` (it includes the teams she belongs to); a PR in two lists is one row; the team's rows have state `review`; without a config there is no team search and 30 days.
- **CAP-2**
  - **intent:** An open CI run names the keys that work for it, in view.
  - **success:** The open run's screen has a dim legend row above the URL row: `l log`, `← back` always (`l stages` in the log), `c stop` only while the run runs or waits, `r restart` only when it is over, and `← back` alone where no `@tabrail_ci_ctl` is set; it gives way first when the panel is short; `tabrail-dash-ci-open-test` and the unit tests pin each state.
- **CAP-4**
  - **intent:** The backup panel is an overview, one row per environment and kind; Enter on a row opens a page with the problems of that row, what failed or is late and why, and `←` goes back.
  - **success:** With a fake source printing three `backup` rows and five `item` rows (`item id name parent-id state since url note`), the list shows the three rows and no item; Enter on a row with items shows its items, failed first, late, then running, each oldest first, with the note on the row and the URL on Enter; Enter on a row with none shows its note and URL as before; `←` or Esc is back with the selection kept; the default source prints the problems as `item` rows and no longer mixes them into the list.
- **CAP-3**
  - **intent:** The dashboard has no system panel: btop is gone, and its room goes to the panels Lynn reads.
  - **success:** A fresh dashboard has five panels, agents, CI and git over connections and backup (`trim-layout.md`); no `btop` process runs in any dashboard after the go-live steps; focus order, arrows, grow and shrink, restart and restore all work with five; the sidebar, the reader bar and every other tab's `window_layout` never change.

## Constraints

- CAP-1 is vmConfig only (`~/Dev/vmConfig/tabrail-git/`, files under 100 lines, tests with a stub `gh` first on PATH). The team's `ORG/SLUG` and `days` are in `~/.config/tabrail/git` (`TABRAIL_GIT_CONFIG`), never in a repo, fixture or PR text. The qualifiers are GitHub's own (`user-review-requested:@me`, `team-review-requested:ORG/TEAM`, `assignee`, `created:>=YYYY-MM-DD`); that GraphQL `search` takes them like the web search is not shown by the docs, so Lynn's real run compares counts.
- CAP-4 is two stories: the panel (tabrail) and the source (vmConfig). The line format gains one kind, `item`: `item id name ref state since [url [note]]` with `ref` the id of the `backup` row it belongs to and `note` why; an item with no such row is skipped, a panel without it skips the kind, so either side can land first (the panel first). Only problems are items (failed, late, running); the ok ones are counted in their row.
- CAP-2 and CAP-3 are tabrail (public repo): synthetic names only; no test runs against her tmux; files under 100 lines; README, AGENTS.md and CHANGELOG with `Check:` bullets.
- CAP-3: an open dashboard keeps its btop until it is closed and opened again (as with every earlier panel), but `tabrail-tmux restart` and a restore of a save made with six panels must neither respawn btop nor fail; `@dash_big` keeps its positional fields (the system width stays as an ignored slot) so a saved or grown value still parses; `tabrail-dash.tmux` unsets the old `session-window-changed[51]` hook, which a running server would keep.

## Non-goals

- A system or resource view anywhere else; a page or key to bring btop back; changing what the CI list shows or how runs are read; the stages and the log on one screen (offered, not asked for); a filter language for the git panel; changing what the backup source counts as failed or late.

## Success signal

On Lynn's machine the git panel shows a handful of pull requests (hers and the ones asked of her or the infra team, from the last month), a CI run opened with Enter says which keys restart or stop it, and the dashboard has no btop and no "too small" line.

## Assumptions

- "Not older than a month" is the PR's creation date (`created`); `updated` is the alternative and one word in the search.
- "Assigned to me" means asked of her: a direct review request or the assignee field; her own PRs stay (few). Her own old PRs fall under the age rule too.
- The bottom row without btop is connections and backup, half the page each, 35% of the rows (`trim-layout.md`).

- The summary rows tell more once btop is gone: the bottom row is then about 66 columns of backup at 160 columns wide, so what it covers and its note show on the row (they need over about 44 columns).

## Open Questions

1. The stages and the log on one screen where the panel has room (now `l` switches): not built; say so and it is a story.
2. The spec-backup-panel layout decision (btop 55%, backup's 30 out of connections) is moot once CAP-3 lands; that spec is not rewritten.
