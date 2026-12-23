---
title: 'Downloads outside the terminal in the CI panel'
type: 'feature'
created: '2026-12-19'
status: 'done'
baseline_commit: '84f0ae555c40a197a5fe67ff8b4e04cce5c3b85b'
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
- [x] `tabrail-ci/downloads` (+ helper), `source` -- started and appended
- [x] `tabrail-ci/downloads-test`; `source-test` -- the unchanged-output check
- [x] tabrail: README, CHANGELOG, story notes

**Acceptance Criteria:**
- Given stubs for qBittorrent and a Steam folder, when `source` runs, then one running row per download with its percent, and with nothing configured its output is what it was.
- Given the tests, then `downloads-test`, `source-test`, `jenkins-test`, `ctl-test` are green and her groups file unchanged.

## Verification

**Commands:**
- `~/Dev/vmConfig/tabrail-ci/downloads-test`, `source-test`, `jenkins-test`; `git -C ~/Dev/vmConfig status` clean but for her `tabrail-groups.conf` -- expected: no FAIL.

## Implementation Notes

- **The change** is in vmConfig (PR #66, `tabrail-ci/`): `downloads` (84 lines: config, URL rules, one limit for the whole part, qBittorrent through `curl -q`, the login, exit codes), `downloads-steam` (a `find` for regular files under 1 MB and one `awk`, run under `timeout`), `downloads-steam.awk` (a manifest as a line, only the AppState block's own keys), `downloads-qb.jq`, `downloads-steam.jq`, `downloads-lib.jq` (the stage text, `clean`), `source` (starts `downloads` in the background before the proxy export, as `jenkins`, appends its rows last). Tests: `downloads-test` (config and rows), `downloads-net-test` (calls, login, secrecy, limit), `downloads-steam-test` (Steam and both parts), their `downloads-test-lib`, the curl stand-in `downloads-stub` and `downloads-canned`; `source-test` and `ctl-test` extended. tabrail's repo has only this story, the README paragraph and the CHANGELOG lines; no Rust, no `src/`.
- **Readings and deviations from the frozen text:** (1) A finished row's `start` is its completion (`passed`: `completion_on`) or last activity (`failed`), not the time it was added: the panel gives a run it never saw run (a hidden page, a restart) `done = start`, so `added_on` would hide a torrent that completes long after it was added; the running and queued rows keep `added_on`. (2) The downloads never change `source`'s exit status (the story points at the Jenkins rule, "one that answered is enough"): a folder read hardly fails, and with it counted a GitHub outage exits 0, which the panel takes for the whole list and drops the runs it knows. (3) `error`/`missingFiles` rows have no time window of their own, as the story says: the panel's rule on `start` ends them after 15 minutes without a flap. (4) A login that failed is not tried again for 10 minutes (the time kept in `$XDG_STATE_HOME/tabrail/downloads-login`): the panel asks every 30 s and qBittorrent bans an address for a few wrong logins. (5) An unusable `qbittorrent=` or `steam=` value is said on stderr and ignored (exit 3 still when nothing usable is left); a missing file or no key stays silent. (6) qBittorrent v5's names (`stoppedDL` queued, `stoppedUP` and `queuedUP` passed, `forcedMetaDL` running) are taken too; the login is judged by the list that follows it (v4.6 answers 200 `Ok.`/`Fails.`, master 401). (7) `qbittorrent=` may be https for any host, http only for localhost, 127.x and `[::1]`; no user in it; the Referer is the origin of the address (qBittorrent's CSRF check). (8) Sizes are powers of 1024 labelled kB to TB, one decimal; the percent is rounded down (0.57 is 57), 100 only at progress 1.
- **Steam's flags, not verified:** Valve publishes no table and SteamKit has none (checked); the bits are the community's (the crate `game-scanner`, Playnite): UpdateRunning 256, UpdatePaused 512, UpdateStarted 1024, Downloading 1048576, UpdateRequired 2, FullyInstalled 4. A manifest is a running download with 256 or 1048576 and without 512. A third-party README says 1026 (UpdateStarted and UpdateRequired) is what makes Steam download: if a real downloading manifest carries only that, no row shows; `downloads-steam.jq` is the one place to change and the README and the CHANGELOG Check say how to find the value. Neither program was at hand: every call and manifest of the tests is synthetic.
- **Limits, documented:** a Steam row's start is `LastUpdated` (when the game was last updated; a running update can read days old); `queuedDL`, `pausedDL` and `checkingResumeData` are live in the panel, so paused torrents stay as `queued` rows; the netrc is read as curl does for a first `machine` entry (no quoted word, no `default`), so a password with a space cannot be given; a TERM of the panel leaves the Steam scan's own group to its limit (at most 8 s); bash 5 is needed (`EPOCHREALTIME`).
- **Verification:** the eight `tabrail-ci/*-test` in a scratch worktree of vmConfig, one at a time with her `tabrail-groups.conf` hash around each (`ctl-test` 34, `downloads-test` 15, `downloads-net-test` 22, `downloads-steam-test` 15, `jenkins-ctl-test` 30, `jenkins-test` 21, `seed-test` 2, `source-test` 24); about 50 negative controls on copies, each failing the check that guards it (and three that did not: a redundant TERM trap, a dead cap on the percent, both removed); stub curl and a temp HOME only, the Web UI of the tests is `qb.example`, which never resolves. The tabrail repo needs no run: no source changed.

## Review Triage Log

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| the downloads counted as an answering part make a GitHub outage exit 0, and the panel drops its runs (edge: high) | high | patch | the part is neutral to `source`'s exit status; `source-test` checks the three combinations |
| passed and failed rows never show when the panel did not see them run: `done = start` (edge, gap: high) | high | patch | the start of a finished row is its completion or last activity (reading 1); a torrent added long ago and completed now is shown |
| a login on every poll with no backoff: a stale password gets the address banned (blind, edge: medium) | medium | patch | the 10 minutes' memory; checked: 0 POST inside it, one after, gone on success |
| the Steam scan has no limit: a stalled mount holds `source`, and the GitHub rows with it (blind, edge: medium) | medium | patch | one `find` and one `awk` under `timeout` (own group: `--foreground` left `find`'s children), files under 1 MB, a fifo or a directory never opened; tests with a hanging `awk` |
| `curl` reads `~/.curlrc` (`fail`, `location`) (blind, edge: medium) | medium | patch | `curl -q`; the stub refuses any call without it, and any option it does not list |
| `.netrc`: last entry wins, `#` lines, CRLF, a symlinked file refused, a wrong mode said as "none" (edge: medium) | medium | patch | first entry, comment lines, CR stripped, `stat -L`, a message for each |
| the 8 s limit, the default config path and clock, the host rule, `--globoff`, the escaping of the password and the TERM check could not fail (gap: high) | high | patch | the stub records `--max-time` (budget shared, 8 default, `08` and `0`), a URL table with the hosts that only start like loopback ones, a password with a quote, `\b`, `\\`, `\t` decoded as curl does, a call made before the TERM; each has a mutant that fails it |
| the stub was more forgiving than curl: no body on a 403, `=` in a cookie path, any option (blind, gap: medium) | medium | patch | the stub writes error bodies, takes a `=` for cookies, lists its options; an empty 200 is a failure |
| the story's `source` order, background start and byte-for-byte output were unproven (gap: medium) | medium | patch | a real `jenkins` executable in the order check, a hanging repo with a hanging download in parallel (3 s, not 6), `cmp` of stdout and stderr |
| hash `$` accepts a trailing newline; control characters, bidi marks, a negative size, 0.57 as 56%, 1024.0 kB, eta 3599 as 60 min (blind, gap: low) | low | patch | `\A..\z`, the clean list, clamps, an epsilon, a unit threshold, minutes capped at 59; the first four are test cases |
| `TABRAIL_DOWNLOADS_TIMEOUT=08` is octal (blind: low) | low | patch | `10#`; `0` is the default |
| Referer with a path or a port (edge: low) | low | patch | the origin only; checked for a path |
| `=` in the temp folder, `&` in HOME, a `local` that keeps an export attribute (edge, blind: low) | low | patch | a relative cookie file, `patsub_replacement` off, other local names; tests with both characters |
| the README said the keys answer `unknown run URL` on every download row, "mode 600" (gap: low) | low | patch | a Steam row has no address (the panel says so), a qBittorrent one is no run `ctl` knows (`ctl-test` for all four verbs); "owner-only (600)" |
| Steam's start is `LastUpdated`; `queuedDL` rows never expire; a netrc password with a space (blind, edge: low) | low | document | limits above |
| Steam's StateFlags bits, qBittorrent's real behaviour (gap, edge: unverifiable) | medium | document | README, CHANGELOG Check and the notes name it; the one place to change |
