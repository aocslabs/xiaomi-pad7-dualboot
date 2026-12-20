#!/usr/bin/env bash
# Add Hyprland, Serpantinum, the boot menu and the dual-boot safety settings to an
# extracted aarch64 root. usage (as root in WSL): customize-root.sh ROOT SOURCE_TREE
set -euo pipefail
root=$(realpath -e "$1") src=$(realpath -e "$2") kit=$(cd "$(dirname "$0")/.." && pwd)
[[ $root != / && -f $root/etc/fedora-release && -f $root/usr/bin/dnf ]]
for m in proc sys dev; do mount --rbind --make-rslave /$m "$root/$m"; done
mount -t tmpfs tmpfs "$root/run"; mount -t tmpfs tmpfs "$root/tmp"
resolv=$(readlink "$root/etc/resolv.conf" || true); rm -f "$root/etc/resolv.conf"; cp -L /etc/resolv.conf "$root/etc/resolv.conf"
cleanup() {
    rm -f "$root/etc/resolv.conf"; [[ -z $resolv ]] || ln -s "$resolv" "$root/etc/resolv.conf"
    for m in tmp run dev sys proc; do umount -R "$root/$m" || umount -Rl "$root/$m"; done
}
trap cleanup EXIT
in_root() { chroot "$root" /usr/bin/env -i HOME=/root LANG=C.UTF-8 PATH=/usr/bin:/usr/sbin "$@"; }

in_root dnf -y copr enable nett00n/hyprland
in_root dnf -y install hyprland quickshell hypridle hyprlock hyprpolkitagent xdg-desktop-portal-hyprland \
    foot wtype jq brightnessctl iio-sensor-proxy blueman NetworkManager-tui google-noto-sans-fonts wireplumber \
    mesa-demos libcamera-tools vulkan-tools upower
in_root rpm -q hyprland quickshell
# Serpantinum needs Quickshell 0.3+; Fedora's own build is older, the COPR one is not.
in_root rpm -q --qf '%{version}\n' quickshell | awk -F. '$1 > 0 || $2 >= 3 { ok = 1 } END { exit !ok }'

# Serpantinum: what its Fedora installer pulls in, minus satty, gpu-screen-recorder and
# fontawesome, which Fedora does not build for aarch64 (screenshot editing, screen recording).
in_root dnf -y install kitty zbar tesseract tesseract-langpack-eng wl-clipboard qt6-qtmultimedia qt6-qtwayland \
    qt6-qtsvg qt6-qtdeclarative qt6ct ddcutil bluez NetworkManager pipewire pipewire-pulseaudio pipewire-alsa \
    pipewire-utils pulseaudio-libs python3 ImageMagick file ffmpeg-free fastfetch grim playerctl wf-recorder \
    xdg-desktop-portal-gtk power-profiles-daemon adwaita-icon-theme adw-gtk3-theme jetbrains-mono-fonts \
    xdg-user-dirs xwayland-satellite curl pciutils unzip fontconfig \
    cargo rust make gcc-c++ pkgconf-pkg-config pipewire-devel sqlite-devel
work=$root/var/tmp/uke-serpantinum; rm -rf "$work"; mkdir -p "$work/src"
for name in serpantinum serpantinum-core serpantinum-gamma serpantinum-audio matugen; do
    read -r url commit < <(awk -v n="$name" '$1 == n { print $2, $3 }' "$kit/sources.lock")
    git init -q "$work/src/$name"
    git -C "$work/src/$name" fetch -q --depth 1 "$url" "$commit"
    git -C "$work/src/$name" checkout -q FETCH_HEAD
done
cp -r "$kit/serpantinum" "$work/kit"
in_root env CARGO_HOME=/var/tmp/uke-serpantinum/cargo CARGO_TARGET_DIR=/var/tmp/uke-serpantinum/target \
    bash /var/tmp/uke-serpantinum/kit/build.sh /var/tmp/uke-serpantinum/src
rm -rf "$work"; in_root dnf -y remove cargo rust

# Boot menu is compiled for the tablet inside its own root.
mkdir "$root/tmp/bootmenu" "$root/tmp/src"; cp "$kit"/bootmenu/* "$root/tmp/bootmenu/"
mount --bind "$src" "$root/tmp/src"
in_root dnf -y install gcc-c++ cairo-devel libdrm-devel libfdisk-devel zlib-devel openssl-devel systemd-devel
in_root env HW=/tmp/src/uke-linux-hardware-support/components/uke-boot/src bash /tmp/bootmenu/build.sh
umount "$root/tmp/src"
install -Dm755 "$root/tmp/uke-bootmenu/uke-slot" "$root/usr/local/sbin/uke-slot"
install -Dm755 "$root/tmp/uke-bootmenu/uke-bootmenu" "$root/usr/local/sbin/uke-bootmenu"
install -Dm644 "$kit/bootmenu/uke-bootmenu.service" "$root/etc/systemd/system/uke-bootmenu.service"
in_root systemctl enable uke-bootmenu.service

install -Dm755 -t "$root/usr/local/bin" "$kit/hypr/uke-rotate" "$kit/hypr/uke-power-key" "$kit/hypr/uke-shell"
install -Dm755 "$kit/scripts/uke-cek.sh" "$root/usr/local/bin/uke-cek"
install -Dm755 "$kit/scripts/uke-uji-tulis.sh" "$root/usr/local/bin/uke-uji-tulis"
install -Dm644 -t "$root/etc/skel/.config/hypr" "$kit/hypr/hyprland.lua" "$kit/hypr/hypridle.conf"
install -Dm644 "$kit/quickshell/panel/shell.qml" "$root/etc/skel/.config/quickshell/uke-panel/shell.qml"
install -Dm644 "$kit/quickshell/keyboard/shell.qml" "$root/etc/skel/.config/quickshell/uke-keyboard/shell.qml"
install -Dm644 /dev/stdin "$root/etc/systemd/logind.conf.d/50-uke-power.conf" <<< $'[Login]\nHandlePowerKey=ignore'

# Android owns boot_a: nothing in Linux may stage a kernel into the inactive slot,
# and versions only move when the user asks.
for u in uke-userdata-stage uke-userdata-accept uke-userdata-fallback; do ln -sfn /dev/null "$root/etc/systemd/system/$u.service"; done
for u in dnf-automatic.timer dnf5-automatic.timer packagekit-offline-update.service; do ln -sfn /dev/null "$root/etc/systemd/system/$u"; done
rm -f "$root/root/.bash_history"; in_root dnf clean all > /dev/null
echo "customized"
