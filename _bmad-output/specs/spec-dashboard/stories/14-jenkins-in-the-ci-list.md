---
title: 'Jenkins in the CI list'
type: 'feature'
created: '2026-12-18'
status: 'done'
baseline_commit: 'e80885b1841b29f301bf1cb98b00d26c98d4fd6e'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/stories/13-ci-restart-and-stop.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** Lynn's Jenkins builds are not in the CI panel, and she wants to see them, open them, restart, stop and read their log from the page (SPEC CAP-14).

**Approach:** Only `~/Dev/vmConfig` changes: the CI source prints Jenkins builds in the CI line format after the GitHub lines, and the control command `tabrail-ci/ctl` (story 13) gets a Jenkins side for `detail`, `log`, `rerun` and `cancel`. tabrail itself is unchanged. Nobody here can reach her Jenkins: everything is built against Jenkins' documented JSON and text with a stub `curl`, and Lynn checks the real one.

## Boundaries & Constraints

**Always:**
- **Config and credential.** The Jenkins address and the views live in `~/.config/tabrail/jenkins` (Lynn writes it: `url=https://HOST` and optional `view=NAME` lines; missing file or `url`: the Jenkins part is skipped, silently, GitHub unaffected). The credential is an API token of her own in `~/.netrc` (`machine HOST login USER password TOKEN`, mode 600), carried by `curl --netrc`: never in a file of the repo, an argument, an environment variable shown by `ps`, a log or the output. `~/.netrc` does not exist yet and she has no API token for it (the Jenkins MCP of Claude uses another credential): the Check line says how to make one (Jenkins, her user, Configure, API Token). The real host never appears in vmConfig, tabrail or any test: synthetic `jenkins.example`, `job-a`, `team/app`.
- **Source** (`tabrail-ci/source` calls a new `tabrail-ci/jenkins` in parallel with the GitHub part; each part's failure costs only its rows; the whole exits non-zero only when every part failed; the panel's refresh stays `@tabrail_ci_every`, 30 s, so keep to at most 3 + one call per `view=` per refresh, each under a 5 s timeout, `curl --max-time`, with `tree=` filters, never whole documents):
  - running: `GET /computer/api/json?tree=computer[executors[currentExecutable[url,fullDisplayName,timestamp]],oneOffExecutors[currentExecutable[url,fullDisplayName,timestamp]]]` (pipeline builds run on the controller's one-off executors);
  - queued: `GET /queue/api/json?tree=items[id,inQueueSince,why,task[name,url]]`;
  - finished within 15 minutes: for each `view=` (none: the top level) `GET /view/NAME/api/json?tree=jobs[name,url,lastCompletedBuild[url,number,result,timestamp,duration],jobs[name,url,lastCompletedBuild[url,number,result,timestamp,duration]]]` (folders and multibranch jobs go two levels deep), those whose `timestamp + duration` is under 15 minutes old;
  - mapped to the CI line format of `ci/parse.rs` (`id, name, ref, stage, start, state, url`): id the build URL, name the job's full name without the branch, ref the branch of a multibranch job or `#NUMBER`, stage the current stage of a running build from `BUILD/wfapi/describe` (at most 10 running builds, 1 call each, empty when the call fails), start `timestamp/1000`, state `running`, `queued`, `passed` (SUCCESS), `failed` (FAILURE, UNSTABLE) or `cancelled` (ABORTED, NOT_BUILT), url the build's (a queued item: its task's); duplicates by id dropped; control characters stripped.
- **Control** (the `ctl` dispatch by URL: the GitHub pattern of story 13, else a URL under the configured `url=` is Jenkins, else `unknown run URL`, exit 2). Every request carries the `--netrc` credential and, for a POST, a crumb: `GET /crumbIssuer/api/json` with a cookie jar (a temp file, removed), the crumb field and header taken from its answer; a 401 prints `Jenkins: token refused (~/.netrc)`, a 403 `Jenkins: no permission`, other failures the status:
  - `detail BUILDURL`: `BUILDURL/wfapi/describe` to one `name<TAB>state<TAB>seconds` line per stage (SUCCESS `passed`, IN_PROGRESS `running`, FAILED/UNSTABLE `failed`, ABORTED `cancelled`, NOT_EXECUTED/PAUSED_PENDING_INPUT `queued`; `durationMillis/1000`); a build with no pipeline stages prints one line for the build itself;
  - `log BUILDURL`: the last 200 lines of the log through `BUILDURL/logText/progressiveText?start=OFFSET` with the offset from the size header (`X-Text-Size`) so a huge log is not downloaded;
  - `rerun BUILDURL`: a crumbed POST of `JOBURL/build` for a build with no parameters, `JOBURL/buildWithParameters` with the build's own values (`BUILDURL/api/json?tree=actions[parameters[name,value]]`) when it had some; a build with a parameter whose value the API masks (password, credentials) is not rerun: `needs parameters: start it in Jenkins`; prints `queued JOBNAME`;
  - `stop BUILDURL` for `cancel`: a crumbed POST of `BUILDURL/stop`; prints `stopped JOBNAME #N`.
- URLs are validated (`^https://`, the configured host only, no control character, no space, no leading dash) and go to `curl` as one argument each, never through a shell string.
- Tests (`tabrail-ci/jenkins-test` beside the script, in vmConfig): a stub `curl` first on PATH that answers by URL from canned files (all synthetic: a controller with two running builds, one queued item, a multibranch job with a finished and a failed build, folders two deep, an aborted one, a parameterised build with a masked value), logs its arguments and refuses a request with no `--netrc`: the source's exact lines, the 15-minute edge, a part that fails (GitHub rows alone, exit 0), every verb's calls and output, the crumb first and the same cookie jar on the POST, a 401 and a 403, a masked parameter, a hostile URL refused, and no token anywhere in the output. Never the real `curl` against a real host.
- vmConfig is her live config: branch `lde/tabrail-jenkins`, commit, push, `gh pr create`, `gh pr merge --merge`, `git switch main && git pull --ff-only`, end on main; her uncommitted `tabrail-groups.conf` untouched. tabrail: `CHANGELOG.md` go-live and `Check:` lines, README's CI source paragraph (no real name).
- Files under 100 lines (split the jq filters into files as `tabrail-ci/runs.jq` does).

**Never:** a call to the real Jenkins or any company service by the builder, a test or me; a token or the host in the repository; whole `api/json` documents; a build with other parameters or a new job; a change in `tabrail` itself; touching `tabrail-ci/source`'s GitHub part beyond calling the new part.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| No config | no `~/.config/tabrail/jenkins` | the source prints GitHub rows only | N/A |
| Both | stub: 2 running, 1 queued, 3 finished (one 20 min old) | Jenkins lines after GitHub's: 2 running, 1 queued, 2 finished; the old one dropped | N/A |
| Jenkins down | stub `curl` fails | GitHub rows alone, exit 0 | all parts failed: exit 1 |
| Detail | `detail BUILDURL` | one line per stage, state words as the contract's | no stages: one line for the build |
| Log | `log BUILDURL` on a 5 MB log | the last 200 lines, only the tail downloaded | N/A |
| Rerun | `rerun` on a plain build / a parameterised one / a masked one | `queued JOB` after a crumbed POST / with its values / `needs parameters` | 403: `Jenkins: no permission` |
| Stop | `cancel BUILDURL` | `stopped JOB #N` | 401: `Jenkins: token refused (~/.netrc)` |
| Hostile | a URL with a newline, another host, a leading dash | refused: `unknown run URL`, exit 2 | N/A |

</frozen-after-approval>

## Code Map

- `~/Dev/vmConfig/tabrail-ci/` -- `source` (33 lines: the repo list, proxy :11-14, up to 8 parallel jobs :29, 8 s timeouts :21), `runs.jq` (12), `source-test` (72: the stub pattern), `seed`; story 13's `ctl`. `tmux.conf:65-66`.
- `src/ci/parse.rs` (:1-2 the line format, :15-18 fields, :24-27 lines but none valid is a failure), `ci/runs.rs` (:19-20 states, the 15-minute KEEP).
- Jenkins' remote API: `/api/json` with `tree=` (any Jenkins serves `/api/` pages, not reachable from here), the public docs at jenkins.io (`doc/book/using/remote-access-api`, the Pipeline `wfapi` of the Pipeline Stage View plugin, the CSRF section) and the plugin pages: read those, never the company's Jenkins.
- Other CLIs exist (Jenking, the official `jenkins-cli.jar`); they were considered and not chosen (Lynn wants Jenkins in the CI list).

## Tasks & Acceptance

**Execution:**
- [x] vmConfig PR #56 (merged): `tabrail-ci/jenkins` (+ jq files), the source's call to it, the `ctl` Jenkins side, `jenkins-test`; story 13's `ctl-test` keeps passing.
- [x] tabrail: `CHANGELOG.md`, README paragraph.

**Acceptance Criteria:**
- Given the stub `curl`, then the source prints the matrix's lines in the CI line format (the panel's parser takes them: feed the output to `tabrail --ci`'s fake path or a unit test of `parse`), GitHub rows survive a Jenkins failure, and no token or real host appears.
- Given each control verb, then the stub saw the documented requests (crumb first, same cookie jar, `--netrc`), and the output is the contract's.
- Given a hostile URL, then nothing is requested.

## Verification

**Commands:**
- `~/Dev/vmConfig/tabrail-ci/jenkins-test`, `ctl-test`, `source-test`, one at a time -- expected: no FAIL; `git -C ~/Dev/vmConfig status` clean but for her `tabrail-groups.conf`.

**Check (for Lynn, in the CHANGELOG):** make an API token (Jenkins, your user, Configure, API Token), add it to `~/.netrc` (`chmod 600`), write `~/.config/tabrail/jenkins` with `url=` and, if your jobs live in views, `view=` lines, then `~/Dev/vmConfig/tabrail-ci/source | head` must show Jenkins rows beside the GitHub ones; if a folder or view is missing, tell me what `curl --netrc -s URL/api/json?tree=jobs[name,url] | head` shows (the real layout is what the stub could not know).

## Implementation Notes

- **Process:** drafted in the scratchpad while the peer's review run of #92 held every test, two read-only reviewers (blind, verification-gap) on the bundle, then rewritten; every test ran after "merged". `~/.config/tabrail/jenkins` and `~/.netrc` do not exist yet: the Jenkins part exits 3 silently and `source` is as it was.
- **vmConfig (PR #56):** `tabrail-ci/jenkins` (the source part; `jenkins-lib` the config and the two request functions; `jenkins.jq`, `jenkins-{run,queue,done,mb}.jq`), `ctl-jenkins` (the control side, run by `ctl` for a URL under the configured address, with the environment as it is: the privoxy proxy is GitHub's and is set after that dispatch), `jenkins-stub` (the stub curl) and `jenkins-canned` (synthetic answers), `jenkins-test` (21) and `jenkins-ctl-test` (30); `source` starts `jenkins` first, in the background, before its proxy block, and its rows come after GitHub's.
- **The exit rule:** Jenkins exits 3 (nothing configured: the whole is GitHub's, as before), 1 (every call failed, an answer that is no JSON being one) or 0; the whole fails only when GitHub's part and Jenkins' both did. A GitHub repo that does not answer while Jenkins does costs that repo's rows for one refresh (the panel takes exit 0 as a whole answer): the spec's rule.
- **Names:** `$mb` (the multibranch projects among the jobs the views list, by `_class`, which the spec's `tree=` gained) decides: a branch of a multibranch project is `app` and `main`, any other job its full name (`team/svc`) and `#N`. Only two levels of the views are listed, so a running build of a project deeper than that is its full path and `#N`.
- **Safety:** a URL Jenkins reports that is not under the configured address (an `http://` one, another host) is neither printed nor asked, so the `~/.netrc` credential goes nowhere else (`jget`, `jreq` and the jq filters check it); a 3xx counts for a POST only when it is not a redirect to the login page.
- **Not done / limits:** `view=` narrows the finished builds only (running and queued come from `/computer` and `/queue`); a build in the queue cannot be stopped (its URL is its job's, the queue item's id is not known); `log` asks for `X-Text-Size` with a HEAD of `start=0`, which Jenkins may still compute from the whole log (the Check asks Lynn to press `l` on a big build); the clock is the local one for the 15 minutes; the panel counts a finished run's keep time from its start (`ci/runs.rs`), so a long build that has just finished shows briefly.
- **Public repo:** `jenkins.example`, `job-a`, `team/app`, a fake token `secret-token-xyz` in the test's own `.netrc`.

## Review Triage Log

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| the stub answered 404 to every POST: four checks could not pass (blind, gap: high) | high | patch | a POST with no canned file is 201; the three POST targets asserted |
| a URL Jenkins reports that is not ours reached `curl --netrc` (http://, another host) (blind, gap) | high | patch | `jget` and `jreq` ask only under the address, the jq filters drop the rest; a build under `elsewhere.example` is in the canned data |
| a plain job in a folder printed as a multibranch branch (gap, blind) | medium | patch | `$mb` from `_class`; `team/svc #5` and `app main` |
| 3xx counted as done: a login redirect printed `queued` (blind) | medium | patch | 2xx for a read, a POST also the redirect of a stop unless it goes to the login page (`token refused`) |
| a jq failure or a 200 that is no JSON counted as an answer (blind, gap) | medium | patch | each call counted failed once; `no answer` on stderr, exit 1; a test with a login page |
| the queue-500 check expected 9 lines, 8 can come out; the proxy check could not fail (gap) | medium | patch | 8; the test sets a proxy for GitHub only and looks at what curl and gh saw |
| the spec's `tree=` URLs and the cap of ten stage calls were asserted nowhere (gap) | medium | patch | the three strings to the letter, twelve running builds and ten calls |
| `rerun`: a page that is no JSON, a null or odd parameter name, a POST timeout that queues twice (blind) | medium | patch | `unexpected answer`, such a build is not rerun, the POST of a build has 15 s |
| the 15-minute edge, dedupe across views, IN_PROGRESS, a running freestyle build, the cookie jar's removal, a queued item's verbs (gap) | medium | patch | each has a check |
| config: a last line with no newline, CRLF, blanks (blind, gap) | low | patch | read with those |
| `sed 1d` after a tail started mid-line could not fail; the stub ignored `start=` (blind) | low | patch | the stub honours it, a 600 KB log, whole lines asserted |
| the Check's curl line fails in zsh (gap) | low | patch | `curl -g` and quotes; a step for a big log |
| a GitHub Organization's three levels, `view=` not narrowing running ones (blind) | low | document | the spec's two levels; README and CHANGELOG say so |
| `log` of the console is raw (blind) | low | reject | the panel cuts every escape sequence out whole (story 12) |
| a queued build cannot be stopped (gap) | low | document | CHANGELOG |
