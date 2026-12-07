---
title: 'Alt+0 counts a failed Claude as done'
type: 'feature'
created: '2026-12-07'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-claude-stale-state/SPEC.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** A turn ended by an API error now leaves `@claude` `failed` (story 1); Alt+0 knows only `waiting` and `done`, so it would never visit a Claude that stopped on an error (SPEC CAP-2).

**Approach:** `tabrail-jump` puts `failed` in the done tier, ordered among the done tabs by `@claude_waits` as they are.

## Boundaries & Constraints

**Always:** Tier 0 `waiting`, tier 1 `done` and `failed`, nothing else changes in the helper (one `list-panes`, at most one `select-window`, silent, exit 0).

**Never:** Touch the hook, `src/` or the sidebar's look; a tier of its own for `failed`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Failed among done | A done 1000, B waiting 1200, C done 1100, K failed 1050; on idle `shell` | presses: B, A, K, C, B | N/A |
| Failed in a shell | `@claude` failed left on a plain shell tab | never visited | N/A |

</frozen-after-approval>

## Code Map

- `tabrail-jump:20-23` -- the awk filter `p[8] != "waiting" && p[8] != "done"` and `tier = p[8] == "waiting" ? 0 : 1`; header comment names the tiers.
- `tabrail-jump-test` (92 lines) -- `stand NAME STATE WAITS` adds a stand-in Claude tab; the success-signal tabs A, B, C at line 40; checks compare press sequences (`jump shell 4`).
- `README.md` -- the Alt+0 bullet (waiting before done) and the `tabrail-jump` / `tabrail-jump-test` rows of the Files table.

## Tasks & Acceptance

**Execution:**
- [ ] `tabrail-jump` -- `failed` passes the filter into tier 1; header comment says so.
- [ ] `tabrail-jump-test` -- a failed stand-in K (1050) beside A, B, C and a failed `@claude` on a shell tab; existing sequences updated where K now appears; stays under 100 lines.
- [ ] `README.md` -- Alt+0 bullet: a Claude `✗` failed counts as done; Files table rows.

**Acceptance Criteria:**
- Given `./tabrail-jump-test` run alone, then every line reads `ok` and it exits 0.

## Verification

**Commands:**
- `bash -n tabrail-jump tabrail-jump-test && wc -l tabrail-jump tabrail-jump-test && ./tabrail-jump-test` -- expected: parse, under 100 lines, all `ok`, exit 0. Never two tabrail tests at once.
