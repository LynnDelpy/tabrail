---
title: 'The backup panel lists overviews, the problems behind Enter'
type: 'feature'
created: '2026-12-23'
status: 'in-progress'
baseline_commit: '5c7ddb4f354207d38b7cdab16080744d7ccde7d1'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard-trim/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard-trim/trim-layout.md'
  - '{project-root}/_bmad-output/specs/spec-backup-panel/backup-layout.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** The backup panel's list mixes a summary row per environment and kind with a row for every failed or late item, and says little (SPEC CAP-4). Lynn wants an overview, and the problems on a page of their own behind Enter.

**Approach:** The line format gains a kind, `item`: `item id name ref state since [url [note]]`, `ref` the id of the `backup` row it belongs to, `note` why, states and `since` as a `backup` row's; an item whose `ref` names no `backup` row is skipped, and a panel never lists an item in the list. The list is the `backup` rows (order and ages as now). Enter on a row that has items opens its page (`src/backup/open.rs`, `open/screen.rs`, as the CI panel's open run in spirit): the row's line on top, then its items, failed, late, running, each oldest first (mark, name, state, age, where there is room the note), `j` and `k` and the arrows scroll, Enter on an item puts its note and URL on the last row, `←` or Esc goes back with the selection kept (a grown panel's Esc is the page's). A row with no items keeps what Enter does now (its note and URL). The list's last row says `Enter: the N problems` while the selection has items and nothing else wants that row (stale, `+N more`, Enter's text win). A refresh that drops the open row closes the page.

## Boundaries & Constraints

**Always:**
- Files under 100 lines: `src/backup.rs` (89), `source.rs` (99), `rows.rs` (69), `select.rs` (79) have little room: new state in `open.rs` and `open/*.rs`, tests beside each. A panel with no `item` row, or a source that still prints item rows as `backup` rows, works as now.
- The table keeps `item` rows next to `backup` rows (ids unique per kind, the first stands, kept while the command fails, forgotten on another `@tabrail_backup`); counts (`stat`) are the source's.
- Ages count each second in the page; keys, press, wheel, focus and the dashboard's arrows work in the page as in the list (`input/go.rs`: `↑` on its first row goes to the panel above).
- The fake source (`test/tabrail-dash-backup-fake`) learns `item`; `tabrail-dash-backup-test` and `-keys` gain the page; README (line format, keys), AGENTS.md (the panel paragraph), `backup-layout.md` of spec-backup-panel is not rewritten (a note in this spec's memlog), CHANGELOG with a `Check:` bullet. Synthetic names only.

**Never:** a call to any service from a test; a new key beyond Enter, `←`, Esc; a change to what the source prints (story 5).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| List | 3 `backup` rows, 5 `item` rows | the 3 rows, no item, the title's counts | N/A |
| Enter, items | a row with 2 items | its page: the row, then the 2 items in order | N/A |
| Enter, none | a row with no item | its note and URL on the last row, as before | N/A |
| Item | Enter on an item | its note and URL on the last row | N/A |
| Back | `←` or Esc | the list, the selection on the same row | N/A |
| Grown | Alt+o, Enter, Esc | the page's Esc is the page's: `←` goes back, Esc gives the page | N/A |
| Orphan | an item whose ref names no row | skipped | N/A |
| Refresh | the open row gone from the answer | the list | N/A |
| Failing source | stale | the rows and items kept, stale on the last row | N/A |
| Old source | item rows as `backup` rows | listed as now | N/A |

</frozen-after-approval>

## Code Map

- `src/backup/parse.rs` (kinds `backup`, `stat`: add `item`), `rows.rs` (`Row`, `Table::update`, `view`), `select.rs` (keys, `text`), `screen.rs` (`screen`, `last`), `source.rs` (the table), `src/backup.rs` (`turn`: the page's draw and keys), `src/grown.rs` and `src/input/*` (Esc and `←`), tests `src/backup/*/tests.rs`, `test/tabrail-dash-backup-fake`, `-backup-test`, `-backup-test-keys`.

## Tasks & Acceptance

**Execution:**
- [ ] The parser, the table, the page, the list's hint, the fake and the tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet (with `@tabrail_backup` set to the fake: Enter on a row opens its items, `←` back).

**Acceptance Criteria:**
- Given the matrix, then each row as written, in the shell tests and the unit tests; the other panels as before.
- Given `window_layout` before and after opening a page, then it is equal.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`; `test/tabrail-dash-backup-test`, `-keys` and the rest of the dashboard tests, one at a time, her groups hash unchanged around each; `DASH=1 tabrail-perf-test 5 75` against main: no regression.
