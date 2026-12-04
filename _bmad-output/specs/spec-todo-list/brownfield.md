# Brownfield: what a corner pane runs into

## tmux 3.8 floating panes

`new-pane` makes a floating pane: `-X/-Y` place its top-left corner, `-x/-y` size it (`%` allowed),
`-B none` drops the border, `-s` sets its style, `-A` keeps it above a zoomed pane, `-d` leaves the
active pane alone. It is not modal unless `-O`. It hides what is under it; nothing in tmux draws
see-through. `pane_floating_flag` tells it apart in formats.

## Panes tabrail counts as a tab's own

A corner is a pane in the tab; every place that counts a tab's own panes must skip it:

- `src/main.rs` list (`-f '#{!:#{@sidebar}#{@reader}#{@reader_slot}}'`), `src/model.rs`, `src/width.rs`.
- `tabrail-tmux:80` closes a tab left with only `@sidebar`, `@reader`, `@reader_slot` panes;
  `tabrail-tmux:64` kills slots on restart.
- `tabrail-act`, `tabrail-jump`, `tabrail-reader`, `tabrail-reader-move`, `tabrail-reader-size`,
  `tabrail-slot`, `tabrail.tmux` (layout and resize hooks keyed on `@reader`/`@reader_slot`), and the
  tests that list own panes (`tabrail-test-lib` `own`, `fixed`, `widths`).
- AGENTS.md lists every option name tabrail uses; running sidebars find each other by them.

## Precedents

- The reader bar (`@tabrail_reader`, README "Reader pane"): one process moved from tab to tab, idle
  `tabrail-slot` panes in the other tabs, grows on a click into it, shrinks on a click into the tab's
  own pane, survives `tabrail-tmux restart`.
- `tabrail.tmux` `MouseDown1Pane`: a non-sidebar pane is selected on the press, so a click into the
  corner gives it the keyboard; `last-pane`/focus hooks are how the bar shrinks.
- Perf (spec-performance, README): a tab switch shows its sidebar current after ~8 ms at 5 tabs; idle
  hidden sidebars make no tmux calls (`shown.rs`).
- tmux-resurrect (`~/Dev/vmConfig/tmux.conf:90` `@resurrect-processes`) restores the slot and
  sidebars by command match; a floating pane would come back tiled unless kept out or recreated.
- The agent journal (`~/Dev/vmConfig/journal-reader/`, spec-agent-journal) is how agents already
  write to a shared local store from every project; `~/.claude/CLAUDE.md` is a plain file (not in
  vmConfig) and holds Lynn's global agent instructions.
- `prefix t` is tmux's clock mode, unbound in Lynn's config.
