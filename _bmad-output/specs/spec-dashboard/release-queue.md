# Release queue: the dashboard, release 2026-12-18 (orchestrator to builder)

The spec chat (the orchestrator, session name `bash command context logging`) owns `SPEC.md`,
`stories.yaml`, `.memlog.md` and this file: never edit them on a story branch. The builder chat
(`tabrail-build-49`, cwd `~/Dev/tabrail-build`) builds. Same model as Dionysos: a dated release branch,
one PR per story into it, one release PR into main that Lynn merges.

## Branches

- Release branch: `lde/release-2026-12-18`, from main (70dbcb6, release 2026-12-16 and PR #86 are merged) plus this
  spec update. It has the draft PR "Release 2026-12-18" into main. Nobody but the orchestrator merges into it;
  nobody pushes to main.
- Story branch: `lde/dash-<id>-<slug>` (the sidebar spec's: `lde/keys-<id>-<slug>`) from
  `origin/lde/release-2026-12-18`, started only after the orchestrator says the previous story's PR is merged. Its
  PR has base `lde/release-2026-12-18`. `~/Dev/tabrail-build` is still on the merged `lde/dash-6-test-isolation`:
  `git fetch && git switch -c lde/dash-7-panel-arrows origin/lde/release-2026-12-18`, delete merged branches later.
- Never edit, build, test or git in `~/Dev/tabrail`: Lynn's live checkout, her tmux runs its scripts.

## Order

Dashboard spec (`_bmad-output/specs/spec-dashboard`), in this order: 8 the pinned sidebar row (in progress), 9 control of
the connections, 12 click a CI run and open it in place (no click grows a panel any more), 13 restart and stop CI runs,
14 Jenkins in the CI list (vmConfig only), 10 the git panel (copies the CI panel as 12 and 13 leave it), 11 the default
git source in vmConfig. Then `spec-sidebar-keys` story 1 (walk the tab list: Alt keys and the `sidenav` table; the pinned
row of 8 leaves the group order). All files are in this branch; the ids are not the order. Run
`/bmad-build _bmad-output/specs/spec-dashboard <id>` (for the last one `.../spec-sidebar-keys 1`), one story at a time, the
full process (planning is done; implement, review, patch round). Branch for the last: `lde/keys-1-walk-the-tab-list`.
Jenkins (14) cannot be reached by anyone here: stubs only, Lynn checks the real one.
An optional small PR at the very end (after 11): the `tabrail-dash-ci-test` check "the panel is no sidebar: ..." prints
which of its four parts failed (it failed twice for you, never in my 12 runs); test-only, base the release branch.

## Per story

1. `git fetch`, look at the target (`git log HEAD..origin/lde/release-2026-12-16`, `gh pr list`); merge
   `origin/lde/release-2026-12-16` and `origin/main` into the story branch before its PR; re-run what that touched.
2. bmad-build's "no push" is overridden here: when tests are green, commit (short message, no body),
   `git push -u origin lde/dash-<id>-<slug>`, `gh pr create --base lde/release-2026-12-16`, terse title,
   3-line body (what, files, tests). Never merge. Never push to main or the release branch.
3. `CHANGELOG.md`: one user-side line in English under `## 2026-12-18`, plus a `Check:` bullet if Lynn must look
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
- `tabrail.tmux` (112), `draw.rs` (102), `tabrail-tmux` (100) and `test/tabrail-test-lib` (103) are over the limit: new
  code goes in new files. Story 9 and 11 also touch `~/Dev/vmConfig` (below).
- `~/Dev/vmConfig` (stories 9 and 11: `tabrail-conn/`, `tabrail-git/`, the options in `tmux.conf`) is her live config: branch `lde/tabrail-conn` or `lde/tabrail-git`, commit, push, `gh pr create`,
  `gh pr merge --merge`, then `git switch main && git pull --ff-only`; end on main, never switch it back.
- The repo is public: no real host, customer, internal address or repo name in any file, fixture, CHANGELOG line or PR text; synthetic ones (`tun-a`, `hop-1`, `10.9.0.1`, `repo-a`). Real names exist only on her screen at runtime.
- Nothing in a build or test contacts GitHub, `gh`, a CI, a server or a company service: stubs and fakes only.
- A decision only Lynn can make: a question at the top of the story file and in the PR body, build what is
  decidable, go on. If your usage limit stops you: commit, push, one line in the PR where you stopped.
