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

## Baseline with the memory fields (2026-12-10)

`tabrail-perf-test 5 75` after story 1, main 49e4d6c, release build, three runs:

```
tabs=5  switch=9/9/10ms   reader=80/84/96ms    hook=9.4/10.4/11.1ms  hist=1483/1522/1483 grow=0.4-0.5MiB pss=12.3MiB    ctl=5
tabs=75 switch=30/33/41ms reader=120/133/154ms hook=12.2/12.8/15.2ms hist=1698/1695/1699 grow=2.2-2.3MiB pss=164.1-164.3MiB ctl=75
```

Measured on 49e4d6c, not the stories' c9bb1d7: at c9bb1d7 the test has no todo corner, so a run there
would leave out what every later story is judged against. No spec-memory story had landed, so 49e4d6c
is still the state before this spec's work.

The two kinds of field do not read the same way. `pss`, `ctl` and `hist` repeat to within 0.2%, so one
run carries a claim about them; the medians move by up to 37% between runs of one build on an idle
machine, and the 75-tab switch alone spans 30-41 ms, most of the distance CAP-5 asks for. Hence a
speed claim is the median of three runs.

## The todo corners

The 164.2 MiB is not the 55.5 MiB above: that counted sidebars and their control clients only.
spec-todo-list's corners came after this spec was written, and story 1's field counts every process
tabrail runs for the server. Live, from `/proc/*/smaps_rollup`: 74 `tabrail-corner run` shells hold
86 MiB PSS, 1.2 MiB each (six sourced bash files: run, keys, item, draw, big), against 0.24 MiB for a
Rust sidebar. Split and re-measured on the same build: at 75 tabs `pss=79.6MiB corner=85.4MiB`, at 5 tabs
`pss=6.1MiB corner=7.0MiB`. The sum is 165.0 against the 164.1-164.3 the single field measured, 0.5%
apart, so the partition loses nothing. The corners are 52% of what the old field counted, and at
5 tabs one corner costs a tab about what everything else tabrail runs for it costs together. Of the
79.6 MiB: ~39 control clients, ~18 sidebars, the rest slots and the reader.

So `pss` counts tabrail without the corners and `corner` counts the corners. Story 6 moves `pss`
from 79.6 to 52 MiB (CAP-4; story 6's hub measures 51.6), story 7 moves `corner` from 85.4 to 25 MiB (CAP-8).

A run under load measures the machine, not the build. The split run came out with a 5-tab switch of
24 ms against 9-10 ms clean and a 5-tab hook call of 38.9 ms against 9.4-11.1, slower than the same
run's 75-tab one, at load average 8.4 against 0.5-0.6; its memory fields were identical. The test
says so itself on stderr ("idle halves ... are over 25% apart"), so that warning disqualifies a run
from a speed claim.

## After the hub (story 6, 2026-12-14)

`tabrail-perf-test 5 75` on story 6's branch, three runs, exit 0, nothing on stderr, load at start 1.0 to 4.0:
`ctl=1` (75 before), `pss` 51.6 / 51.6 / 51.6 (78.6 before). Per command at 75 tabs: sidebars 24.3
(0.324 each), their named `sleep` children for resurrect 8.4, slots 16.6, hub 1.6, its tmux client 0.5,
reader 0.1. A hand measurement on a server nobody had switched through gave 41.0, with the sidebars at
13.9 (0.185 each): a sidebar shown once costs 0.14 MiB more, cause not measured.

The wake-ups were not why a switch is slow. 75-tab switch median 33 / 41 / 30 ms against 9 / 10 / 8 at 5
tabs (3.7×; 30 to 41 ms before the hub too), `switch@hooks` 26 / 36 / 21, hook 10.8 / 16.7 / 11.0 ms
(median 11.0). Candidates for where the time goes, unmeasured: the shown sidebar's `list-panes -s` per
frame, and `frame.rs` writing every menu file before it returns the frame (story 8).
