---
id: SPEC-backup-panel
companions:
  - backup-layout.md
  - ../spec-dashboard/dashboard-layout.md
  - ../../../README.md
  - ../../../AGENTS.md
sources: []
---

> **Canonical contract.** This SPEC and the files in `companions:` are the complete, preservation-validated contract for what to build, test, and validate. Source documents listed in frontmatter are for traceability — consult them only if you need narrative rationale or prose color this contract intentionally omits.

# Backup panel: the daily backup check on the dashboard

## Why

GitHub issue #114. The state of the backups is only visible in Grafana boards that need a fresh login every day. Lynn's daily routine should be: open the Teleport connection, open the dashboard. The dashboard already answers what runs (agents, CI, git) and what is connected; backups are what she still opens a browser for.

## Capabilities

- **CAP-1**
  - **intent:** A sixth dashboard panel, backup, shows each backup's last run, its age and its result, from a configured command, as the CI and git panels show theirs.
  - **success:** With a fake source command (`@tabrail_backup`) printing three backups (one `ok`, one `failed`, one `running`) and two counts, all synthetic: three rows in the order failed, late, running, ok (oldest first within a state), the counts in the panel's title, each age counting every second from the line's epoch; a failing or hanging command leaves its rows with a `stale` age mark while the other panels update; Enter shows the row's note and URL on the last row; the grown panel scrolls every row; a hidden page runs nothing and kills a running command; the focus order is agents, CI, git, connections, backup, system and the arrows follow the page; a dashboard open with five panels keeps its five; with `@tabrail_backup` unset the panel says how to set it.
- **CAP-2**
  - **intent:** The default source prints the real backups' state without a Grafana login.
  - **success:** `~/Dev/vmConfig/tabrail-backup/source`, against stub Prometheus answers (PromQL through her Teleport kube login, never Grafana), prints one summary row per environment and kind (prod and test of Solr, CloudNativePG, K8up) with the worst state of its items and the oldest last success, one row per failed or late item (late: older than 26 hours, a config key), and the `stat` counts, in the panel's line format; an unreachable origin makes it exit non-zero with a message on stderr only, so the panel shows `stale`; nothing secret in an argument, the environment or its output.

## Constraints

- CAP-1: `tabrail --backup` (`src/backup.rs` and `src/backup/*`) is the git panel's twin (`src/git*`, itself the CI panel's): the same option plumbing (`@tabrail_backup` the command, `@tabrail_backup_every` its seconds, default 300, 1 to 86400 else 300), the same run rules (only while the page is shown, a hidden panel kills a running command with its children, a limit of two thirds of the interval, output capped at 4 MiB, one turn a second so ages count), the same stale mark, selection, `+N more` and grown panel. Reuse `ci::job`, `ci::screen::last`, `age`, `shown`, `grown`, `input/keys`; share a parser with git only where it saves lines, never change what the git or CI panel does.
- Line format (`backup-layout.md`): tab-separated, at least six fields, extra ignored, control characters stripped, a repeated id dropped, bad lines skipped, lines but none valid a failure, empty output a valid empty answer: `kind id name ref state since [url [note]]`. `backup`: `state` is `failed`, `late`, `running` or `ok`; `since` the epoch the last run ended (a running one: started). `stat`: name a label, ref a value, in the title as `1 failed · 2 ok`. Any other kind is skipped. The panel never judges an age: `late` is the source's call.
- Layout: the top row stays agents, CI, git; the bottom row is connections, backup, system. Backup 30 columns (24 at least), connections 24 at least, btop its old rule (55% of the page, 80 columns at least): backup's 30 come out of connections where the page has room (231 columns: 60 / 30 / 112) and out of btop where it has not, so a window under about 165 columns shows btop's own too-small line. Settled 2026-12-23: a fixed 24 for connections (24 / 30 / 148 at 231) would shrink a panel that had 77 columns there to feed btop columns it does not use; `widths` in `tabrail-dash-build` is the one place to change it. `@dash_big` gains a sixth field (backup's width); an older value has the default for it. The panel is told it holds the keyboard (`TOLD`), is never `@sidebar`, and no `sleep` is named as the binary. The sidebar's width, the reader bar and every other tab never change (`window_layout` checks as story 10 of spec-dashboard did).
- CAP-2: vmConfig only (`~/Dev/vmConfig/tabrail-backup/`, files under 100 lines, tests with stubs first on PATH). The source never opens a Teleport connection or a tunnel; no secret in an argument, the environment or an output (a login only through `~/.netrc`); a build or test never contacts a real backend, backup host or Grafana, and Lynn runs the real source once.
- Files under 100 lines; README, AGENTS.md (`@tabrail_backup`, `@tabrail_backup_every`, `@dash_panel` value `backup`), CHANGELOG with a `Check:` bullet. Synthetic names only (`backup-a`, `backup-b`).

## Non-goals

- Starting, restarting or checking a backup from the panel (it only reads), graphs or history, alerts outside the panel (sidebar, reader bar, notifications), replacing the Grafana boards, a page inside an existing panel (open question 2).

## Success signal

On a throwaway server the fake source's backups show in the panel in order with counting ages, the stale mark and the grown view work, and the other five panels are as before. On Lynn's machine, once the origin is chosen and its source written: open the Teleport connection, open the dashboard, and each backup shows its last run, age and result without a browser.

## Assumptions

- The boards cover every namespace, cluster and collection of two environments, so the source sends six summary rows and one row per failed or late item; the panel can hold dozens of rows when much fails and scrolls like the others.
- A refresh every 300 s is enough: the backups run daily.

## Open Questions

1. Answered: through her Teleport kube login, from the Prometheus behind each Grafana, with the series of story 2. Not known: the boards' own queries (they are not in the clusters), so `failed` and `late` follow story 2's definitions and may differ from a board's colours; a kind with a weekly schedule needs its own `maxage`, which is hers to set.
2. A sixth panel is the default; a page inside an existing panel is the alternative. The panel's cost: 30 columns, from connections and btop, so a window under about 165 columns shows btop's own too-small line.
