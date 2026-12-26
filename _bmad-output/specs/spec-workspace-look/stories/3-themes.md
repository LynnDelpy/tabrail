---
title: 'Themes'
type: 'feature'
created: '2026-12-26'
status: 'ready-for-dev'
baseline_commit: '67edfa7'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-workspace-look/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** the colours are Catppuccin Mocha or `TABRAIL_PALETTE`'s pairs: no named choice, no light variant (SPEC CAP-3).

**Approach:** named themes, each a full set of the palette's keys, as files in a folder the binary and the scripts both read (`palette/`; the format is yours, documented in README): `catppuccin-mocha` (today's bytes, the default), `catppuccin-latte`, `tokyo-night`, `gruvbox`, `terminal` (the host terminal's ANSI colours). The settings page (story 1 of spec-chat-gate) gets `Theme`, `Light theme`, `Dark theme` and `Auto switch` (a plain on or off read at start of a sidebar: it follows the terminal's reported background where tmux has it, else `COLORFGBG`, else the dark one); single colours are overridden by `theme.KEY HEX` lines in the settings file; `TABRAIL_PALETTE` still wins over all. The sidebar, the panels and the corner read the same set (`draw.rs`'s lookup is the one place).

## Boundaries & Constraints

**Always:**
- `catppuccin-mocha` and no setting draw byte for byte as today; every theme names every key (a test lists the keys the code reads and each theme's keys); a bad theme name or a missing file falls back to the default with one stderr line.
- Corner and panels are other processes and read the same files, no copy of the table.
- Files under 100 lines; unit tests; `test/tabrail-theme-test` on a throwaway server (a sidebar's escape codes under two themes differ and the default matches); README (themes, the keys), AGENTS.md, CHANGELOG with a `Check:` bullet. Synthetic names.

**Never:** a theme that changes a layout, a width or a glyph; a colour read per redraw from disk (read at start and at a restart).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Default | no setting | today's bytes | N/A |
| Named | `tokyo-night` | its colours in the sidebar, panels and corner | N/A |
| Override | `theme.current ff0000` | that one colour | bad hex: ignored, one stderr line |
| Env wins | `TABRAIL_PALETTE` set | its pairs over the theme | N/A |
| Auto | light terminal, auto on | the light name's theme | unknown: the dark one |
| Terminal | `terminal` | the ANSI palette indices, no hex | N/A |
| Unknown | a name with no file | default, one stderr line | N/A |

</frozen-after-approval>

## Code Map

- `src/draw.rs` (`fg`, `parse`, `SET`), `palette/`, `src/corner.rs`, the panels' draw code, `README.md` (the palette section), story 1's settings.
- Tests: `src/draw/tests`, `test/tabrail-theme-test`, `test/tabrail-colour-test`.

## Tasks & Acceptance

**Execution:**
- [ ] The theme files and loader, the settings rows, the overrides, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet.

**Acceptance Criteria:**
- Given each row, then the escape codes drawn.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-theme-test`, `test/tabrail-colour-test`, `test/tabrail-reader-test`, `test/tabrail-perf-test 5 75` (ABBA) -- expected: no FAIL, no regression, her groups hash unchanged around each, one tmux test at a time.
