---
title: 'The default backup source in vmConfig'
type: 'feature'
created: '2026-12-23'
status: 'done'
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
- [x] `tabrail-backup/source` and its lib and `.jq` files, the canned answers, `tabrail-backup/source-test`.
- [x] README and CHANGELOG lines in this repo with the `Check:` bullet. (`tmux.conf` in its own PR after story 1 is live: not opened, it waits for her word that story 1 is live.)

**Acceptance Criteria:**
- Given the stub answers of the matrix, then the output is the rows and counts above in the panel's order, every line with at least six fields and a valid state, and with story 1's fake source's shape.
- Given one call failing, all failing, nothing configured or a hung stub, then the exits and outputs of the matrix.
- Given the slow stub, then the run takes about one call's time.
- Given every file, then none is over 100 lines and none names a real host, context, namespace or collection.

## Verification

**Commands:**
- `tabrail-backup/source-test`, `tabrail-ci/source-test`, `tabrail-git/source-test` (nothing else of vmConfig changes) -- expected: no FAIL. Lynn runs the real source once (`~/Dev/vmConfig/tabrail-backup/source | column -t -s $'\t'`) and says what she saw; nobody else contacts a cluster.

## Implementation Notes

- **The change (vmConfig PR #74 at 14160db, not merged: it waits for the spec chat's review, base ba0aa98; this repo's baseline 124dc04):** `tabrail-backup/source` (the script: config, calls, the failure rules), `source-lib` (config reading and `call`: the nine queries in one table, the failed-Job metric in one variable), `backup.jq` (shared defs), `cnpg.jq`, `k8up.jq`, `solr.jq` (each turns its answers into items), `report.jq` (state order, maxage, the rows and the counts), `kubectl-stub`, `source-canned`, `source-test` and `source-test-more` (the test, one file split in two for the 100 lines; the first ends by sourcing the second). Here: README and CHANGELOG (the default source, its config, the limits, a `Check:` bullet). Nothing of the source is in this repo.
- **The calls:** nine queries per environment (the spec's eight series and one more, `kube_job_status_start_time` on the same join: a failed Job's start), all started at once, each `timeout -k 2 90 kubectl --context CTX --request-timeout=20s get --raw .../proxy/api/v1/query?query=ENCODED < /dev/null`; the 90 s is under the panel's 200 s (two thirds of 300) and, all calls starting together, also the whole run's. The URL is built from the config only (a value that does not fit its pattern is ignored; a name or context never starts with a dash), the query is one `@uri` argument, kubectl's own words stay in a temp file that only decides the one line of ours on stderr (`tsh login expired?`, `no answer`, `kubectl does not know the context of NAME`), the Teleport proxy host never gets printed. `kubectl 1.34` prints `error: context "X" does not exist` for an unknown context (tried against an empty temp kubeconfig, no cluster); the match also takes `not found` (older clients).
- **Read the spec one way:** (1) a kind fails as a whole: one of its calls failing gives its summary row `failed`, `no answer`, never a green kind built from half its answers. (2) K8up's failure series carry no path (a Job: `job_name`, `namespace`; restic errors: `pvc`, `namespace`): a failed Job marks the paths of its namespace failed if its start is newer than their last snapshot (a Job K8up keeps after a newer snapshot, or one that retried and then worked, marks nothing: the CloudNativePG rule, `failed > success`); restic errors mark every path of the namespace; a namespace with failures and no snapshot is an item named for the namespace. `kube_job_status_failed` is kept as the spec says, but the rule that a Job marks a path only if its start is newer than the path's last snapshot is a deliberate step away from the literal text (decided with the spec chat: the state is the latest outcome, as CloudNativePG's `failed > success`, and the case it hides, a Job that wrote its snapshot and then failed another way, is partly covered by the restic errors series; dropping it is one line in `k8up.jq` (`why`) plus one test case). The metric counts failed pods; `kube_job_failed{condition="true"}` is the stricter alternative once it is known to be exposed (one variable, `FAILED` in `source-lib`). (3) An item's `since` is never 0 (the age would read as 56 years): its last success, else the failure's start (CloudNativePG's failed epoch, a K8up Job's start), else the time of the query; a `no answer` row has the time of the query (its age is always 0s). They sort last in their state. (4) Note words: `last backup failed`, `backup job NAME failed`, `restic errors on PVC`, and `no success for N h` or `no success yet` on any late item (a failed one too); a late item that is in progress is late. (5) `since` of a summary: the oldest success among items that have one, else the oldest shown time.
- **Beyond the matrix:** not one series in any environment exits 1 (`no series at all`): an empty answer would make the panel drop its rows, and a dead exporter or the wrong Prometheus must not read as no backups; an account with no backups at all reads stale for ever, by design; a missing `prometheus=` line exits 1; a missing `kubectl` or `jq` 127. A TERM (the panel ends a run with a TERM to the run's process group and a KILL a second later) is passed on to each call's `timeout`, which leads a process group of its own and is not reached by it: `call` keeps its pid in a file while it runs and `stop` signals that group. `maxage=` counts wherever it stands in the file (per-kind lines override it). An answer is a failure unless its `status` is `success` and its `resultType` `vector`.
- **Limits:** the counts are of items, so a kind with no answer adds nothing and the title can read `20 ok` beside a failed row; a kind of which one environment has no series at all has no row (the spec's rule: a dead exporter shows as a missing row, not a failure, unless every environment is empty); the labels of the failure series are as the docs describe (`k8up_snapshot_timestamp_seconds` with `namespace` and `path` is the spec's word: its labels were not found in the docs); `kube_job_labels` needs kube-state-metrics' `--metric-labels-allowlist` to name `k8up.io/type`, or no Job is ever seen failed; `clean` strips control characters only (the K8up path label is the one tenant-set text); the panel runs a source with stderr to null, so the reason for a stale panel is seen by running the source by hand. `source-test`'s time limits (2 s calls under 3.5 s, a hang killed at 3 s under 7 s) can fail on a very loaded machine.
- **Verification:** `tabrail-backup/source-test` 35 checks no FAIL (stub kubectl first on PATH, and refusing stubs for tsh, curl, ssh, nc and wget that log what runs: none did), `tabrail-ci/source-test` 24 and `tabrail-git/source-test` 25 no FAIL, her groups hash `d42e44bd9c47` unchanged around each, no file of `tabrail-backup/` over 100 lines (the test checks it too), `shellcheck -x` on `source`, `source-lib` and `kubectl-stub`: only SC2015 (`A && B || C` meant as written), SC2034 and SC2154 (variables the sourced lib sets and the main script reads) and SC1091 (a sourced file it was not told to follow). A scrub of every added line (both repos, the PR texts) for her real context, cluster and host names (taken from `kubectl config view`, a local read with the secrets redacted, never printed) and for the usual words: none. Not run: the real source against a real cluster (she runs it once), the stub-less `kubectl` and the Teleport login, and mutation runs: not done (the one attempt was stopped by the safety check on a scratch `rm`, and not retried another way). The TERM check was written first and failed on the first version of the handling (18 stub processes left), which is the one evidence of that kind.

## Review Triage Log

Three read-only reviewers (blind, edge-case, verification-gap), one round, on the files of `tabrail-backup/` and the docs diff.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| a failed K8up Job stays failed for its namespace after a newer snapshot or a retry that worked (blind, edge: medium) | medium | patch | a Job marks a path only if its start is newer than the path's snapshot; two checks (ns-a marked, ns-b not) |
| the calls' `timeout` processes live on when the panel ends a run (blind: medium) | medium | patch | a TERM, INT and HUP trap signals each call's process group from its pid file (a first version that signalled the shell's children left all 18 stub processes: the check, written as the panel kills, caught it); a check kills a hung run's group as the panel does and finds no child |
| every query answered with no series: empty output, exit 0, the panel drops its rows (blind, edge: medium) | medium | patch | exit 1 `no series at all`; a check |
| `maxage=` after `maxage.KIND=` reset the kinds (edge, blind: medium) | medium | patch | resolved after the file is read; the check puts it last |
| the answer file `ENV.k8up.err` matched the `*.err` globs of kubectl's stderr (edge, blind: low) | low | patch | stderr files are `.stderr` |
| unknown context message of older clients (gap: low) | low | patch | the match takes `not found` as well; `does not exist` verified on kubectl 1.34 |
| epochs of 1e12 or more printed as `1e+17`, a `matrix` answer read as zeros (edge, blind: low) | low | patch | such values are none (late, no success yet); a `vector` result type is required; a check |
| context names with `_`, `+`, `=`, `~`, a BOM (edge: low-medium) | low | patch | accepted; a check for `_` and `+` |
| a label with trailing blanks made two items of one path (edge: low) | low | patch | labels are cleaned and trimmed before the items are grouped |
| a jq failure in the report exited with jq's code and partial output (blind: low) | low | patch | `report failed`, exit 1, no output |
| CloudNativePG failure older than or as old as the last success was never tried; absent series; one of nine calls failing for each of the nine; a whole environment failing; counts; columns and notes; mixed states; default 26 at 25 and 27 hours; `maxage.cnpg`; a hung single call; the default config path (gap: medium) | medium | patch | each is a check now (35 in all) |
| the query as one encoded argument and the address from config only were not pinned (gap: medium) | medium | patch | six words per call and a URL of unreserved characters; a second address reaches the stub's second path |
| no check that tsh, curl, ssh were never called or that no secret shows (gap: medium) | medium | patch | refusing, logging stubs on PATH; a grep of every call, output and error; an allowlist of synthetic names and no host-like text; a size check of every file |
| the slow check's 5 s bound allowed two rounds (gap: low) | low | patch | under 3.5 s |
| the Check bullet `echo $?` read the pipe's status; the README left out jq, the exits and the limit knob (gap: low) | low | patch | reworded; README says them |
| the age of an item with no success is never 0, so it sorts last in its state (edge: low-medium) | low | document | the peer's rule against a 56-year age; README and notes |
| a `no answer` kind adds no count and the title can read healthy (blind, edge: low) | low | document | the spec says counts are items; README and notes |
| `clean` strips control characters only, `#(` and quotes pass (blind: low) | low | document | the panel treats names as data; the K8up path label is the one outside text |
| the source's limit is 90 s against a panel kill at two thirds of its interval; stderr is never shown by the panel (edge, blind: low) | low | document | README: keep the interval over 135 s, run the source by hand |
| a kind with no series gives no row (blind: medium) | medium | reject | the frozen rule; only all-empty is a failure now |
| the start-time rule and the exit 1 on no series at all go beyond the frozen text (advisor) | medium | decided | put to the spec chat, which kept both |
| the bounds of the time checks fail on a loaded host (blind: low) | low | document | notes |
