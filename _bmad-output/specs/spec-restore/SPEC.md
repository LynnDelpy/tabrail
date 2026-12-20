---
id: SPEC-restore
companions:
  - ../../../README.md
  - ../../../AGENTS.md
sources: []
---

> **Canonical contract.** This SPEC and the files in `companions:` are the complete, preservation-validated contract for what to build, test, and validate. Source documents listed in frontmatter are for traceability — consult them only if you need narrative rationale or prose color this contract intentionally omits.

# Restore: saved tabs come back after a reboot

## Why

GitHub issue #96. After a reboot at home the 21 saved tabs did not come back: tmux-continuum skipped its automatic restore, the new server came up with one tab, and the next autosave replaced `last` with that small state. Continuum restores only when it finds no other tmux process: it counts the user's processes whose command starts with `tmux`, minus the server, and skips when more than one is left. The hub's control client (`tmux -C attach-session ...`, one per session) is such a process, so with the user's own attach client the count is 2. Found on the way: `tabrail --version` (any unknown argument) fell through to sidebar mode and marked the work pane `@sidebar`, so the next `tabrail-tmux restart` respawned that pane as a sidebar and killed its shell. And after a restore every Claude tab of one folder resumes the same conversation.

## Capabilities

- **CAP-1**
  - **intent:** Continuum's restore decision after a reboot is not changed by tabrail's own processes.
  - **success:** With a hub running, `ps -u $UID -o "command pid" | grep "^tmux" | grep -v "^tmux source"` (continuum's `all_tmux_processes`) lists no line of tabrail's, and continuum's `number_tmux_processes_except_current_server` is not above 1 on a server with one attached client; the hub still works (its client is found by `pgrep -f attach-session`, the sidebars get notifications, the hub test passes).
- **CAP-2**
  - **intent:** Nothing typed in a work pane can turn it into a sidebar.
  - **success:** `tabrail --version`, `--help` and `--nonsense` run in a throwaway server's work pane print a line, exit (0 for the first two, 2 for the third) and leave `@sidebar` unset on the pane; `tabrail` typed bare into a work pane whose window already has a sidebar exits 2 without setting it; the sidebars `tabrail-tmux ensure` and `restart` start, a restored sidebar and a sidebar respawned in its own pane still work.
- **CAP-3**
  - **intent:** A restored Claude tab resumes the conversation it had when the save was made.
  - **success:** On a throwaway server with two Claude panes in one folder (stub `claude` and fake session records, each with its own `sessionId`), save, kill the server, restore: each pane runs `claude --resume ITS_ID`; a Claude pane with no record runs `claude --continue`; the file the save writes names panes as resurrect does (`SESSION:WINDOW.PANE`).

## Constraints

- CAP-1 is the hub's `Command::new("tmux")` in `src/hub.rs:34` under another `arg0` (std `CommandExt::arg0`): the process is still tmux (`comm`), only its command line starts with something else. Anything in the repo that finds the client by its command line goes by `-f attach-session` (`test/tabrail-hub-test:36`), never by a `^tmux` prefix; check `grep -rn 'tmux -C\|attach-session\|ignore-size' test tabrail-*` once. Not shipped: a `tabrail-start` script (Lynn's home wrapper stays outside the repo; a second restore path would race continuum's).
- CAP-2 changes `src/main.rs` only for the argument check (it runs before anything touches tmux or the terminal); a window's sidebar is found the way the rest of tabrail finds it (pane option `@sidebar`). A restored sidebar is the foreground job of a shell that resurrect typed into (`send-keys`), so its `pane_start_command` is empty like a work pane's: the rule cannot be "started by tabrail". `tabrail-tmux ensure` waits for a restore to finish, so a restored sidebar is never the second one.
- CAP-3: `tabrail-claude-keep save` is called from the post-save hook next to `tabrail-groups-keep save` (`tabrail-resurrect.tmux`, keep the "a hook set by hand is left alone" rule), the file lives where `tabrail-groups-keep`'s does, written atomically; `tabrail-claude-keep load` (resurrect's `pre-restore-pane-processes` hook: every pane exists, the indices are exact, nothing is typed yet) sets the pane option `@resume_claude ID` per line of the file, because a sidebar that `tabrail-tmux ensure` splits in later shifts the pane indices before a slow shell reads its typed line; `tabrail-claude-resume CMD...` is what the restore types: it reads its own pane's option (once) and execs `CMD... --resume ID` when that conversation's transcript (`$CLAUDE_CONFIG_DIR/projects/*/ID.jsonl`, existence only) is still there, else `CMD... --continue`; nothing of it stays between the pane's shell and Claude (Claude's Ctrl+Z is a self-suspend, tmux's `pane_current_command` must stay `claude`, and the next save records `claude --resume ID`, which the entry already matches). vmConfig's `@resurrect-processes` entry for `claude` types `withproxy HELPER claude` (`withproxy` is a zsh function, so it goes first and the helper runs under it; `~/Dev/vmConfig/tmux.conf:91`), in its own `lde/` branch and PR, merged only once the helper is on her `~/Dev/tabrail` checkout, her `tabrail-groups.conf` untouched. Only interactive Claudes (the record's `kind`) count; the reader bar's `claude -p` is not a tab's conversation.
- Files under 100 lines; README (a "restore after a reboot" paragraph: why continuum skips, the hub's client name, `exit-empty` and `tmux start-server`: a server with no session exits at once, so a wrapper that starts the server first and waits for the restore waits for nothing), AGENTS.md (the pitfall: continuum counts `^tmux`; the new files) and a CHANGELOG line with a `Check:` bullet. The repo is public: synthetic names only.

## Non-goals

- Changing tmux-resurrect or tmux-continuum. The empty-title shift in resurrect's `dump_panes` (a pane with an empty title shifts its fields; upstream: `#{?pane_title,#{pane_title},-}` in `pane_format`; issue text in `upstream-resurrect-title.md`, posting it is Lynn's). A start script. Repairing a pane already wrongly marked `@sidebar` (`tmux set -pu -t %N @sidebar \; respawn-pane -k -t %N -c DIR '/usr/bin/zsh -l'`). Restoring Claude's state beyond the conversation (its permission mode, a half-typed prompt).

## Success signal

On a throwaway server: a hub runs, continuum's own count reads 1 with one attached client; `tabrail --version` in a work pane leaves it a work pane through a `tabrail-tmux restart`; two Claude tabs in one folder come back from a save with their own two conversations. On her machine, after the next reboot with `@continuum-restore on` and no wrapper, the tabs are back.

## Assumptions

- The pane name `SESSION:WINDOW.PANE` is the same at restore as at save (resurrect assumes it too). A Claude whose record is missing at save time (it exited, or never wrote one) gets `--continue`, today's behaviour.

## Open Questions

1. Continuum's check may change upstream; the test copies its pipeline and, where the plugin is installed, also calls its own helper.
2. If a stale `sessionId` points to a conversation Claude no longer has (`cleanupPeriodDays`), `claude --resume` fails: the helper looks for the transcript file and falls back to `--continue` when it is gone (decided at the build of story 3: a helper that stays Claude's parent to read the exit status breaks Claude's own Ctrl+Z, a self-targeted SIGTSTP, and tmux's `pane_current_command`). The assumption is Claude's path `projects/*/ID.jsonl`; if Claude moves it every id reads as gone and the tabs get `--continue`, today's behaviour. `--resume ID` and `--continue` were confirmed with the real `claude --help`.
