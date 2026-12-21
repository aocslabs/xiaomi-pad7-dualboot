#!/bin/bash
# Finger test for apps, run inside an off-screen KWin with the example `sentuh` (ringan/examples) installed as
# uke-sentuh-uji, and a .desktop for it granting org_kde_kwin_fake_input in that KWin only. Lines in /tmp/ua/ketuk:
#   name|command|X Y (tap) or g:X:Y:X2:Y2 (swipe) ...   -> /tmp/ua/k-NAME-N.png after each touch
# inside the test KWin: for each line "name|command|x y [x y...]": open it alone, picture, finger tap, picture
while IFS='|' read name cmd pts; do
  n=$(echo $name | tr ' ' _); UJI_KETUK=1 setsid bash -c "exec $cmd" >/dev/null 2>&1 & app=$!; sleep ${TUNGGU:-8}
  spectacle -b -n -f -o /tmp/ua/k-$n-0.png >/dev/null 2>&1; k=1; set -- $pts
  while [ $# -ge 1 ]; do case $1 in g:*) IFS=: read _ a b c d <<< "$1"; uke-sentuh-uji $a $b $c $d; shift;; *) uke-sentuh-uji $1 $2; shift 2;; esac; sleep 1.5; spectacle -b -n -f -o /tmp/ua/k-$n-$k.png >/dev/null 2>&1; k=$((k+1)); done
  kill -- -$app 2>/dev/null; sleep 1; kill -9 -- -$app 2>/dev/null
  for p in $(pgrep -u $UID); do [ $p = $$ ] && continue; tr '\0' '\n' < /proc/$p/environ 2>/dev/null | grep -qx "UJI_KETUK=1" && kill -9 $p 2>/dev/null; done; sleep 1
done < /tmp/ua/ketuk
