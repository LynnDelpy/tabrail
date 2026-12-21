# tabrail's mouse keys, sourced by tabrail.tmux. A click into a sidebar goes to the sidebar but does
# not move the keyboard there; letting go of the button goes to the program under it too (the sidebar
# drags tabs and groups with it). Right button up over a sidebar, or over a grown todo corner
# (@corner_big): tmux opens the menu that pane keeps for that row (a menu takes clicks only when
# opened from a mouse binding like that one). A press into a todo corner (@corner, tabrail-corner)
# gives it the keyboard, as a press into any pane but a sidebar does; so does one into a dashboard panel, which is passed on
# to its program (btop's only gives it the keyboard) and never resizes anything.
%hidden MENUS="$XDG_RUNTIME_DIR/tabrail"
bind -n MouseUp3Pane if -F -t = "#{||:#{@sidebar},#{@corner_big}}" "source-file -q -F '$MENUS/#{pid}-#{pane_id}-#{mouse_y}.conf'" "send-keys -M -t ="

# The drag mark, global @sidebar_drag: 1 from a press into a sidebar (a second or third click's too:
# those replace MouseDown1Pane); out once that drag is seen outside the sidebar or let go anywhere
# outside it, kept until the next press; unset by every other press and by a release over a sidebar
# (passed on first). OUT marks it out and redraws. The sidebar ends its drag on any value but 1
# (src/turn.rs), so a binding here must leave none it should not keep. While the mark is set, a drag or
# a release outside a sidebar does nothing else: no resize, no copy, nothing passed on. tmux 3.8
# reports a drag's moves over another pane to no binding: a drag is seen leaving over the sidebar's
# border or the status line, else on its release. An unbound mouse key still reaches the pane under it.
# tmux 3.8 binds no modified release (S-, M-, C-), so those are bound here as the plain ones are; it
# does bind some modified drags; the keys with shift, meta or ctrl held are in tabrail-mouse-mod.tmux. At every location tmux names but control ranges, a pane in copy mode
# too; while the mark is unset each does what tmux 3.8 does there. A config that rebinds one of these
# keys keeps the mark the same way; it may run either as `run -C "#{@tabrail_out}"` or
# `run -C "#{@tabrail_no}"`. Both touch sidebar-refresh when the mark was set: a sidebar drawing a
# ghost waits for tmux without a tick, so without that signal its drag would hang on to the pointer
# until some later frame. The release a sidebar is handed itself clears the mark without the signal:
# its own click ends the drag, and the redraw would race that click to the frame it is acted on.
%hidden OUT='if -F "#{==:#{@sidebar_drag},1}" "set -g @sidebar_drag out ; set-buffer -b sidebar-refresh x"'
%hidden NO='set -gu @sidebar_drag'
# the same, with a redraw, where the sidebar sees nothing of the event and would hold its drag until
# some later frame: never on a release it is handed itself, whose click would race that frame
%hidden OFF="if -F '#{@sidebar_drag}' 'set -gu @sidebar_drag ; set-buffer -b sidebar-refresh x'"
set -g @tabrail_out "$OUT" ; set -g @tabrail_no "$OFF"   # for configs that rebind these keys
source-file -F "#{@tabrail_dir}/tabrail-mouse-mod.tmux"  # the same keys with shift, meta or ctrl held
# A press into a dashboard panel gives it the keyboard and goes on to its program (the CI panel's row, a back mark, a row's
# details); it never resizes anything: the grow key (Alt+o), the menu's `z` and the back mark or Esc are the ways to grow
# a panel and return. btop is only given the keyboard: it would act on the press itself.
bind -n MouseDown1Pane if -F -t = "#{@sidebar}" "set -g @sidebar_drag 1 ; send-keys -M -t =" {
  run -C "#{@tabrail_no}"
  if -F -t = "#{==:#{@dash_panel},system}" { select-pane -t = } { select-pane -t = ; send-keys -M -t = }
}
bind -n SecondClick1Pane if -F -t = "#{@sidebar}" "set -g @sidebar_drag 1 ; send-keys -M -t =" "$OFF ; if -F -t = '#{!=:#{@dash_panel},system}' 'send-keys -M -t ='"
# the third press: tmux's own TripleClick1Pane copies the line, which a sidebar has no use for. A todo
# corner needs no branch of its own: it asks for mouse reporting, so mouse_any_flag sends it the press
bind -n TripleClick1Pane if -F -t = "#{@sidebar}" "set -g @sidebar_drag 1 ; send-keys -M -t =" { run -C "#{@tabrail_no}" ; select-pane -t = ; if -F "#{||:#{pane_in_mode},#{mouse_any_flag}}" { if -F "#{!=:#{@dash_panel},system}" { send-keys -M } } { copy-mode -H ; send-keys -X select-line ; run-shell -d 0.3 ; send-keys -X copy-pipe-and-cancel } }
bind -n MouseUp1Pane if -F -t = "#{@sidebar}" "send-keys -M -t = ; $NO" { if -F "#{@sidebar_drag}" "$OUT" "send-keys -M -t =" }
bind -n MouseDragEnd1Pane if -F -t = "#{@sidebar}" "send-keys -M -t = ; $NO" { if -F "#{@sidebar_drag}" "$OUT" "send-keys -M -t =" }
# A drag in the reader bar copies as in any pane (copy mode), unless its program takes drags itself:
# tabrail-chat asks only for presses (the wheel, its buttons), so tmux would drop its drags
bind -n MouseDrag1Pane if -F -t = "#{&&:#{@sidebar_drag},#{!:#{@sidebar}}}" "$OUT" { if -F -t = "#{||:#{pane_in_mode},#{?#{@reader},#{||:#{mouse_button_flag},#{mouse_all_flag}},#{mouse_any_flag}}}" "send-keys -M -t =" "copy-mode -M -t =" }
%hidden SEL="$OFF ; select-pane -t ="   # -t =: the pane under the mouse, a todo corner too
bind -T copy-mode-vi MouseDown1Pane "$SEL" ; bind -T copy-mode MouseDown1Pane "$SEL"
bind -T copy-mode-vi MouseDragEnd1Pane if -F "#{@sidebar_drag}" "$OUT" "send-keys -X copy-pipe-and-cancel"
bind -T copy-mode MouseDragEnd1Pane if -F "#{@sidebar_drag}" "$OUT" "send-keys -X copy-pipe-and-cancel"
bind -n MouseDown1Border "$OFF ; select-pane -t =" ; bind -n MouseDrag1Border if -F "#{@sidebar_drag}" "$OUT" "resize-pane -M"
bind -n MouseDown1Status "$OFF ; switch-client -t ="
bind -n MouseDown1ScrollbarUp { run -C "#{@tabrail_no}" ; if -F -t = "#{pane_in_mode}" { send-keys -X page-up } { copy-mode -u } }
bind -n MouseDown1ScrollbarDown { run -C "#{@tabrail_no}" ; if -F -t = "#{pane_in_mode}" { send-keys -X page-down } { copy-mode -d } }
bind -n MouseDrag1ScrollbarSlider if -F "#{@sidebar_drag}" "$OUT" { if -F -t = "#{pane_in_mode}" { send-keys -X scroll-to-mouse } { copy-mode -S } }
# where tmux binds nothing
bind -n MouseDown1StatusLeft "$OFF" ; bind -n MouseDown1StatusRight "$OFF" ; bind -n MouseDown1StatusDefault "$OFF"
bind -n MouseDown1ScrollbarSlider "$OFF" ; bind -n MouseDown1Empty "$OFF"
bind -n SecondClick1Border "$OFF" ; bind -n SecondClick1Status "$OFF" ; bind -n SecondClick1StatusLeft "$OFF"
bind -n SecondClick1StatusRight "$OFF" ; bind -n SecondClick1StatusDefault "$OFF" ; bind -n SecondClick1Empty "$OFF"
bind -n SecondClick1ScrollbarUp "$OFF" ; bind -n SecondClick1ScrollbarDown "$OFF" ; bind -n SecondClick1ScrollbarSlider "$OFF"
bind -n TripleClick1Border "$OFF" ; bind -n TripleClick1Status "$OFF" ; bind -n TripleClick1StatusLeft "$OFF"
bind -n TripleClick1StatusRight "$OFF" ; bind -n TripleClick1StatusDefault "$OFF" ; bind -n TripleClick1Empty "$OFF"
bind -n TripleClick1ScrollbarUp "$OFF" ; bind -n TripleClick1ScrollbarDown "$OFF" ; bind -n TripleClick1ScrollbarSlider "$OFF"
bind -n MouseDrag1Status "$OUT" ; bind -n MouseDrag1StatusLeft "$OUT" ; bind -n MouseDrag1StatusRight "$OUT"
bind -n MouseDrag1StatusDefault "$OUT" ; bind -n MouseDrag1Empty "$OUT"
bind -n MouseDrag1ScrollbarUp "$OUT" ; bind -n MouseDrag1ScrollbarDown "$OUT"
bind -n MouseUp1Border "$OUT" ; bind -n MouseUp1Status "$OUT" ; bind -n MouseUp1StatusLeft "$OUT"
bind -n MouseUp1StatusRight "$OUT" ; bind -n MouseUp1StatusDefault "$OUT" ; bind -n MouseUp1Empty "$OUT"
bind -n MouseUp1ScrollbarSlider "$OUT" ; bind -n MouseUp1ScrollbarUp "$OUT" ; bind -n MouseUp1ScrollbarDown "$OUT"
bind -n MouseDragEnd1Border "$OUT" ; bind -n MouseDragEnd1Status "$OUT" ; bind -n MouseDragEnd1StatusLeft "$OUT"
bind -n MouseDragEnd1StatusRight "$OUT" ; bind -n MouseDragEnd1StatusDefault "$OUT" ; bind -n MouseDragEnd1Empty "$OUT"
bind -n MouseDragEnd1ScrollbarSlider "$OUT" ; bind -n MouseDragEnd1ScrollbarUp "$OUT" ; bind -n MouseDragEnd1ScrollbarDown "$OUT"

# The user's own mouse bindings, again after ours: a reload of tabrail alone would else replace them
if -F "#{@tabrail_mouse_after}" { source-file -F "#{@tabrail_mouse_after}" }
