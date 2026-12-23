---
title: 'The default backup source in vmConfig'
type: 'feature'
created: '2026-12-23'
status: 'draft'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-backup-panel/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-backup-panel/backup-layout.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/stories/11-git-source.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** The panel of story 1 shows what its command prints; Lynn's backups are known to Grafana's boards and to the backup tools, and nothing prints them in the panel's format yet (SPEC CAP-2, GitHub issue #114).

**Approach:** `~/Dev/vmConfig/tabrail-backup/source`, the script `@tabrail_backup` points at: it reads the state of each backup from the origin Lynn chooses, without the Grafana login, and prints the line format of `backup-layout.md`. **Not ready for dev:** the origin is open (SPEC open question 1); this story is written when she has answered.

## Open until she answers

- Origin A, the metrics backend behind the boards, reached through the Teleport tunnel she opens: what must be known is the query (which series says last success, last run, result per backup), how the script reaches the backend (address, credential through `~/.netrc` or a config file under `~/.config/tabrail/`), and what answers when the tunnel is closed.
- Origin B, the backup tools themselves: which command lists each backup's last run and result, where it runs (this machine, or a host she reaches through Teleport) and with what credential.
- Either: which states `late` means (a run older than what schedule), and the two backups' names and schedules (synthetic names go into the repo, the real ones stay in her config file).

## Boundaries & Constraints (fixed now, the rest follows the answer)

- vmConfig only (`tabrail-backup/`, `lde/` branch, PR, `gh pr merge --merge`, end on main, her `tabrail-groups.conf` never touched); files under 100 lines; tests with stubs first on PATH (a stub `curl` or a stub of the tool) and canned answers, as `tabrail-git/` and `tabrail-ci/` do; the repo's `tmux.conf` gets `set -g @tabrail_backup "$HOME/Dev/vmConfig/tabrail-backup/source"` (and `@tabrail_backup_every` only if she wants another value) in a PR of its own, merged after story 1 is live on her checkout.
- The script never opens a Teleport connection or a tunnel (that is hers), makes no call a closed tunnel could not answer within the limit, exits non-zero with a message on stderr when the origin is unreachable (the panel shows `stale`), and exits 0 with no lines when nothing is configured. No secret in an argument, the environment or an output; no real host, board or tunnel name in a file.
- Nobody contacts a real backend, backup host or Grafana in a build or a test; Lynn runs the real source once and says what she saw.
