# tmux-resurrect: a pane with an empty title shifts the saved fields (text for the upstream issue)

**Where:** `scripts/save.sh`, `dump_panes` reads each line of `list-panes -a -F "#{pane_title}\t..."` with `IFS=$'\t'` in `read`. Tab is whitespace for `read`, so consecutive tabs collapse: an empty `pane_title` moves the directory and the command one field to the left.

**Seen:** a save with 21 panes, 12 of them written with their directory and command shifted (panes whose program sets an empty title; a shell that sets the title at every prompt avoids it).

**Fix suggestion:** give the field a value that is never empty in the format, e.g. `#{?pane_title,#{pane_title},-}` in `dump_panes`'s `pane_format` (and read it back as `-` meaning empty), or use a separator that is not whitespace.

**Workaround on our side:** none in tabrail; keep a title set.
