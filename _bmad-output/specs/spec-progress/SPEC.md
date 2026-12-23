---
id: SPEC-progress
companions:
  - ../../../README.md
  - ../../../AGENTS.md
sources: []
---

> **Canonical contract.** This SPEC and the files in `companions:` are the complete, preservation-validated contract for what to build, test, and validate. Source documents listed in frontmatter are for traceability — consult them only if you need narrative rationale or prose color this contract intentionally omits.

# Progress: one place to look at everything that runs

## Why

GitHub issue #95. A download, `pacman -Syu`, a build or a long copy runs in some tab among 75, and nothing on the tab says how far it is. Programs can report it with OSC 9;4 (`ESC ] 9 ; 4 ; state ; percent ST`), but tmux drops it, and programs outside the terminal (qBittorrent, Steam) never send it. Lynn wants tabrail and the terminal to be the one place to look for everything that is running.

## Capabilities

- **CAP-1**
  - **intent:** A tab whose pane reports progress shows it on its row, and the row returns to normal when the work ends.
  - **success:** On a throwaway server, `tabrail-progress 1 42` in a work pane makes that tab's row end in a one-cell bar glyph and ` 42%` (more room: the percent too, 26 columns: the glyph), state 2 shows a red `✗`, 3 a `◌`, 4 a `⏸`; `tabrail-progress 0`, the pane's command being a shell again, or an `@progress` older than 5 minutes clears it; `tabrail-progress run -- sleep 2` shows `◌` for two seconds; a row without progress is byte for byte what it is today (the row tests).
- **CAP-2**
  - **intent:** A program that sends OSC 9;4 needs no wrapper: the hub reads it from the pane's output.
  - **success:** A pane that prints `printf '\e]9;4;1;57\a'` shows 57% on its row within a second, `\e]9;4;0\a` clears it; panes running `claude` are not watched; at 75 tabs the hub's idle CPU and PSS stay within +0.05 points and +1 MiB of the tree without it, and a pane running `yes` holds a tab switch back for about a second when the flood starts and at each wait's end (60 s, doubled up to 5 min), never for as long as it runs; the program itself runs on, with a terminal attached or not.
- **CAP-3**
  - **intent:** Programs outside the terminal show their progress in the dashboard's CI panel.
  - **success:** `~/Dev/vmConfig/tabrail-ci/source` prints, with a stub qBittorrent Web API and a stub Steam folder, one running row per download (`stage` `43% 2.1 of 4.9 GB`, state `running`, a finished one `passed`), silent when neither is configured; with nothing configured its output is byte for byte what it was.

## Constraints

- CAP-1: the helper is `tabrail-progress` (bash, under 100 lines, no `eval`, `$TMUX_PANE` implied, `--pane %N` for a script that acts for another), the option name `@progress` with the value `STATE;PERCENT;EPOCH`, read by `src/model.rs` FIELDS (new names at the end) and drawn by `src/row.rs`/`status.rs` (display only: nothing there writes an option). One cell for the percent (`▁▂▃▄▅▆▇█`), the percent text only where the name keeps 8 characters. A Claude tab keeps its Claude state and the glyph stands in front of it. The `run` wrapper never changes the command's exit status and clears on `INT` and `TERM`.
- CAP-2: `src/hub.rs` attaches with `no-output` (`-f ignore-size,no-output`); the story begins with a measurement on a throwaway server (what `%output` costs the hub at 75 idle panes, with eight Claude-like streaming panes, with a flooding pane) and writes the numbers in its notes; if the budget breaks it stops and reports, it does not ship a slower hub. OSC is read across `%output` chunk boundaries (a sequence split in two lines), BEL or ST terminated, any other `OSC` ignored, a sequence longer than 64 bytes dropped. The hub sets `@progress` through its own connection, once per change; sidebars read it as in CAP-1. The hub stays the only control client.
- CAP-3: vmConfig only (`~/Dev/vmConfig/tabrail-ci/`): `downloads` (and its `.jq`/awk helper, files under 100 lines, tests with stub `curl` first on PATH and a throwaway Steam folder), started by `source` in the background as `jenkins` is, exits 3 silently when nothing is configured; a config file `~/.config/tabrail/downloads` (`qbittorrent=URL`, `steam=DIR` lines); no secret in argv, environment or output (a login only through `~/.netrc`); a source that fails or times out (8 s) adds no rows and never delays the GitHub rows. The tabrail repo gets README and CHANGELOG lines and a `Check:` bullet; it names no real host.
- Files under 100 lines; README (the helper, the option, which program sends what, the hub's reading, the sources), AGENTS.md (`@progress`, the helper, the hub's `no-output` and its exception), CHANGELOG lines. Synthetic names only; nothing contacts a real qBittorrent, Steam or GitHub.

## Non-goals

- A drawn multi-cell bar on the row, a sixth dashboard panel, progress of a Claude turn, a bar for a tab's several panes (spec-split-tab decides which pane a row follows), notifications when a download ends, controlling a download from the panel (pause, remove), any Steam network call.

## Success signal

On a throwaway server a `printf` of OSC 9;4 in one pane shows on its row and clears; `tabrail-progress run` wraps a build; the hub's measured cost stays within its budget; the CI panel of a throwaway server with stub sources lists the downloads. On Lynn's machine a `pacman -Syu` (if it sends OSC 9;4) and a qBittorrent download show where she looks.

## Assumptions

- States follow Windows Terminal's OSC 9;4 (0 remove, 1 normal, 2 error, 3 indeterminate, 4 paused). A program that never ends its progress is cleared after 5 minutes without an update.

## Open Questions

1. The one-cell glyph with an optional percent is a default; a wider bar or a row-background fill are the alternatives (cost: a row's name loses cells, or the draw code splits styled text).
2. If the measured cost of reading all panes' output breaks the budget, CAP-2 narrows to panes whose foreground command is no shell (the sidebar already knows it per tab) or ships only the helper.
3. Whether her qBittorrent has the localhost bypass on, and where Steam's library lives, are for her to check on the machine that runs them.
