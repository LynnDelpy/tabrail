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

**Approach:** `~/Dev/vmConfig/tabrail-backup/source`, the script `@tabrail_backup` points at: it reads the state of each backup from the origin Lynn chooses, without the Grafana login, and prints the line format of `backup-layout.md`. **Not ready for dev:** the origin is decided (below), but the queries and the Prometheus service in each environment are not known; this story is written when she has listed them.

## Decided, and what is still open

- Origin (Lynn, 2026-12-23): the Prometheus behind each Grafana, asked with PromQL through her existing Teleport kube login (`kubectl` with her contexts for the prod and the test cluster: the API server's service proxy or a port-forward), never through Grafana. Three kinds, each in both environments: Solr backup status, CloudNativePG backup status, K8up PVC backup status. 26 hours (`maxage`) is when a last success counts as `late`: a config key, default 26.
- Rows: one summary row per environment and kind (six): state the worst of its items (`failed`, else `late`, else `ok`), `since` the oldest last success among them, `ref` the item count; then one row per `failed` or `late` item, so a problem is named; `ok` items only in the title's counts.
- Open: which Prometheus service answers in each environment (namespace, service, port), and the queries the three boards run (which series says last success and last failure per item, with which labels). She lists them from the cluster; the real contexts, namespaces, services and labels go into her `~/.config/tabrail/backup`, the repo and its stubs use synthetic ones (`ns-a`, `cluster-a`, `prom.example`).

## Boundaries & Constraints (fixed now, the rest follows the answer)

- vmConfig only (`tabrail-backup/`, `lde/` branch, PR, `gh pr merge --merge`, end on main, her `tabrail-groups.conf` never touched); files under 100 lines; tests with stubs first on PATH (a stub `curl` or a stub of the tool) and canned answers, as `tabrail-git/` and `tabrail-ci/` do; the repo's `tmux.conf` gets `set -g @tabrail_backup "$HOME/Dev/vmConfig/tabrail-backup/source"` (and `@tabrail_backup_every` only if she wants another value) in a PR of its own, merged after story 1 is live on her checkout.
- The script never opens a Teleport connection or a tunnel (that is hers), makes no call a closed tunnel could not answer within the limit, exits non-zero with a message on stderr when the origin is unreachable (the panel shows `stale`), and exits 0 with no lines when nothing is configured. No secret in an argument, the environment or an output; no real host, board or tunnel name in a file.
- Nobody contacts a real backend, backup host or Grafana in a build or a test; Lynn runs the real source once and says what she saw.
