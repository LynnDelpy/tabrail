# What tabrail costs today

f4l002, 2026-12-07, tmux 3.8, live server up since 2026-11-24: 73 tabs, 220 panes, one session.
16 GiB RAM, 1.4 GiB available, no swap. PSS from `/proc/PID/smaps_rollup` (RSS counts shared
libraries once per process).

## Memory by owner

| Owner | Processes | PSS | Grows with |
|---|---|---|---|
| tmux server | 1 | 557 MiB | scrollback, see below |
| Reader chat's `claude -p` (Haiku, `--continue`), resident since 2026-11-24 | 1 | 141 MiB | its conversation |
| `tmux -C attach-session` per sidebar | 73 | 38 MiB | tabs |
| Sidebars (`target/release/tabrail`) | 73 | 17.5 MiB | tabs |
| Slots still `bash tabrail-slot` (made before spec-performance story 5) | 52 | 17 MiB | until respawned |
| `sleep`s (slots and their `tabrail-slot` child) | 91 | 10 MiB | tabs |
| Outside tabrail: Claude Code sessions | 27 | 7 GiB | |
| Outside tabrail: zsh | 118 | 558 MiB | |

## Scrollback

| Pane kind | Panes | History lines |
|---|---|---|
| Sidebar | 73 | 417752 (busiest tabs 48373, 45291; limit 50000) |
| Tab's own (Claude 162895, zsh 21304) | 74 | 189042 |
| Slot | 72 | 2205 |
| Reader | 1 | 65 |

Throwaway probe, a 40x60 pane drawing sidebar-like RGB lines, each screen after `ESC[2J`: 800
repaints leave 47141 history lines and +42 MiB server RSS, 954 B per line. So the sidebars' history
is ~380 MiB of the server's 557 MiB, heading for ~42 MiB per sidebar.

- Source: `draw::changes` writes `ESC[2J` when its remembered lines are empty; `turn.rs` empties them
  when a hidden sidebar is shown again and when its size changed (resize, reader bar growing).
  tmux's `scroll-on-clear` (on by default) moves the cleared screen into history. Busiest tabs,
  most history.
- Same probe with `scroll-on-clear off` on the pane: history 0, RSS +0.
- `clear-history` frees the lines for tmux to reuse; the server's RSS stays (+41 MiB of 42). RSS
  only falls when the server restarts.
- tabrail-chat's own `changes` (`src/chat/main.rs`) clears the same way.

## Resurrect

`@resurrect-capture-pane-contents on`, full history with escapes, every 15 min (continuum, run from
`after-select-window`). `pane_contents.tar.gz` 3.5 MiB, 37.3 MiB unpacked: sidebars 17.4 MiB (73
files, up to 2.1 MiB each), Claude panes 16.4 MiB, shells 2.5 MiB, slots 0.3 MiB. A restore writes a
pane's saved contents back into it before its program starts, so a restored sidebar or slot starts
with that text, which the first clear pushes into its history.

## Control connections

Every sidebar holds its own `tmux -C attach-session -f ignore-size,no-output`: 73 control clients
on the server. Every notification (tab switched, renamed, `sidebar-refresh` buffer) goes to all 73;
each wakes its client process and its sidebar, 146 processes, of which at most two (the sidebar
shown and, on a switch, the one shown next) have work. Hidden sidebars need from tmux only: the session's
current window, terminals attaching, detaching or switching session, their own tab's layout
change (width, `width.rs`).

## Speed baseline

`tabrail-perf-test 5 50`, main c9bb1d7, release build, load average 0.5, 473 s, exit 0:

```
tabs=5 switch=8ms max=10ms switch@hooks=9ms hooks=9.8/s reader=76ms idle=0.07% hook=9.5ms
tabs=50 switch=20ms max=40ms switch@hooks=18ms hooks=9.8/s reader=104ms idle=0.40% hook=11.2ms
```

Against spec-performance (2026-11-25: 50-tab switch 18-19 ms, reader 95 ms): the reader is over
its 100 ms limit, the hook over 10 ms, the switch 2.5× the 5-tab one (limit 1.5×). ~42 ms of every
reader move is `tabrail-reader`'s `pgrep -f` for a running resurrect restore (~690 processes);
resurrect offers `@resurrect-hook-pre-restore-all` and `-post-restore-all`.
