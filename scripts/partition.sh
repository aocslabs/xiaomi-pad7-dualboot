#!/usr/bin/env bash
# Write the planned GPT. Android data is unreadable afterwards: flash the ROM next.
# usage: partition.sh BACKUP_DIR PLAN_DIR ERASE-ANDROID-DATA
set -euo pipefail
export MSYS_NO_PATHCONV=1
command -v cygpath > /dev/null || cygpath() { echo "$2"; }   # only Git Bash has it and needs it
bak=$1 plan=$2; [[ ${3-} == ERASE-ANDROID-DATA ]]
root() { adb shell "su -c '$1'" | tr -d '\r'; }
hash() { sha256sum < "$1" | cut -d' ' -f1; }
[[ $(root 'getprop ro.product.device') == uke ]]
bytes=$(root 'blockdev --getsize64 /dev/block/sda'); [[ $bytes == $(cat "$bak/sda.bytes") ]]
tail=$((bytes / 4096 - 5))
read_hash() { root "dd if=/dev/block/sda bs=4096 skip=$1 count=$2 2>/dev/null | sha256sum" | cut -d' ' -f1; }
# The tablet must still hold exactly the table that was backed up and planned.
[[ $(read_hash 0 6) == $(hash "$bak/sda-head.bin") && $(read_hash $tail 5) == $(hash "$bak/sda-tail.bin") ]]
[[ $(stat -c %s "$plan/new-head.bin") == 24576 && $(stat -c %s "$plan/new-tail.bin") == 20480 ]]
for f in head tail; do
    adb push "$(cygpath -w "$plan/new-$f.bin")" /data/local/tmp/ > /dev/null
    [[ $(root "sha256sum /data/local/tmp/new-$f.bin" | cut -d' ' -f1) == $(hash "$plan/new-$f.bin") ]]
done
put() { # NAME SEEK COUNT; roll back both copies if the readback differs
    root "dd if=/data/local/tmp/new-$1.bin of=/dev/block/sda bs=4096 seek=$2 conv=notrunc,fsync 2>/dev/null; sync" || true
    [[ $(read_hash "$2" "$3") == $(hash "$plan/new-$1.bin") ]] && return
    echo "READBACK FAILED ($1), restoring the old table"
    for f in tail:$tail head:0; do
        adb push "$(cygpath -w "$bak/sda-${f%:*}.bin")" /data/local/tmp/old.bin > /dev/null
        root "dd if=/data/local/tmp/old.bin of=/dev/block/sda bs=4096 seek=${f#*:} conv=notrunc,fsync 2>/dev/null; sync"
    done
    [[ $(read_hash 0 6) == $(hash "$bak/sda-head.bin") && $(read_hash $tail 5) == $(hash "$bak/sda-tail.bin") ]] && echo restored || echo "RESTORE FAILED: do not reboot"
    exit 1
}
put tail $tail 5   # backup copy first: the primary stays valid until this one is verified
put head 0 6
echo "GPT written and verified"
