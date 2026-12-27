# Splitting a tab's work area, closing a pane and moving between panes from the keyboard (tabrail-panes), sourced by tabrail.tmux. Only
# a key table, panes, as sidenav: enter it with `switch-client -T panes` (the Ctrl+Space menu's `p`, in vmConfig's tmux-menu.conf, which
# also has entries that split and close on their own). No root key at all: the user's prefix may be None and every Alt letter is taken.
#   Left or h, Right or l, Up or k, Down or j   the pane that way, never the sidebar, the reader bar, a slot or a corner; stays in the table
#   v or |, -                                   split the pane side by side, stacked; the new one has the keyboard; stays
#   x                                           close the pane (not the last one: the tab is closed by Close); stays
#   ?                                           the keys page (tabrail-keys-page, in a popup), and leave
#   Enter, Escape, q                            leave; any other key leaves too (tmux's rule for a table) and is dropped, one bound in
#                                               the root table does its job
# run-shell without -b, as tabrail-nav: each press waits for the one before it, so a quick key reads the pane the last one chose.
%hidden PANES="#{@tabrail_dir}/tabrail-panes"
%hidden FROM="'#{window_id}' '#{pane_id}' '#{client_name}'"
bind -T panes Left { run-shell "$PANES left $FROM" ; switch-client -T panes }
bind -T panes h { run-shell "$PANES left $FROM" ; switch-client -T panes }
bind -T panes Right { run-shell "$PANES right $FROM" ; switch-client -T panes }
bind -T panes l { run-shell "$PANES right $FROM" ; switch-client -T panes }
bind -T panes Up { run-shell "$PANES up $FROM" ; switch-client -T panes }
bind -T panes k { run-shell "$PANES up $FROM" ; switch-client -T panes }
bind -T panes Down { run-shell "$PANES down $FROM" ; switch-client -T panes }
bind -T panes j { run-shell "$PANES down $FROM" ; switch-client -T panes }
bind -T panes v { run-shell "$PANES split-h $FROM" ; switch-client -T panes }
bind -T panes | { run-shell "$PANES split-h $FROM" ; switch-client -T panes }
bind -T panes - { run-shell "$PANES split-v $FROM" ; switch-client -T panes }
bind -T panes x { run-shell "$PANES close $FROM" ; switch-client -T panes }
bind -T panes Enter switch-client -T root
bind -T panes Escape switch-client -T root
bind -T panes q switch-client -T root
bind -T panes ? { run-shell -b "#{@tabrail_dir}/tabrail-keys-page '#{client_name}'" ; switch-client -T root }
