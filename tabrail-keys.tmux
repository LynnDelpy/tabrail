# Walking the tab list from the keyboard (tabrail-nav), Alt+i for the settings page and Alt+r for the chat gate's chooser; sourced by tabrail.tmux. Root keys, not prefix ones: the user's prefix
# may be None, and tmux takes a root key before any pane does (Claude Code), so they work there too. Alt and no Shift
# (Claude Code selects text with Shift+arrows); change or rebind them in your tmux.conf after tabrail.tmux. Nothing is sent to
# the pane, there is no hook, and a format runs only when its key is pressed.
#   Alt+Up, Alt+Down      the previous or next tab of this tab's group, in the order the sidebar draws them
#   Alt+Left, Alt+Right   the first tab of the previous or next group that is drawn and not folded
# The same moves from the key table sidenav, which needs no Alt key: enter it with `switch-client -T sidenav` (the Ctrl+Space
# menu's `s`, in vmConfig's tmux-menu.conf). Up or k, Down or j, Left or h, Right or l move and stay in the table, Space folds
# or unfolds this tab's group, `?` opens the keys page (tabrail-keys-page) and leaves, Enter, Escape and q leave, and any other key leaves too (tmux's own rule for a table): one bound in
# the root table, an Alt+arrow or Alt+0, then does what it does there, one bound nowhere is dropped.
# run-shell without -b, as Alt+0: each press waits for the one before it, so the window it reads is the one the last move chose
# (a background job reads a stale one when keys come fast, and loses a move).
%hidden NAV="#{@tabrail_dir}/tabrail-nav"
bind -n M-Up run-shell "$NAV tab -1 '#{window_id}' '#{client_name}'"
bind -n M-Down run-shell "$NAV tab 1 '#{window_id}' '#{client_name}'"
bind -n M-Left run-shell "$NAV group -1 '#{window_id}' '#{client_name}'"
bind -n M-Right run-shell "$NAV group 1 '#{window_id}' '#{client_name}'"
bind -T sidenav Up { run-shell "$NAV tab -1 '#{window_id}' '#{client_name}'" ; switch-client -T sidenav }
bind -T sidenav k { run-shell "$NAV tab -1 '#{window_id}' '#{client_name}'" ; switch-client -T sidenav }
bind -T sidenav Down { run-shell "$NAV tab 1 '#{window_id}' '#{client_name}'" ; switch-client -T sidenav }
bind -T sidenav j { run-shell "$NAV tab 1 '#{window_id}' '#{client_name}'" ; switch-client -T sidenav }
bind -T sidenav Left { run-shell "$NAV group -1 '#{window_id}' '#{client_name}'" ; switch-client -T sidenav }
bind -T sidenav h { run-shell "$NAV group -1 '#{window_id}' '#{client_name}'" ; switch-client -T sidenav }
bind -T sidenav Right { run-shell "$NAV group 1 '#{window_id}' '#{client_name}'" ; switch-client -T sidenav }
bind -T sidenav l { run-shell "$NAV group 1 '#{window_id}' '#{client_name}'" ; switch-client -T sidenav }
bind -T sidenav Space { run-shell "$NAV fold '#{window_id}' '#{client_name}'" ; switch-client -T sidenav }
bind -T sidenav Enter switch-client -T root
bind -T sidenav Escape switch-client -T root
bind -T sidenav q switch-client -T root
bind -T sidenav ? { run-shell -b "#{@tabrail_dir}/tabrail-keys-page '#{client_name}'" ; switch-client -T root }
# Alt+i: the settings page (tabrail --settings, src/settings.rs) in a popup over this client (tabrail-settings). Free of zsh's bindings
# (`bindkey -L`) and of the dashboard's keys (Alt+v, Alt+e, Alt+o); with -b, as a popup that run-shell waits for would hold tmux's queue.
bind -n M-i run-shell -b "#{@tabrail_dir}/tabrail-settings '#{client_name}'"
# Alt+r: the current tab's chat gate in a chooser (tabrail-gate-pick), the entries of a Claude tab's menu (src/menu/chat.rs). The last Alt letter that zsh's bindings
# (`bindkey -L`) and the dashboard's and the settings page's keys leave (the next key needs a key table); it takes Alt+r from every pane; with -b, as a popup that run-shell waits for would hold tmux's queue.
bind -n M-r run-shell -b "#{@tabrail_dir}/tabrail-gate-pick '#{window_id}' '#{client_name}'"
