# What tabrail hands the hooks of tmux-resurrect, sourced by tabrail.tmux (before resurrect.tmux; the
# hooks are read when a restore or a save runs, so any time before it does).
# Each tab's group and the sidebars' width across a restart (tabrail-groups-keep), the dashboard's panels (tabrail-dash) and the conversation
# of each Claude tab (tabrail-claude-keep, read by tabrail-claude-resume): resurrect saves no user options, so they are
# written on every save of its own and put back when its restore is done,
# before ensure gives the tabs without a group the one of their folder. A hook set by hand is left alone, one
# of ours from an earlier version (exactly what this file set then) is replaced, as a running server keeps what
# an earlier load of this file set; the paths go in expanded, as resurrect reads them as plain shell commands.
if -F "#{||:#{!:#{@resurrect-hook-post-save-all}},#{||:#{==:#{@resurrect-hook-post-save-all},#{@tabrail_dir}/tabrail-groups-keep save},#{==:#{@resurrect-hook-post-save-all},#{@tabrail_dir}/tabrail-groups-keep save; #{@tabrail_dir}/tabrail-dash save}}}" {
  set -gF @resurrect-hook-post-save-all "#{@tabrail_dir}/tabrail-groups-keep save; #{@tabrail_dir}/tabrail-dash save; #{@tabrail_dir}/tabrail-claude-keep save"
}
# Before resurrect types anything: the sidebars' width (tabrail-groups-keep width), so a restored sidebar never
# shrinks to the default and grows again, moving the panes beside it, and the conversation of each Claude tab to its
# pane: `tabrail-claude-keep load` sets the pane option @resume_claude when every pane exists and the indices are
# exact (tabrail-claude-resume reads it, when the pane's shell gets to the typed line). A hook set by hand is left
# alone, ours from an earlier version replaced.
if -F "#{||:#{!:#{@resurrect-hook-pre-restore-pane-processes}},#{==:#{@resurrect-hook-pre-restore-pane-processes},#{@tabrail_dir}/tabrail-claude-keep load}}" {
  set -gF @resurrect-hook-pre-restore-pane-processes "#{@tabrail_dir}/tabrail-groups-keep width; #{@tabrail_dir}/tabrail-claude-keep load"
}
# A restore marks itself for tabrail-reader, which idles while one runs: the pre hook stores the
# restore script's pid ($$ in the shell that evals the hook; single quotes keep tmux off it), the
# post hook clears it after the groups. A mark whose process is gone counts as no restore.
if -F "#{!:#{@resurrect-hook-pre-restore-all}}" {
  set -g @resurrect-hook-pre-restore-all 'tmux set -g @tabrail_restore $$'
}
if -F "#{||:#{!:#{@resurrect-hook-post-restore-all}},#{||:#{==:#{@resurrect-hook-post-restore-all},#{@tabrail_dir}/tabrail-groups-keep load},#{==:#{@resurrect-hook-post-restore-all},#{@tabrail_dir}/tabrail-groups-keep load; tmux set -gu @tabrail_restore}}}" {
  set -gF @resurrect-hook-post-restore-all "#{@tabrail_dir}/tabrail-groups-keep load; #{@tabrail_dir}/tabrail-dash load; tmux set -gu @tabrail_restore"
}
