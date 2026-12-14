# tabrail: a sidebar on the left of every tmux tab, all tabs grouped by project. Load it from
# tmux.conf with  source-file /path/to/tabrail/tabrail.tmux  (mouse on); point @tabrail_groups at your
# groups file before that, else groups.conf next to this file is used (groups.conf.example).
# Hooks use fixed slots ([50]) so a reload replaces them. Switches, renames and closes reach the
# sidebars over their tmux control connection; option changes by touching the sidebar-refresh buffer.

set -gF @tabrail_dir "#{d:current_file}"
# The mouse: clicks, drags (marked while they last) and menus in the sidebars
source-file -F "#{@tabrail_dir}/tabrail-mouse.tmux"

# A layout command resizes the sidebar too: mark the tab so it goes back to the shared width rather
# than taking the new one (src/width.rs); it rearranges the reader bar or the tab's slot as well, which
# goes back across the bottom (tabrail-reader fit); prefix Space as select-layout -n, as next-layout
# has no hook
bind Space select-layout -n
set-hook -g after-select-layout[50] {
  set -w @sidebar_relayout 1
  if -F "#{&&:#{@tabrail_reader},#{P:#{@reader}#{@reader_slot}}}" {
    run-shell -b "#{@tabrail_dir}/tabrail-reader fit '#{window_id}'"
  }
}
# prefix M: move this tab to another group
bind M run-shell -b "#{@tabrail_dir}/tabrail-move '#{window_id}' '#{client_name}'"
# Alt+0: the Claude waiting longest (tabrail-jump); no -b: quick presses queue in order, each holding
# this client's keys until it returns
bind -n M-0 run-shell "#{@tabrail_dir}/tabrail-jump '#{session_id}' '#{window_id}'"

# Every new tab gets a sidebar; a tab is closed when only its sidebar (and the reader pane) is left.
# A command of 10 s or more that finished out of sight leaves ✓ until you look (needs OSC 133 marks
# from the shell).
set-hook -g after-new-window[50] "run-shell -b '#{@tabrail_dir}/tabrail-tmux ensure #{window_id}'"
set-hook -g after-new-session[50] "run-shell -b '#{@tabrail_dir}/tabrail-tmux ensure'"
set-hook -g client-attached[50] "run-shell -b '#{@tabrail_dir}/tabrail-tmux ensure'"
set-hook -g after-select-window[50] "set -wu @finished ; set-buffer -b sidebar-refresh x"
set-hook -g pane-exited[50] "run-shell -b '#{@tabrail_dir}/tabrail-tmux reap'"
set-hook -g after-kill-pane[50] "run-shell -b '#{@tabrail_dir}/tabrail-tmux reap'"
set-hook -g pane-command-finished[50] 'if -F "#{&&:#{e|>=:#{pane_command_duration},10},#{!:#{&&:#{window_active},#{session_attached}}}}" "set -w @finished 1 ; set-buffer -b sidebar-refresh x"'

# The reader pane, only if @tabrail_reader names its command (tabrail-reader): a bar across the bottom
# of the tab shown that follows it, also into another session, swapping places with each tab's slot;
# tabrail-chat in it sizes it (tabrail-reader size), the tab's own pane taking the keyboard shrinks it
# (the sidebar does not); it and the slots get their size back after a resize. No double-click binding:
# tmux's own (or tmux.conf's) applies, in the bar too
set-hook -g session-window-changed[50] {
  if -F "#{&&:#{@tabrail_reader},#{!:#{P:#{@reader}}}}" {
    run-shell -b "#{@tabrail_dir}/tabrail-reader follow '#{session_id}'"
  }
  # the tab left behind: its grown corner shrinks, so a tab is never come back to with one grown and
  # the keyboard in it. A format while none is grown, the run-shell (it holds the queue) once one is
  if -F "#{W:#{P:#{@corner_big}}}" {
    run -C "#{W:#{P:#{?#{&&:#{@corner_big},#{!:#{window_active}}},send-keys -t #{pane_id} C-n ; ,}}}"
  }
}
set-hook -g client-session-changed[50] {
  if -F "#{&&:#{@tabrail_reader},#{!:#{P:#{@reader}}}}" {
    run-shell -b "#{@tabrail_dir}/tabrail-reader follow '#{session_id}'"
  }
}
set-hook -g window-pane-changed[50] {
  if -F "#{&&:#{@tabrail_reader},#{P:#{@reader}}}" {
    run-shell -b "#{@tabrail_dir}/tabrail-reader fit '#{window_id}'"
  }
  # A click into a corner selects its pane (tabrail-mouse.tmux), which is how it is told to grow: the
  # pane with the keyboard now is this hook's own. C-g grows the corner, C-n shrinks the grown one
  # whose keyboard another pane took (not Esc, which with a field open would drop only the field);
  # both go to its program, neither spawns anything, and a tab with none grown pays two formats
  if -F "#{&&:#{@corner},#{!:#{@corner_big}}}" { run -C "send-keys -t #{pane_id} C-g" }
  if -F "#{&&:#{P:#{@corner_big}},#{!:#{@corner_big}}}" {
    run -C "#{P:#{?@corner_big,send-keys -t #{pane_id} C-n,}}"
  }
}
# When a corner belongs in this tab (@corner_on) and it has none, or the one it has was fitted to
# another window or sidebar width (@corner_at, tabrail-corner-draw's fit): a terminal resize or a
# sidebar border dragged wider. A tab switch, the reader bar swapping places and every other layout
# change leave both widths alone and cost this format and nothing else.
%hidden CORNER="#{&&:#{@corner_on},#{||:#{!:#{P:#{@corner}}},#{!=:#{@corner_at},#{window_width}-#{P:#{?@sidebar,#{pane_width},}}}}}"
# The bar's height and a slot's is tabrail-reader's (@reader_big, else 4 rows, tabrail-reader-size):
# any other (its border dragged, rows spread by tmux) is put back before tmux draws it; a hook's own
# resize fires no hook
set-hook -g window-layout-changed[50] {
  if -F "#{&&:#{!:#{window_zoomed_flag}},#{P:#{?#{&&:#{||:#{@reader},#{@reader_slot}},#{!=:#{pane_height},#{?@reader_big,#{@reader_big},4}}},1,}}}" {
    run -C "#{P:#{?#{||:#{@reader},#{@reader_slot}},resize-pane -t #{pane_id} -y #{?@reader_big,#{@reader_big},4},}}"
  }
  if -F "$CORNER" { run-shell -b "#{@tabrail_dir}/tabrail-corner ensure '#{window_id}'" }
}
set-hook -g window-resized[50] {
  if -F "#{&&:#{@tabrail_reader},#{P:#{@reader}#{@reader_slot}}}" {
    run-shell -b "#{@tabrail_dir}/tabrail-reader fit '#{window_id}'"
  }
  if -F "$CORNER" { run-shell -b "#{@tabrail_dir}/tabrail-corner ensure '#{window_id}'" }
}

# The todo list (tabrail-todo) small in the top-right corner of every tab, over the work pane and
# above a zoomed one, while the list holds something open: a floating pane (@corner) that follows a
# resize back into the corner at the width that window allows (tabrail-corner ensure, the hooks
# above under $CORNER, which spawn nothing while the corner is fitted to the widths it sees). A click
# into it grows it to the whole list with the keyboard (@corner_big, the hooks above).
# prefix t (tmux's clock mode, which tabrail replaces) hides it in every tab and shows it again.
bind t run-shell -b "#{@tabrail_dir}/tabrail-corner toggle"

# prefix &: close the tab like the menus' Close, the reader pane moving on first
bind & confirm-before -p "kill-window #W? (y/n)" {
  run-shell -b "#{@tabrail_dir}/tabrail-tmux close '#{window_id}'"
}

# Each tab's group across a restart (tabrail-groups-keep): resurrect saves no user options, so it
# writes them on every save of its own and puts them back when its restore is done, before ensure
# gives the tabs without one the group of their folder. A hook set by hand is left alone; the paths
# go in expanded, as resurrect reads these options as plain shell commands.
if -F "#{!:#{@resurrect-hook-post-save-all}}" {
  set -gF @resurrect-hook-post-save-all "#{@tabrail_dir}/tabrail-groups-keep save"
}
# A restore marks itself for tabrail-reader, which idles while one runs: the pre hook stores the
# restore script's pid ($$ in the shell that evals the hook; single quotes keep tmux off it), the
# post hook clears it after the groups. A mark whose process is gone counts as no restore.
if -F "#{!:#{@resurrect-hook-pre-restore-all}}" {
  set -g @resurrect-hook-pre-restore-all 'tmux set -g @tabrail_restore $$'
}
if -F "#{!:#{@resurrect-hook-post-restore-all}}" {
  set -gF @resurrect-hook-post-restore-all "#{@tabrail_dir}/tabrail-groups-keep load; tmux set -gu @tabrail_restore"
}

run-shell -b "#{@tabrail_dir}/tabrail-tmux ensure"
