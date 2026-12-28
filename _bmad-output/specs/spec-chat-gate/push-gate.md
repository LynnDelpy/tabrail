# Push gate: values, resolution, forms, what waits

Companion of SPEC-chat-gate. Names are proposals: a story may rename one if AGENTS.md lists it and nothing else changes.

## Values and where they live

| What | Where | Values |
|---|---|---|
| A chat's push and merge | pane option on the chat's Claude pane: `@gate_push`, `@gate_merge` | `blocked`, `once`, `allowed`; unset = not set for this chat |
| What waits | pane option `@gate_wait` | `COUNT;REPO` (REPO the top-level directory); unset = nothing waits |
| Project default | settings file, one line per project: the origin URL, then push and merge values | as above |
| Global default, feature on or off | settings file | `blocked` unless it says otherwise; `on` or `off` per feature, a feature off lets everything through and draws nothing |

The settings file is `$XDG_CONFIG_HOME/tabrail/settings` (else `~/.config/tabrail/settings`), one `key value` per line, read by bash (the hooks) and Rust (the page): story 1 fixes the format and documents it in README. Only tabrail writes it, a line it does not know is kept.

## Resolution (one function, read at every call)

1. The chat's pane option, if set (`$TMUX_PANE` of the process; a hook outside tmux or with no pane skips this step).
2. The project's line, matched by the repo's `origin` URL (so every worktree and clone is one project); no origin: no line.
3. The file's global value.
4. `blocked`.

A restart of the tmux server, a restore by resurrect or a new pane has no option: step 2 onward. A feature switched `off` in the file skips the whole gate.

## Command forms the PreToolUse hook counts (Bash tool, git 2.56, gh)

| Form | Counts as |
|---|---|
| `git push …`, `git -C DIR push`, `git -c k=v push`, `cd DIR && git push`, one after `;`, `&&`, `\|\|`, `\|`, `$(…)`, `bash -c '…'` | push |
| `git push origin :branch` and `--delete`, `--force`, `--tags`, `--mirror` | push |
| `gh pr merge …` (also `--auto`), `gh api` with a PUT to a path ending `/merge`, `glab mr merge …` | merge |
| `git push --dry-run` | counts as a push (probed: git runs the hook with the ref line): refused while blocked, a dry run with changes consumes a once |
| `git status`, `fetch`, `pull`, `merge`, `remote`, `gh pr create`, `gh pr view`, `gh pr list` | nothing |
| `echo "git push"`, `grep 'git push' FILE`, a heredoc that mentions one | not counted where the parse sees an argument; a false refusal of such text is allowed, a missed push is not |
| `./release.sh` that pushes inside | not seen here: the pre-push hook catches the push, a merge in a script is not caught |

## The refusal

The hook exits 2 and writes to stderr what Claude sees: that pushing or merging is blocked for this chat, that it should commit and leave the push to Lynn, and that she reviews and pushes it herself. It does not say how to change the setting.

## once

One push or one merge, then blocked. A push is consumed by the pre-push hook once per push whose stdin has a ref line (probed on git 2.56.1: `git push --dry-run` runs the hook with its ref line, and `Everything up-to-date` runs it with an empty stdin; the hook cannot tell a dry run from a push, so a dry run with changes eats a once, and an empty stdin passes and keeps it), a merge by the PreToolUse hook. Two pushes in one command: the second is blocked.

## What waits

At a refusal the hook counts `git rev-list --count HEAD --not --remotes` in the repo of the command (`-C DIR` or `cd DIR` if the parse finds one, else the JSON's `cwd`; the pre-push hook is in the repo already) and writes `@gate_wait` on the chat's pane. The review popup counts again when it closes and unsets the option at 0. A push Lynn makes in her own shell leaves the mark until she opens the review once (it counts 0); nothing polls. A merge refusal marks the tab with `merge blocked` and no count.

## Not a security boundary

`git push --no-verify`, `gh api` with other flags, an MCP github tool, a shell Claude starts with `env -u CLAUDECODE`, or the setting changed by Claude itself get past it. The README and the settings page say so in one line.
