# The dashboard tab's keys and hook (tabrail-dash), sourced by tabrail.tmux. Root keys, not prefix ones: the
# user's prefix may be None, and only a root key reaches the panel that swallows every key (btop). Both are
# Alt+letters that zsh, readline, vim and Claude Code leave alone; change them here.
#   Alt+v   open the dashboard, from the dashboard back to the tab left (last-window, else previous-window)
#   Alt+e   in the dashboard the keyboard moves to the next panel (agents, CI, system, agents); elsewhere
#           the key goes on to the pane, as it did before
# The panel that gains or loses the keyboard is told with send-keys, the focus-in (ESC [ I) or focus-out
# (ESC [ O) sequence of a terminal, as `focus-events` is not ours: only a panel with @dash_told, in a tab
# with @dash, so any other tab pays one format. window-pane-changed[51]: [50] is tabrail.tmux's.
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
set-hook -g window-pane-changed[51] {
  if -F "#{@dash}" { run -C "#{P:#{?#{@dash_told},send-keys -t #{pane_id} -H 1b 5b #{?pane_active,49,4f} ;,}}" }
}
