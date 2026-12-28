---
title: 'Themes'
type: 'feature'
created: '2026-12-26'
status: 'in-review'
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

## Design Notes (rulings of the spec chat, 2026-12-28; the frozen block above is untouched)

- The folder is `themes/`, not `palette/` (`palette` is the group tints' file at the repo root, read by `tabrail-colour`). The five files are `include_str!`ed into the binary: one source, no folder looked for at run time, no theme of one's own without a rebuild (single colours are `theme.KEY HEX` lines); the scripts read the same files.
- Format: `KEY VALUE` a line, `#` a comment, a value six hex digits or `ansi:N` (N 0 to 15, the `terminal` theme: `rgb()` writes `38;5;N`). Keys (`theme::KEYS`): text current tab busy pin wait done dim dark failed; `fail` is `wait`, anything else `dim`, as before. Every theme names all ten (`theme/tests/files.rs` pins each value).
- Order: default theme, chosen theme, the settings file's `theme.KEY HEX` lines, `TABRAIL_PALETTE` (its first pair of a key wins, as it did). A bad hex or an unknown name is ignored with one line on stderr and the rest of the file still applies; `theme::resolve` returns the warnings, `init` prints them before anything draws.
- Rows: `Theme` (key `theme`), `Light theme` (`light-theme`, latte first), `Dark theme` (`dark-theme`), `Auto switch` (`auto-theme`, `Kind::Choice(off, on)`: a Feature would be on by default). The page says `after a restart` (`when Auto is on` on the two). The popup is `-h 30` (11 rows: 27 lines in the worst case); a shorter client loses the keys line first, then the `To fix:` lines. The page never restarts the sidebars.
- `draw.rs` loses `hex`, `pick`, `parse`, `fg`, `rgb` and `DIM` to `draw/colour.rs` as a pure move (the first commit, every test unedited), re-exported; `hex()`/`fg()` stay one lookup: a table set once by `init()`, and where `init` never ran (`cargo test`) the same function resolves from `TABRAIL_PALETTE` and the default theme at its first call.
- Auto: only at process start with Auto on: tmux's `#{client_theme}` (one `display -p`), else `COLORFGBG`'s last field, else dark. Untested: the tmux branch against a real terminal (a throwaway server has none that reports: `#{client_theme}` is empty there, and `set -g theme` does not drive it); it is unit-tested as a parser, the `COLORFGBG` branch end to end.
- `terminal` and `head::lit`: `lit` splits a row on `\x1b[38;` (hex `38;2;R;G;B` and `38;5;N` alike) and turns each colour into `dark`; under `terminal` `dark` is `ansi:0`, black, as the band is lit to a brightest channel of 200 (`tree::colour`), so black reads on it (white would not). A group's tint is no key and stays hex (known gap under latte).
- The picker: `tabrail --theme` prints `key value` lines (classified in `args.rs`: `usage` and the refusal of an unknown argument hold), `tabrail-pick` reads them once and falls back to `themes/catppuccin-mocha` where the call fails; with the default theme fzf gets today's two `--color` strings byte for byte (pinned in `tabrail-theme-test-more`). `tabrail-colour`'s swatches write `#cdd6f4` themselves: named in README, not themed.
- Tests: the lib unsets `TABRAIL_PALETTE` and `COLORFGBG` (the user's terminal reaches a throwaway server); the default is Mocha, so no forcing switch is needed.

## Tasks & Acceptance

**Execution:**
- [x] The theme files and loader, the settings rows, the overrides, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet.

**Acceptance Criteria:**
- Given each row, then the escape codes drawn.
- Given every file, then none is over 100 lines.

## Implementation Notes

- Deviation from the spec chat's suggestion (ruling C): under `terminal` the lit header's text is `ansi:0`, not 15: the band behind it is bright (a tint scaled to a brightest channel of 200), so the dark colour is the readable one.
- The picker's fallback is `themes/catppuccin-mocha` read by the script, not a second hard-coded copy of Mocha's hexes in bash: one source. With neither file nor binary, fzf gets `-1`, the terminal's own.
- The Light and Dark rows' note reads `when Auto is on`: the settings shell test finds a row by its label, and a note that names `Auto switch` made the Light theme row match for it.
- `head::lit` is split into `lit` and `lit_in(line, tint, text, dark)` so the `terminal` case is a unit test (the colour table is a process-wide table).
- `main.rs` stays at 100 lines: the four one-line panel arms became one line, which made room for `theme::init` and the `--theme` arm.

## Review Triage Log

Three reviewers (blind 14 findings, edge-case 5 and 2 claims, verification-gap 1 gap and 1 other); duplicates across layers are one row ("as X").

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| Blind: latte's tinted headers are dark text on a dark tint; the docs understate it | medium | patch (docs) | the known gap of ruling C (a tint is no key); README's Not seen now says it plainly; whether the tint should follow the theme is a question recorded in the memlog |
| Blind: `terminal` has fixed indices, no terminal-default value | medium | patch (docs) | README names the ten entries and says to use another theme where the palette puts its background on one; a `default` value is another format and `lit` would need a second split |
| Blind: Auto's tmux ask is unbounded, once per process | low | patch | `timeout -k 1 1`, and none outside tmux (the default server is never asked); the argv is a unit test and a stand-in tmux in `tabrail-theme-test` sees it; once per process is the ruling (one `init`), only with Auto on |
| Blind: which client tmux answers for (the hub's control client is one) | low | rejected | `display -p -t PANE` takes tmux's best client of the session, one with a terminal; unverified against a reporting terminal, which README and CHANGELOG's `Check` say and give the command to see it |
| Blind: it runs before the rival-sidebar check | low | rejected | only with Auto on, one bounded call; the check itself calls tmux the same way |
| Blind: COLORFGBG is the server's environment; `--theme` in a shell is the shell's | low | patch (docs) | README says whose environment it is |
| Blind: a bad `light-theme` falls to Mocha, not Latte (as Edge 3, Gap other) | medium | patch | the row's own default, which the page shows for it; `resolve` and its tests changed, the warning names it |
| Blind: a mistyped `theme.KEY`, `theme.fail` or palette key is silent (as Edge 2) | low | rejected | the spec names only a bad hex; listing stray lines needs a new `File` method and branches; README says such a line is ignored without a word; a sidebar's stderr is overwritten by its first frame anyway |
| Blind: override syntax is narrower than the files; three validators; `rgb` falls back to 7 | low | rejected | the spec says HEX; the fallback is unreachable (the resolver emits only valid values) |
| Blind: the page does not show which theme row is in force | low | rejected | not in the frozen intent; each note says when its row applies |
| Blind: the five names are copied in `rows.rs` | low | rejected | pinned by `the_rows_lists_are_the_themes_there_are_and_each_first_is_what_the_loader_uses_with_no_line` |
| Blind: `{:<8}` leaves the notes unaligned for 16-character names | low | rejected | a state column of 16 pushes the 44-character `write failed: the settings file is not UTF-8` note past the popup's 77 columns and cuts it (`tabrail-settings-test-more` caught it); the theme rows' notes start 8 columns later than the others, which is cosmetic |
| Blind: `a_missing_file_is_every_default...` was weakened to a union | medium | patch | removed; `every_row_reads_its_own_default_with_no_file...` pins each row's exact default |
| Blind: the keys test covers literals only; `pick` turns an unknown key into `dim` silently | low | rejected | unknown to `dim` is the old behaviour and pinned (`draw/tests.rs`), so `pick` cannot assert; the dynamic kinds are a hand list and every mark's key, a new kind needs a line there |
| Blind: `tabrail-colour`'s swatches hard-code `#cdd6f4` | low | rejected | ruled: named in README's Not seen |
| Blind: `head.rs:56` says dark #1e1e2e | low | patch | says `dark` (#1e1e2e in Mocha) |
| Blind: docs contradict (memlog 29, CHANGELOG 26, "same files") | low | patch | the memlog is the spec chat's (the page needs 29 rows in a popup of 30); CHANGELOG line 12 says 30; AGENTS.md says what `tabrail-pick` reads |
| Blind: the two readers disagree on `text cdd6f4 # note` | low | patch (docs) | README and AGENTS.md: a comment is a line that starts with `#` |
| Blind: `main.rs` and `settings/tests.rs` sit at exactly 100 lines | low | rejected | not over 100; main at exactly 100 is the spec chat's ruling |
| Edge 1: `lit` under `terminal` for a group with no tint is black on dark grey | low | rejected (docs) | only a drag over an untinted header under `terminal`; a fix needs a per-theme band; README's Not seen says it |
| Edge 6 (claim): the folder is `palette/` | low | rejected | ruling A: `palette` is a file, the folder is `themes/`; Design Notes |
| Edge 7 (claim): every file under 100 lines | low | patch | `settings/tests/page.rs` was 101 at the base, now 100 |
| Gap: no test sees a non-empty `#{client_theme}` answer or the ask's argv | medium | patch | `argv` unit test, and a stand-in tmux in `tabrail-theme-test`: its answer (light) beats `COLORFGBG` saying dark, and none is asked outside tmux |
| Gap other: the page shows `light-theme nowhere` as Latte, the loader drew Mocha (as Blind 7) | medium | patch | as above |

## Verification

**Commands:**
- `cargo test`, `test/tabrail-theme-test`, `test/tabrail-colour-test`, `test/tabrail-reader-test`, `test/tabrail-perf-test 5 75` (ABBA) -- expected: no FAIL, no regression, her groups hash unchanged around each, one tmux test at a time.

## Verification record

Builder, 2026-12-28, tree as pushed. `cargo test --offline`: 719 passed in the binary's unit tests (+7 of the other target, as before); `cargo build --release --offline` clean but for the one warning of `src/ci/open.rs` that was there. Unit tests cover every row of the matrix: default (the old table copied into `theme/tests/files.rs`, compared for every key the old lookup knew and for `fail`, unknown and empty), named (every value of every theme pinned), override and bad hex, `TABRAIL_PALETTE` winning (first pair of a key), Auto (rows, order, only with Auto on, tmux's answer, COLORFGBG ranges, the order they are asked in), `terminal` (`rgb` writes `38;5;N`, `lit_in` on both kinds of colour), unknown (the row's own default, one warning). `test/tabrail-theme-test` (25 ok) drives the sidebar's escapes through `tabrail-tmux restart` for each case, the dashboard's agents panel and a corner under the default and tokyo-night and the panel under `terminal`, and `tabrail-pick` through a stand-in fzf (today's two `--color` strings byte for byte with no line); a stand-in tmux sees the one bounded question. Mutants (`mut-look3.py`, through `cargo test`): 40, all killed (three lived on the first pass: a 7-digit hex, a palette applied before the overrides, which was my mutant's error, and the notes' column; each got a pin and was killed); four shell-only mutants (colours never set, tmux asked outside tmux, the picker's highlight, the picker's fallback file) killed by `tabrail-theme-test`. Shell tests, one at a time with the groups file's hash the same around each, all rc 0: group-drag 24, tab-drag 47, tree-drag 5, agents-block 22, dash-agents 37, corner 56, reader 34, scroll 38, menu 43, claude 10, args 11, colour 24, settings 29, theme 25. Not run by the builder: the perf comparison and the other shell tests. Not tested at all: `#{client_theme}` answering light or dark on a real reporting terminal (the stand-in proves the question and its use of the answer, not what tmux says); the hook-free flip of a terminal's theme while sidebars run (read at start, by ruling).

