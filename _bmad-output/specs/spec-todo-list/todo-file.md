# The list file

One local plain-text file, not in git: `~/.local/state/tabrail/todo`, or the path in the global tmux
option `@tabrail_todo`. Done items go to `todo.done` beside it. Both are UTF-8, one item per line,
readable in `cat` and editable in any editor while corners and agents are running.

## An item's fields

| Field | Values | Set by |
|---|---|---|
| level | high, normal, low | Lynn; agents always low |
| text | one line, no tab or newline | the adder; Lynn may edit |
| tag | the project: tabrail group holding the adder's folder (longest folder wins), else the git repo's name, else the folder's name | the adder |
| added | local date and time | the writer |
| origin | `me`, or the agent's Claude session id and folder | the writer |
| detail | optional one line: file, command, why | the adder; shown on select |

A line in `todo.done` carries the same fields plus the time it was done.

## Rules

- The line form is the implementer's choice, as long as a person can read and edit it by hand (level
  first, then the text, the rest after it).
- A line the reader cannot parse shows as a normal item with its whole text: never dropped, never
  rewritten unless Lynn edits that item.
- Every write is atomic (written beside the file, renamed into place, through a symlink, mode kept)
  and serialized with the other writers, so two agents adding at once both land.
- Duplicate: same text after trimming, with case and runs of whitespace folded, among open items.
  The add command refuses it and says so.
- Per Claude session, at most 3 adds; the 4th is refused with a message naming the limit.
