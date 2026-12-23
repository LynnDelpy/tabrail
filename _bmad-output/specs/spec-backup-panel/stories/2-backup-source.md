---
title: 'The default backup source in vmConfig'
type: 'feature'
created: '2026-12-23'
status: 'in-review'
baseline_commit: '124dc04'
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

**Problem:** The panel of story 1 shows what its command prints; the state of Lynn's backups is in the Prometheus of her prod and test clusters (what the Grafana boards draw), and nothing prints it in the panel's format yet (SPEC CAP-2, GitHub issue #114).

**Approach:** `~/Dev/vmConfig/tabrail-backup/source`, the script `@tabrail_backup` points at: it asks each environment's Prometheus for the three kinds of backup (CloudNativePG, K8up, Solr) through her Teleport kube login, with `kubectl get --raw` on the API server's service proxy, and prints the line format of `backup-layout.md`: one summary row per environment and kind, one row per failed or late item, and the counts.

## Boundaries & Constraints

**Always:**
- vmConfig only (`tabrail-backup/`, `lde/` branch, PR, `gh pr merge --merge`, end on main, her `tabrail-groups.conf` never touched); files under 100 lines (split by job: `source`, a lib for the config and the calls, one `.jq` per kind, as `tabrail-ci/` does); tests with a stub `kubectl` first on PATH that answers canned Prometheus JSON by the query it is given (`tabrail-ci/jenkins-stub` and `-canned` are the precedent), run by one test file.
- **Config** `~/.config/tabrail/backup` (`TABRAIL_BACKUP_CONFIG` moves it for a test), `key=value` lines, no secret: `env=NAME CONTEXT` (one per environment: a name for the rows, her kube context), `prometheus=NAMESPACE/SERVICE:PORT` (the Prometheus service, the same in both), `maxage=26` (hours: the boards' default) and `maxage.cnpg`, `maxage.k8up`, `maxage.solr` overriding it per kind. No `env` line or no file: no output, exit 3 (silent: the panel keeps its own message for an unset command; a source with nothing configured prints nothing, as `tabrail-ci/jenkins` does).
- **The calls**, per environment, all in parallel, each `kubectl --context CONTEXT --request-timeout=20s get --raw /api/v1/namespaces/NS/services/SVC:PORT/proxy/api/v1/query?query=ENCODED` (a call over Teleport takes about 7 s, so never one after the other; the whole run stays under two thirds of `@tabrail_backup_every`, 200 s, and kills what is left at that limit). The URL is built from the config only, the query URL-encoded as one argument, nothing through a shell string. Read only: `get --raw` of `/query` and nothing else.
- **The series** (public metric names; labels here synthetic): CloudNativePG, an item per cluster: `max by (namespace, job) (barman_cloud_cloudnative_pg_io_last_available_backup_timestamp)` is the last success (`job` is `NAMESPACE/CLUSTER`), `…_last_failed_backup_timestamp` a failure when its epoch is greater than the success's. K8up, an item per `(namespace, path)`: `max by (namespace, path) (k8up_snapshot_timestamp_seconds)` is the last snapshot; a failed backup is a failed Job that K8up labelled as a backup (kube-state-metrics: `kube_job_status_failed` joined with `kube_job_labels{label_k8up_io_type="backup"}`, per `job_name` and `namespace`) or `k8up_backup_restic_last_errors > 0`. Solr, an item per `(namespace, collection)`: `max by (namespace, collection) (solr_backup_collection_finish_timestamp_seconds)` is the last finish, `solr_backup_collection_successful == 0` a failure, `solr_backup_collection_in_progress == 1` a run in progress.
- **Rows:** per environment and kind a summary row: id `ENV-KIND`, name `ENV KIND`, ref `N clusters|paths|collections`, state the worst of its items (`failed`, else `late`, a run older than the kind's maxage, else `running` if one is in progress, else `ok`), `since` the oldest last success among its items, the note `2 failed, 1 late` (what is not ok); then one row per `failed` or `late` item (id `ENV-KIND-NAME`, name the item, ref its kind and environment, `since` its own last success or 0 when it has none, the note why); `ok` items only in the counts. `stat` lines `failed`, `late`, `ok`, `running` (items, not rows), zero counts left out. A kind whose series are all absent (no series, not an error) gives no row; a call that fails gives its kind a summary row `failed` with the note `no answer` and no item rows.
- **Failure:** every call failed, or the config has an `env` the context of which `kubectl` does not know: exit 1 with one line on stderr (`tsh login expired?` when `kubectl` says unauthorized or asks for a login), no stdout, so the panel shows `stale` and keeps its rows. A part that answers while another does not: the answered rows, the other kind's `no answer` row, exit 0.
- The repo is public: no real context, host, namespace, service or collection name in a file (`ns-a`, `cluster-a`, `coll-a`, `ctx-prod`, `prom.example`); the real ones are in her config. No secret anywhere; the script never runs `tsh`, never opens a connection, never writes anything but its own temp folder.
- vmConfig's `tmux.conf` gets `set -g @tabrail_backup "$HOME/Dev/vmConfig/tabrail-backup/source"` in a PR of its own, merged after story 1 is live on her checkout (pull, build, `tabrail-tmux restart`), and a line in the vmConfig README or the script's header says the config file's keys. The tabrail repo gets only README and CHANGELOG lines (the default source and its config file, with synthetic names) and a `Check:` bullet.

**Never:** a call to Grafana, a backup host or any Teleport or company service from a build or a test (the stub only); a write call to a cluster (`apply`, `delete`, `exec`, a POST); a credential in an argument or an output.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| All fine | stub answers: 2 clusters ok, 5 paths ok, 3 collections ok, both environments | six summary rows `ok`, counts `ok` only, no item rows | N/A |
| Problems | a cluster whose failure epoch is newer than its success, a path 40 h old, a collection with `successful == 0` | those three as item rows (`failed`, `late`, `failed`) under their kinds' summary rows, the summaries `failed` or `late`, counts | N/A |
| Weekly Solr | `maxage.solr=192`, finish 100 h ago | `ok`; at the default 26 it is `late` | N/A |
| Running | a Solr collection in progress, nothing worse | its summary `running` | N/A |
| One call fails | the K8up call of one environment returns an error | that kind `failed` with `no answer`, the others as usual, exit 0 | N/A |
| All fail | stub `kubectl` exits 1 saying unauthorized | no stdout, stderr names the login, exit 1 | N/A |
| Nothing configured | no config file | no output, exit 3 | N/A |
| Slow | stub sleeps 7 s per call | the run takes about 7 s, not 7 s times the calls | N/A |
| Hung | stub never answers | killed at the limit, exit 1 | N/A |

</frozen-after-approval>

## Code Map

- Templates in `~/Dev/vmConfig/tabrail-ci/`: `jenkins` (the config file, `jget`, the exit codes 3 and 1, calls in parallel with a time limit), `jenkins-lib`, `jenkins-stub` and `-canned` (the stub on PATH and its canned answers), `jenkins-test`, `source-test`; and `tabrail-git/` (the line format, its test). The panel's line format and its parser are story 1 (`src/backup/parse.rs`): the test pipes the script's output through the same rules by hand (six or more tab-separated fields, a state in the set, a number for `since`).

## Tasks & Acceptance

**Execution:**
- [ ] `tabrail-backup/source` and its lib and `.jq` files, the canned answers, `tabrail-backup/source-test`.
- [ ] `tmux.conf` in its own PR after story 1 is live; README and CHANGELOG lines in this repo with the `Check:` bullet.

**Acceptance Criteria:**
- Given the stub answers of the matrix, then the output is the rows and counts above in the panel's order, every line with at least six fields and a valid state, and with story 1's fake source's shape.
- Given one call failing, all failing, nothing configured or a hung stub, then the exits and outputs of the matrix.
- Given the slow stub, then the run takes about one call's time.
- Given every file, then none is over 100 lines and none names a real host, context, namespace or collection.

## Verification

**Commands:**
- `tabrail-backup/source-test`, `tabrail-ci/source-test`, `tabrail-git/source-test` (nothing else of vmConfig changes) -- expected: no FAIL. Lynn runs the real source once (`~/Dev/vmConfig/tabrail-backup/source | column -t -s $'\t'`) and says what she saw; nobody else contacts a cluster.
