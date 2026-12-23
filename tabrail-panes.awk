# The verdict of tabrail-panes: stdin is one line per pane of the window (id, sidebar, reader, slot, corner, left, top, width, height,
# the window's @dash and whether it is zoomed, tab-separated, in the window's order), act and pane are the action and the pane the key came from. Prints one
# line, `verb TAB argument`: msg TEXT, split PANE, kill PANE (then select PANE2: the one that takes the keyboard), select PANE; nothing for
# a window with no content pane. A content pane is none of the sidebar, the reader bar, a slot and a corner.
BEGIN { FS = "\t" }
$10 != "" && $10 != "0" { dash = 1 }                                   # as tmux reads the option in a format
$11 == "1" { zoom = 1 }                                                # the zoomed pane reports the whole window
$2 == "1" || $3 == "1" || $4 == "1" || $5 == "1" { next }
{ n++; id[n] = $1; x[n] = $6; y[n] = $7; w[n] = $8; h[n] = $9; if ($1 == pane) cur = n }
function lap(a, la, b, lb) { return (a + la < b + lb ? a + la : b + lb) - (a > b ? a : b) }   # the cells two spans share
END {
  if (dash) { print "msg\tthe dashboard is not split"; exit }
  if (!n) exit
  if (act ~ /^split/) { print "split\t" id[cur ? cur : 1]; exit }
  if (!cur && act != "close") { print "select\t" id[1]; exit }      # the keyboard was in the sidebar or the like: back to the work
  if (!cur) { print "msg\tno work pane has the keyboard"; exit }
  if (act == "close") {
    if (n < 2) { print "msg\tthe last pane: close the tab instead"; exit }
    keep = cur > 1 ? cur - 1 : 2                                     # the keyboard goes to the pane before it, else the one after
    print "kill\t" id[cur] "\t" id[keep]; exit
  }
  if (zoom) { print "msg\tthe tab is zoomed"; exit }                 # the places of its panes are not where they show
  best = 0                                                           # the nearest pane that way sharing rows or columns, then the most shared
  for (i = 1; i <= n; i++) {
    if (i == cur) continue
    if (act == "left") { gap = x[cur] - (x[i] + w[i]); ov = lap(y[cur], h[cur], y[i], h[i]) }
    else if (act == "right") { gap = x[i] - (x[cur] + w[cur]); ov = lap(y[cur], h[cur], y[i], h[i]) }
    else if (act == "up") { gap = y[cur] - (y[i] + h[i]); ov = lap(x[cur], w[cur], x[i], w[i]) }
    else { gap = y[i] - (y[cur] + h[cur]); ov = lap(x[cur], w[cur], x[i], w[i]) }
    if (gap < 0 || ov <= 0) continue
    if (!best || gap < bg || (gap == bg && ov > bo)) { best = i; bg = gap; bo = ov }
  }
  if (best) print "select\t" id[best]
  else print "msg\tno pane " (act == "up" ? "above" : act == "down" ? "below" : "to the " act)
}
