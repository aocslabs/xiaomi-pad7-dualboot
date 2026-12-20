#!/usr/bin/env bash
# Keep automatic work from taking over the tablet. usage (root, on the tablet or in its root): pasang-batas.sh
set -euo pipefail
unit() { mkdir -p "/etc/systemd/system/$1.d"; printf '%s\n' "${@:2}" > "/etc/systemd/system/$1.d/50-batas.conf"; }
# Package work, also when a store starts it: two cores at most, and only what nobody else wants
for s in packagekit dnf-makecache; do unit $s.service '[Service]' 'CPUQuota=200%' 'CPUWeight=5' 'IOWeight=5' 'MemoryHigh=500M' 'Nice=15'; done
# A program that crashes in a loop must not fill the disk or the processor with dumps
mkdir -p /etc/systemd/coredump.conf.d; printf '[Coredump]\nMaxUse=100M\nProcessSizeMax=512M\n' > /etc/systemd/coredump.conf.d/50-batas.conf
unit systemd-coredump@.service '[Service]' 'CPUQuota=50%' 'Nice=19'
# Nothing here has RAID, and package lists are fetched when a store or dnf asks for them
for t in raid-check.timer dnf-makecache.timer; do ln -sfn /dev/null "/etc/systemd/system/$t"; done
if command -v restorecon > /dev/null; then restorecon -R /etc/systemd 2> /dev/null || true; fi
