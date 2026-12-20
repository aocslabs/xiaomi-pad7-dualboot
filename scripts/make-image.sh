#!/usr/bin/env bash
# Finish the customized root and write it as an ext4 image for the `linux` partition.
# usage (root, WSL): make-image.sh ROOT OUT.img [--dev-link PUBKEY]
set -euo pipefail
root=$(realpath -e "$1") out=$2 kit=$(cd "$(dirname "$0")/.." && pwd)
! findmnt -rno TARGET | grep -q "^$root/" || { echo "still mounted"; exit 1; }
if [[ ${3-} == --dev-link ]]; then
    install -Dm755 "$kit/devlink/uke-devlink" "$root/usr/local/sbin/uke-devlink"
    install -Dm644 "$kit/devlink/uke-devlink.service" "$root/etc/systemd/system/uke-devlink.service"
    install -Dm600 "$4" "$root/root/.ssh/authorized_keys"; chmod 700 "$root/root/.ssh"
    install -Dm600 /dev/stdin "$root/etc/ssh/sshd_config.d/10-uke-setup.conf" <<< $'PasswordAuthentication no\nKbdInteractiveAuthentication no\nPermitRootLogin prohibit-password'
    install -Dm644 /dev/stdin "$root/etc/systemd/system/serial-getty@ttyGS0.service.d/10-setup.conf" <<< $'[Service]\nExecStart=\nExecStart=-/usr/sbin/agetty --autologin root --keep-baud 115200 - vt100'
    chroot "$root" systemctl enable uke-devlink.service sshd.service serial-getty@ttyGS0.service
fi
mkdir -p "$root/var/log/journal"
if [[ ${3-} != --dev-link ]]; then   # a public image must not carry anybody's access, account or firmware
    bad=$(find "$root/root/.ssh" "$root/home" "$root/etc/NetworkManager/system-connections" "$root/var/lib/NetworkManager" \
              "$root/usr/local/sbin/uke-devlink" "$root/etc/systemd/system/uke-devlink.service" "$root/var/lib/uke-firmware" -mindepth 1 2>/dev/null
          find "$root/etc/ssh" -name 'ssh_host_*'; find "$root/var/log" "$root/root" -type f -size +0
          find "$root/usr/local/sbin/uke-devlink" "$root/etc/systemd/system/uke-devlink.service" 2>/dev/null
          awk -F: '$3 >= 1000 && $3 < 60000 { print "account " $1 }' "$root/etc/passwd"; awk -F: '$2 ~ /^\$/ { print "password " $1 }' "$root/etc/shadow"
          grep -v '^#' "$root/usr/share/aocsyslabs/firmware.tsv" | cut -f1 | while read -r f; do [[ ! -e $root$f ]] || echo "$f"; done
          ls -d "$root"/etc/systemd/system/*/sshd.service 2>/dev/null || true)
    [[ -z $bad ]] || { echo "not publishable:"; echo "$bad"; exit 1; }
    : > "$root/etc/machine-id"; rm -f "$root/var/lib/systemd/random-seed"
fi
uuid=$(sed -nE 's#^UUID=([0-9a-f-]{36}) / ext4 .*#\1#p' "$root/etc/fstab"); [[ ${#uuid} == 36 ]]
[[ $(find "$root"/{proc,sys,dev,run,tmp} -mindepth 1 | wc -l) == 0 ]] || { echo "runtime dirs not empty"; exit 1; }
setfiles -F -r "$root" "$root/etc/selinux/targeted/contexts/files/file_contexts" "$root" 2>&1 | tail -3
getfattr -n security.selinux --only-values "$root/usr/local/sbin/uke-slot"; echo
used=$(du -sxm --apparent-size "$root" | cut -f1); rm -f "$out"
mke2fs -q -F -t ext4 -b 4096 -L UKE_LINUX -U "$uuid" -m 1 -d "$root" "$out" $((used * 5 / 4 + 1024))M
e2fsck -fn "$out" | tail -2
debugfs -R "ea_list /usr/local/sbin/uke-slot" "$out" 2>/dev/null | head -2; debugfs -R "stat /etc/shadow" "$out" 2>/dev/null | head -4
ls -la "$out"
