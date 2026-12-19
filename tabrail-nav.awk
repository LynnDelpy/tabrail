# tabrail-nav's order and its move: lines `G depth name icon` (the groups file's tree) and `W session window dash group fold`
# (every window, fold the global @sidebar_fold); prints `select WINDOW`, `fold GROUP` or `msg TEXT`. The sidebar's rules: a group
# shows while it or a group below it holds a tab, a folded one hides its subgroups, Default is the last top-level group,
# a window whose group the file lacks is never drawn, the dashboard (@dash) is in no group.
BEGIN { ng = n = nl = 0 }   # an uninitialized subscript would be the empty string, not 0
$1 == "G" { name[ng] = $3; depth[ng++] = $2 + 0 }
$1 == "W" { n++; ses[n] = $2; id[n] = $3; dash[n] = $4; grp[n] = $5; fo[n] = $6 }
function msg(s) { print "msg\t" s; exit }
END {
  name[ng] = "Default"; depth[ng++] = 0
  for (i = 0; i < ng; i++) idx[name[i]] = i
  for (i = 1; i <= n; i++) if (id[i] == win) cur = i
  if (!cur) exit
  fold = fo[cur]
  none = (dash[cur] != "" && dash[cur] != "0") || !((grp[cur] == "" ? "Default" : grp[cur]) in idx)
  g = none ? "" : (grp[cur] == "" ? "Default" : grp[cur])
  for (i = 1; i <= n; i++) {       # the session's tabs by group, in window order
    if (ses[i] != ses[cur] || (dash[i] != "" && dash[i] != "0")) continue
    k = grp[i] == "" ? "Default" : grp[i]
    if (k in idx) tab[idx[k], ++cnt[idx[k]]] = id[i]
  }
  if (cmd == "fold") { if (none) msg("no group here"); print "fold\t" g; exit }
  if (cmd == "tab") {
    if (none) msg("no group here")
    for (p = 1; p <= cnt[idx[g]]; p++) if (tab[idx[g], p] == win) break
    q = p + dir
    if (q < 1) msg("first tab of " g)
    if (q > cnt[idx[g]]) msg("last tab of " g)
    print "select\t" tab[idx[g], q]; exit
  }
  split(fold, f, "|"); for (i in f) folded[f[i]] = 1
  for (i = 0; i < ng; ) {          # the groups the sidebar draws and unfolds, with a tab of their own: where a group key can land
    for (e = i + 1; e < ng && depth[e] > depth[i]; e++) ;
    shown = 0; for (j = i; j < e; j++) if (cnt[j] > 0) shown = 1
    if (shown && !(name[i] in folded) && cnt[i] > 0) land[++nl] = i
    i = (shown && !(name[i] in folded)) ? i + 1 : e
  }
  pos = none ? -1 : idx[g]; to = ""
  if (dir > 0) { for (k = 1; k <= nl; k++) if (land[k] > pos) { to = land[k]; break } }
  else if (pos >= 0) for (k = nl; k >= 1; k--) if (land[k] < pos) { to = land[k]; break }
  if (to == "") msg(dir > 0 ? (none ? "no group drawn" : "last group") : (none ? "no group here" : "first group"))
  print "select\t" tab[to, 1]
}
