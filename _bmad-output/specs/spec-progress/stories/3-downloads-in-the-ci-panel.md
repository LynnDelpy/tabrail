---
title: 'Downloads outside the terminal in the CI panel'
type: 'feature'
created: '2026-12-19'
status: 'ready-for-dev'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-progress/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** Downloads of programs outside the terminal (qBittorrent, Steam) never send OSC 9;4, so they are not on tabrail's list of what is running (GitHub issue #95, Lynn's comment: both kinds, a configured command per source as the CI panel takes one).

**Approach:** vmConfig's CI source also prints their downloads as running rows of the CI panel (its `stage` field carries `43% 2.1 of 4.9 GB`); nothing changes in tabrail's code.

## Boundaries & Constraints

**Always:**
- `~/Dev/vmConfig/tabrail-ci/downloads` (+ a `.jq`/awk helper; each file under 100 lines), started in the background by `source` as `jenkins` is (read `source:11-13` and `jenkins` for the exit codes: 3 nothing configured, 1 every call failed), its rows appended after GitHub's and Jenkins'. Config: `~/.config/tabrail/downloads`, lines `qbittorrent=URL` and `steam=DIR` (a missing file, or neither key, is exit 3 and silent: the source's output is then byte for byte what it was; `source-test` proves it).
- Row format (`src/ci/parse.rs`): `id` `qb:HASH` or `steam:APPID`, `name` the torrent's or game's name, `ref` `qBittorrent` or `Steam`, `stage` `43% 2.1 of 4.9 GB` (and ` 3 min` when the source gives an ETA), `start` the time it was added or began (epoch), `state` `running` while it downloads, `queued` when waiting, `passed` when done (it stays on the panel for the panel's 15 minutes), `failed` for an error state, `url` the Web UI address (qBittorrent) or empty. Control characters in a name are dropped, one line per download, tabs inside a field become spaces.
- qBittorrent: `GET URL/api/v2/torrents/info` through `curl --silent --max-time 8`; the host must be loopback or in the configuration (`URL` is hers; any other host in an answer is never followed); no proxy for it (`--noproxy '*'`; the proxy variables `source` sets are GitHub's). With "bypass authentication for localhost" no login is needed; if the API answers 403, a login is `POST /api/v2/auth/login` with the user and password from `~/.netrc` for that host, the cookie in a mode-600 temp file under the script's temp dir, nothing secret in argv, environment, output or a log (the password goes to curl on stdin or through `--netrc` forms: whichever keeps it out of `ps`; say which and prove it with a stub curl that records its argv and environment). States map: `downloading`, `forcedDL`, `metaDL`, `stalledDL`, `checkingDL` running; `queuedDL`, `checkingResumeData`, `allocating` queued; `uploading`, `stalledUP`, `pausedUP`, `checkingUP`, `forcedUP` with progress 1 passed; `error`, `missingFiles` failed; a paused download (`pausedDL`) queued; torrents seeding long ago (`completion_on` older than 15 minutes) left out.
- Steam: no network at all: `steam=DIR` names a `steamapps` folder (`~/.local/share/Steam/steamapps` is the usual one; further libraries are not followed in this story); for each `appmanifest_*.acf` whose `StateFlags` says an update is running (the keys are `appid`, `name`, `StateFlags`, `BytesToDownload`, `BytesDownloaded`, `LastUpdated`; the bit that means "update running" is for the builder to find in Valve's documented AppState flags and to write in the fixtures' comments, never guessed from one manifest) a running row `steam:APPID`, stage percent of `BytesDownloaded/BytesToDownload`; a manifest is read as data, never executed, a malformed one skipped.
- Tests beside the source: `tabrail-ci/downloads-test` with a stub `curl` first on PATH (canned `torrents/info` JSON, 403-then-login, a failing call, a slow call killed at 8 s), a throwaway `steamapps` folder with synthetic manifests; synthetic names only (`example-torrent`, `example-game`); `source-test` still green and the new "nothing configured" check. Never the real qBittorrent, Steam or any network. vmConfig flow: `lde/` branch, PR, `gh pr merge --merge`, `git switch main && git pull --ff-only`, `tabrail-groups.conf` untouched (hash around it). tabrail repo: README (the config file, the two sources, what the CI panel then shows, that it is unverified against the real programs), CHANGELOG line and a `Check:` bullet (`~/Dev/vmConfig/tabrail-ci/source | head` lists a download while one runs), the story's notes.

**Never:** a change to tabrail's Rust code or to the CI panel, a download control (pause, remove), Steam or qBittorrent credentials anywhere but `~/.netrc`, any host in a committed file, a call that outlives 8 s.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Download | stub answers one torrent at 43% | one `running` row, stage `43% 2.1 of 4.9 GB` | N/A |
| Done | progress 1, uploading | `passed` row for 15 minutes | N/A |
| Nothing configured | no file | no rows, source output unchanged, exit 3 for this part | N/A |
| API down | curl fails or hangs | no rows, GitHub rows unaffected, not slower than 8 s | exit 1 for this part |
| Login | 403 then a login | rows, password never in argv/env/output | N/A |
| Steam | manifest with StateFlags updating | one `running` row with the percent | malformed manifest skipped |

</frozen-after-approval>

## Code Map

- `~/Dev/vmConfig/tabrail-ci/source` (starts `jenkins` :11-13, appends its rows, the exit rule :36-41), `jenkins` and `jenkins-lib` (the model: config file, netrc, exit codes, timeouts), `jenkins-test` and `source-test` (stub curl/gh patterns), `src/ci/parse.rs:1-2` (the line format), `README.md`, `CHANGELOG.md`.

## Tasks & Acceptance

**Execution:**
- [ ] `tabrail-ci/downloads` (+ helper), `source` -- started and appended
- [ ] `tabrail-ci/downloads-test`; `source-test` -- the unchanged-output check
- [ ] tabrail: README, CHANGELOG, story notes

**Acceptance Criteria:**
- Given stubs for qBittorrent and a Steam folder, when `source` runs, then one running row per download with its percent, and with nothing configured its output is what it was.
- Given the tests, then `downloads-test`, `source-test`, `jenkins-test`, `ctl-test` are green and her groups file unchanged.

## Verification

**Commands:**
- `~/Dev/vmConfig/tabrail-ci/downloads-test`, `source-test`, `jenkins-test`; `git -C ~/Dev/vmConfig status` clean but for her `tabrail-groups.conf` -- expected: no FAIL.
