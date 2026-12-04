# tabrail's left-button keys with shift, meta or ctrl held, sourced by tabrail-mouse.tmux once the
# mark's commands are in @tabrail_out and @tabrail_no. tmux 3.8 binds no modified release at all and
# only some modified drags (M-MouseDrag1Pane and -Border move a pane, C-MouseDrag1Pane and -Empty open
# one, C-MouseDown1Status swaps a window), so a modifier pressed mid-drag would hand the moves to that
# overlay, and a drag let go with one down would end nowhere. Each key gets the mark's treatment: OUT
# outside a sidebar, the event itself over one -- src/input.rs masks the bits off a move and a release,
# so the ghost follows the pointer and the release still drops the tab. Where the mark is unset each
# does what tmux 3.8 does there, which for most of these is nothing.
%hidden OUT="run -C '#{@tabrail_out}'"
%hidden OFF="run -C '#{@tabrail_no}'"
%hidden NO='set -gu @sidebar_drag'   # a release the sidebar is handed: its own click ends the drag,
                                     # and a redraw would race that click to the frame it acts on
# over a pane, the plain key's two branches
bind -n S-MouseUp1Pane if -F -t = "#{@sidebar}" "send-keys -M -t = ; $NO" { if -F "#{@sidebar_drag}" "$OUT" "send-keys -M -t =" }
bind -n M-MouseUp1Pane if -F -t = "#{@sidebar}" "send-keys -M -t = ; $NO" { if -F "#{@sidebar_drag}" "$OUT" "send-keys -M -t =" }
bind -n C-MouseUp1Pane if -F -t = "#{@sidebar}" "send-keys -M -t = ; $NO" { if -F "#{@sidebar_drag}" "$OUT" "send-keys -M -t =" }
bind -n S-MouseDragEnd1Pane if -F -t = "#{@sidebar}" "send-keys -M -t = ; $NO" { if -F "#{@sidebar_drag}" "$OUT" "send-keys -M -t =" }
bind -n M-MouseDragEnd1Pane if -F -t = "#{@sidebar}" "send-keys -M -t = ; $NO" { if -F "#{@sidebar_drag}" "$OUT" "send-keys -M -t =" }
bind -n C-MouseDragEnd1Pane if -F -t = "#{@sidebar}" "send-keys -M -t = ; $NO" { if -F "#{@sidebar_drag}" "$OUT" "send-keys -M -t =" }
# tmux's own modified drags and its ctrl press on the status line
bind -n M-MouseDrag1Pane if -F -t = "#{&&:#{@sidebar_drag},#{!:#{@sidebar}}}" "$OUT" { if -F -t = "#{@sidebar}" "send-keys -M -t =" "move-pane -M" }
bind -n C-MouseDrag1Pane if -F -t = "#{&&:#{@sidebar_drag},#{!:#{@sidebar}}}" "$OUT" { if -F -t = "#{@sidebar}" "send-keys -M -t =" "new-pane -M" }
bind -n M-MouseDrag1Border if -F "#{@sidebar_drag}" "$OUT" "move-pane -M" ; bind -n C-MouseDrag1Empty if -F "#{@sidebar_drag}" "$OUT" "new-pane -M"
bind -n C-MouseDown1Status "$OFF ; swap-window -t @"
# a modified release at every other location tmux names, as the plain ones
bind -n S-MouseUp1Border "$OUT" ; bind -n M-MouseUp1Border "$OUT" ; bind -n C-MouseUp1Border "$OUT"
bind -n S-MouseUp1Status "$OUT" ; bind -n M-MouseUp1Status "$OUT" ; bind -n C-MouseUp1Status "$OUT"
bind -n S-MouseUp1StatusLeft "$OUT" ; bind -n M-MouseUp1StatusLeft "$OUT" ; bind -n C-MouseUp1StatusLeft "$OUT"
bind -n S-MouseUp1StatusRight "$OUT" ; bind -n M-MouseUp1StatusRight "$OUT" ; bind -n C-MouseUp1StatusRight "$OUT"
bind -n S-MouseUp1StatusDefault "$OUT" ; bind -n M-MouseUp1StatusDefault "$OUT" ; bind -n C-MouseUp1StatusDefault "$OUT"
bind -n S-MouseUp1Empty "$OUT" ; bind -n M-MouseUp1Empty "$OUT" ; bind -n C-MouseUp1Empty "$OUT"
bind -n S-MouseUp1ScrollbarSlider "$OUT" ; bind -n M-MouseUp1ScrollbarSlider "$OUT" ; bind -n C-MouseUp1ScrollbarSlider "$OUT"
bind -n S-MouseUp1ScrollbarUp "$OUT" ; bind -n M-MouseUp1ScrollbarUp "$OUT" ; bind -n C-MouseUp1ScrollbarUp "$OUT"
bind -n S-MouseUp1ScrollbarDown "$OUT" ; bind -n M-MouseUp1ScrollbarDown "$OUT" ; bind -n C-MouseUp1ScrollbarDown "$OUT"
bind -n S-MouseDragEnd1Border "$OUT" ; bind -n M-MouseDragEnd1Border "$OUT" ; bind -n C-MouseDragEnd1Border "$OUT"
bind -n S-MouseDragEnd1Status "$OUT" ; bind -n M-MouseDragEnd1Status "$OUT" ; bind -n C-MouseDragEnd1Status "$OUT"
bind -n S-MouseDragEnd1StatusLeft "$OUT" ; bind -n M-MouseDragEnd1StatusLeft "$OUT" ; bind -n C-MouseDragEnd1StatusLeft "$OUT"
bind -n S-MouseDragEnd1StatusRight "$OUT" ; bind -n M-MouseDragEnd1StatusRight "$OUT" ; bind -n C-MouseDragEnd1StatusRight "$OUT"
bind -n S-MouseDragEnd1StatusDefault "$OUT" ; bind -n M-MouseDragEnd1StatusDefault "$OUT" ; bind -n C-MouseDragEnd1StatusDefault "$OUT"
bind -n S-MouseDragEnd1Empty "$OUT" ; bind -n M-MouseDragEnd1Empty "$OUT" ; bind -n C-MouseDragEnd1Empty "$OUT"
bind -n S-MouseDragEnd1ScrollbarSlider "$OUT" ; bind -n M-MouseDragEnd1ScrollbarSlider "$OUT" ; bind -n C-MouseDragEnd1ScrollbarSlider "$OUT"
bind -n S-MouseDragEnd1ScrollbarUp "$OUT" ; bind -n M-MouseDragEnd1ScrollbarUp "$OUT" ; bind -n C-MouseDragEnd1ScrollbarUp "$OUT"
bind -n S-MouseDragEnd1ScrollbarDown "$OUT" ; bind -n M-MouseDragEnd1ScrollbarDown "$OUT" ; bind -n C-MouseDragEnd1ScrollbarDown "$OUT"
# a modified drag there: tmux binds none of these and no pane is under the pointer to take it
bind -n S-MouseDrag1Border "$OUT" ; bind -n C-MouseDrag1Border "$OUT"
bind -n S-MouseDrag1Status "$OUT" ; bind -n M-MouseDrag1Status "$OUT" ; bind -n C-MouseDrag1Status "$OUT"
bind -n S-MouseDrag1StatusLeft "$OUT" ; bind -n M-MouseDrag1StatusLeft "$OUT" ; bind -n C-MouseDrag1StatusLeft "$OUT"
bind -n S-MouseDrag1StatusRight "$OUT" ; bind -n M-MouseDrag1StatusRight "$OUT" ; bind -n C-MouseDrag1StatusRight "$OUT"
bind -n S-MouseDrag1StatusDefault "$OUT" ; bind -n M-MouseDrag1StatusDefault "$OUT" ; bind -n C-MouseDrag1StatusDefault "$OUT"
bind -n S-MouseDrag1Empty "$OUT" ; bind -n M-MouseDrag1Empty "$OUT"
bind -n S-MouseDrag1ScrollbarSlider "$OUT" ; bind -n M-MouseDrag1ScrollbarSlider "$OUT" ; bind -n C-MouseDrag1ScrollbarSlider "$OUT"
bind -n S-MouseDrag1ScrollbarUp "$OUT" ; bind -n M-MouseDrag1ScrollbarUp "$OUT" ; bind -n C-MouseDrag1ScrollbarUp "$OUT"
bind -n S-MouseDrag1ScrollbarDown "$OUT" ; bind -n M-MouseDrag1ScrollbarDown "$OUT" ; bind -n C-MouseDrag1ScrollbarDown "$OUT"
