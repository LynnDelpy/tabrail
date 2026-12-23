# The dashboard tab's keys and hook (tabrail-dash), sourced by tabrail.tmux. Root keys, not prefix ones: the
# user's prefix may be None, and only a root key reaches a panel that swallows every key. All three are
# Alt+letters that zsh binds nothing to (`bindkey -L`) and no tmux.conf or plugin of hers binds; Alt+v is taken from the
# panes that use it (less and emacs page up with it), Alt+e and Alt+o only in the dashboard. Change them here.
#   Alt+v   open the dashboard, from the dashboard back to the tab left (last-window, else previous-window)
#   Alt+e   in the dashboard the keyboard moves to the next panel (agents, CI, git, connections, backup, agents); elsewhere
#           the key goes on to the pane, as it did before
#   Alt+o   in the dashboard the panel with the keyboard takes the whole page (tabrail-dash grow), or gives it back;
#           elsewhere the key goes on to the pane
# The panel that gains or loses the keyboard is told with send-keys, the focus-in (ESC [ I) or focus-out
# (ESC [ O) sequence of a terminal, as `focus-events` is not ours: only a panel with @dash_told, in a tab
# with @dash, so any other tab pays one format. Every such panel is told on every change of the active pane, the
# ones that did not move ESC [ O again: a panel treats it as what it is, a state, not an event. [51] is the slot:
# window-pane-changed[50] is tabrail.tmux's.
bind -n M-v if -F "#{@dash}" {
  if -F "#{W:#{?#{m:*-*,#{window_flags}},y,}}" { last-window } { previous-window }
} {
  run-shell "#{@tabrail_dir}/tabrail-dash toggle '#{session_id}'"
}
bind -n M-e if -F "#{@dash}" {
  run-shell "#{@tabrail_dir}/tabrail-dash focus '#{window_id}'"
} {
  send-keys M-e
}
bind -n M-o if -F "#{@dash}" {
  run-shell "#{@tabrail_dir}/tabrail-dash grow '#{pane_id}'"
} {
  send-keys M-o
}
set-hook -g window-pane-changed[51] {
  if -F "#{@dash}" { run -C "#{P:#{?#{@dash_told},send-keys -t #{pane_id} -H 1b 5b #{?pane_active,49,4f} ;,}}" }
}
# A page come back to is back in layout (tabrail-dash shrink): on the return, as that is the one tab whose own format
# says so, a switch between other tabs costing nothing but this format. This was session-window-changed[51], which also swapped the
# program of the old system panel: a running server keeps that hook until its config is loaded again, so it is unset here (an unset
# slot is no error) and the shrink has [52]. A window resized while a panel has the whole page gives it the page again (regrow).
set-hook -gu session-window-changed[51]
set-hook -g session-window-changed[52] {
  if -F "#{&&:#{@dash},#{P:#{@dash_big}}}" { run-shell -b "#{@tabrail_dir}/tabrail-dash shrink '#{window_id}'" }
}
set-hook -g window-resized[51] {
  if -F "#{&&:#{@dash},#{P:#{@dash_big}}}" { run-shell -b "#{@tabrail_dir}/tabrail-dash regrow '#{window_id}'" }
}
