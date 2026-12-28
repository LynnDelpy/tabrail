---
title: 'Themes'
type: 'feature'
created: '2026-12-26'
status: 'in-progress'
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
- Tests: the lib unsets `TABRAIL_PALETTE` and `COLORFGBG` (her terminal reaches a throwaway server); the default is Mocha, so no forcing switch is needed.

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

## Verification

**Commands:**
- `cargo test`, `test/tabrail-theme-test`, `test/tabrail-colour-test`, `test/tabrail-reader-test`, `test/tabrail-perf-test 5 75` (ABBA) -- expected: no FAIL, no regression, her groups hash unchanged around each, one tmux test at a time.
