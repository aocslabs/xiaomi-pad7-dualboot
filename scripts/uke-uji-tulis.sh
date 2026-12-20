#!/usr/bin/env bash
# Write random files in parallel, drop caches, read back, compare. usage: uke-uji-tulis [ROUNDS] [GiB per file]
set -u; r=${1:-3} g=${2:-1} d=/var/tmp/uji; mkdir -p $d; bad=0
for ((i=1;i<=r;i++)); do
  t=$SECONDS
  for j in 1 2 3 4; do ( head -c $((g<<30)) /dev/urandom | tee >(sha256sum | cut -c1-64 > $d/$j.want) > $d/$j; sync $d/$j ) & done; wait; sleep 1; w=$((SECONDS-t)); t=$SECONDS
  sync; echo 3 > /proc/sys/vm/drop_caches
  for j in 1 2 3 4; do ( [[ $(stat -c %s $d/$j) == $((g<<30)) && $(sha256sum < $d/$j | cut -c1-64) == $(cat $d/$j.want) ]] || touch $d/bad ) & done; wait
  [[ -e $d/bad ]] && bad=1; echo "putaran $i: tulis+sync ${w}s, baca $((SECONDS-t))s, rusak=$bad"
done
rm -rf $d; echo "OCS/IO error: $(journalctl -k -b | grep -ciE 'ocs error|i/o error|ufshcd.*(abort|reset|timeout)'), root: $(findmnt -no OPTIONS / | cut -d, -f1)"; exit $bad
