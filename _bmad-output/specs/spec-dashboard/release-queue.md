# Release queue: the dashboard (orchestrator to builder)

The spec chat (the orchestrator, session name `bash command context logging`) owns `SPEC.md`,
`stories.yaml`, `.memlog.md` and this file: never edit them on a story branch. The builder chat
(`tabrail-build-49`, cwd `~/Dev/tabrail-build`) builds. Same model as Dionysos: a dated release branch,
one PR per story into it, one release PR into main that Lynn merges.

## Branches

- Release branch: `lde/release-2026-12-16`, from main plus the spec update. It has the draft PR "Release
  2026-12-16" into main. Nobody but the orchestrator merges into it; nobody pushes to main.
- Story branch: `lde/dash-<id>-<slug>` from `origin/lde/release-2026-12-16`, started only after the
  orchestrator says the previous story's PR is merged. Its PR has base `lde/release-2026-12-16`.
- `~/Dev/tabrail-build` was moved to an empty local `lde/dashboard` at b38be7e: switch away and delete that
  branch (`git branch -d lde/dashboard`). An implementer was started there and reverted; ignore its partial work.
- Never edit, build, test or git in `~/Dev/tabrail`: Lynn's live checkout, her tmux runs its scripts.

## Order

1, 2, 3, 4, 5, 6 (`stories.yaml`). All six are built, reviewed and merged (2026-12-17). Stories 1 to 5 build three panels (agents, CI, system); story 6 adds the connections panel and the focus order of four. Run `/bmad-build _bmad-output/specs/spec-dashboard <id>`,
one story at a time, the full process (planning is done; implement, review, patch round).

## Per story

1. `git fetch`, look at the target (`git log HEAD..origin/lde/release-2026-12-16`, `gh pr list`); merge
   `origin/lde/release-2026-12-16` and `origin/main` into the story branch before its PR; re-run what that touched.
2. bmad-build's "no push" is overridden here: when tests are green, commit (short message, no body),
   `git push -u origin lde/dash-<id>-<slug>`, `gh pr create --base lde/release-2026-12-16`, terse title,
   3-line body (what, files, tests). Never merge. Never push to main or the release branch.
3. `CHANGELOG.md`: one user-side line in English under `## 2026-12-16`, plus a `Check:` bullet if Lynn must look
   at something by hand.
4. Message the orchestrator at every PR: head sha, tests run and their result, anything left. Then wait for
   "merged, start story N".

## Tests (a leaked test cost Lynn her groups file once)

- One tabrail test at a time, never two at once, reviewers and subagents included: they do not run tests.
- Throwaway servers only: `tmux -L <name>`, `unset TMUX`, `-f /dev/null` for the outer one, as
  `test/tabrail-test-lib` does; never the default socket, never `tabrail-tmux restart` on her server.
- `sha256sum ~/Dev/vmConfig/tabrail-groups.conf` before and after each test run: a change means a test leaked
  to her server; stop and tell the orchestrator. Do not start a run while another is going.
- Keys by `send-keys`, no mouse event, for everything the spec calls keyboard-only (CAP-6).
- Before a heavy run: `df -h / | tail -n 1`; under 1.5 GB free, do not start, say so.

## Rules that cannot be read from the repo

- Real tmux config: `~/Dev/vmConfig/tmux.conf` (`~/.tmux.conf` links to it). Pick keys free in tmux's table
  (`tmux -L k -f /dev/null list-keys -T prefix`), tabrail's (`M t & Space`, root `M-0`) and hers (`M-1`..`M-9`).
- PR #76 (`lde/corner-binary`, open) rewrites `tabrail-corner` and `tabrail.tmux` parts; story 1 touches both.
  Expect a conflict if it lands first; the orchestrator tells you.
- `~/Dev/vmConfig` (story 4) is her live config: branch `lde/tabrail-ci`, commit, push, `gh pr create`,
  `gh pr merge --merge`, then `git switch main && git pull --ff-only`; end on main, never switch it back.
- The repo is public: no real host, customer, internal address or repo name in any file, fixture, CHANGELOG line or PR text; synthetic ones (`tun-a`, `hop-1`, `10.9.0.1`, `repo-a`). Real names exist only on her screen at runtime.
- Nothing in a build or test contacts GitHub, `gh`, a CI, a server or a company service: stubs and fakes only.
- A decision only Lynn can make: a question at the top of the story file and in the PR body, build what is
  decidable, go on. If your usage limit stops you: commit, push, one line in the PR where you stopped.
