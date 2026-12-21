#!/usr/bin/env bash
# Add Hyprland, Serpantinum, the boot menu and the dual-boot safety settings to an
# extracted aarch64 root. usage (as root in WSL): customize-root.sh ROOT SOURCE_TREE [SERPANTINUM.tgz]
# SERPANTINUM.tgz: the files build.sh installs, compiled on the tablet itself (13 minutes instead of 90 emulated).
# It may also hold our own Rust programs in usr/local/bin; they are then not compiled again.
# EDITION=fedora: KDE as Fedora ships it. Only the boot menu, hardware support and dual-boot safety are added.
set -euo pipefail
edition=${EDITION:-aocsyslabs}; [[ $edition == aocsyslabs || $edition == fedora ]]
prebuilt=${3:+$(realpath -e "$3")}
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

if [[ $edition == aocsyslabs ]]; then
in_root dnf -y copr enable nett00n/hyprland
in_root dnf -y install hyprland hyprland-guiutils quickshell hypridle hyprlock hyprpolkitagent xdg-desktop-portal-hyprland \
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
    xdg-user-dirs xwayland-satellite curl pciutils unzip fontconfig vernnobile-nunito-fonts
if [[ -n $prebuilt ]]; then
    tar xzf "$prebuilt" -C "$root" --no-same-owner
else
in_root dnf -y install cargo rust make gcc-c++ pkgconf-pkg-config pipewire-devel sqlite-devel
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
fi
fi

# Boot menu is compiled for the tablet inside its own root.
mkdir "$root/tmp/bootmenu" "$root/tmp/src"; cp "$kit"/bootmenu/* "$root/tmp/bootmenu/"
mount --bind "$src" "$root/tmp/src"
in_root dnf -y install gcc-c++ cairo-devel libdrm-devel libfdisk-devel zlib-devel openssl-devel systemd-devel
in_root env HW=/tmp/src/uke-linux-hardware-support/components/uke-boot/src bash /tmp/bootmenu/build.sh
umount "$root/tmp/src"
in_root dnf -y remove gcc-c++ cairo-devel libdrm-devel libfdisk-devel zlib-devel openssl-devel systemd-devel pipewire-devel sqlite-devel
install -Dm755 "$root/tmp/uke-bootmenu/uke-slot" "$root/usr/local/sbin/uke-slot"
install -Dm755 "$root/tmp/uke-bootmenu/uke-bootmenu" "$root/usr/local/sbin/uke-bootmenu"
install -Dm644 "$kit/bootmenu/uke-bootmenu.service" "$root/etc/systemd/system/uke-bootmenu.service"
in_root systemctl enable uke-bootmenu.service

if [[ $edition == aocsyslabs ]]; then
install -Dm755 -t "$root/usr/local/bin" "$kit/hypr/uke-rotate" "$kit/hypr/uke-power-key" "$kit/hypr/uke-shell"
install -Dm644 -t "$root/etc/skel/.config/hypr" "$kit/hypr/hyprland.lua" "$kit/hypr/hypridle.conf"
install -Dm644 "$kit/quickshell/panel/shell.qml" "$root/etc/skel/.config/quickshell/uke-panel/shell.qml"
install -Dm644 "$kit/quickshell/keyboard/shell.qml" "$root/etc/skel/.config/quickshell/uke-keyboard/shell.qml"
install -Dm644 /dev/stdin "$root/etc/systemd/logind.conf.d/50-uke-power.conf" <<< $'[Login]\nHandlePowerKey=ignore'

fi

# Project Aocsyslabs: name, fastfetch, boot splash. Fedora's own logos are trademarks, so they leave the image.
share=$root/usr/share/aocsyslabs; mkdir -p "$share"
install -Dm755 "$kit/scripts/uke-cek.sh" "$root/usr/local/bin/uke-cek"
install -Dm755 "$kit/scripts/uke-uji-tulis.sh" "$root/usr/local/bin/uke-uji-tulis"
in_root dnf -y swap fedora-logos generic-logos
rm -f "$root/etc/os-release"; install -m644 "$kit/branding/os-release" "$root/etc/os-release"
{ printf '$1'; cat "$kit/branding/logo-blok.txt"; } > "$share/logo.txt"
install -Dm644 "$kit/branding/fastfetch.jsonc" "$root/etc/xdg/fastfetch/config.jsonc"
install -Dm644 "$kit/branding/logo.svg" "$root/usr/share/icons/hicolor/scalable/apps/aocsyslabs.svg"
install -m644 "$kit"/branding/splash/*.png "$root/usr/share/plymouth/themes/senemos-uke/"
# Kept here as well, so that uke-pulihkan can put them back after every dnf transaction
install -m644 "$kit/branding/os-release" "$share/os-release"; install -Dm644 -t "$share/splash" "$kit"/branding/splash/*.png
in_root dnf -y install libdnf5-plugin-actions
install -Dm755 "$kit/scripts/uke-pulihkan" "$root/usr/local/sbin/uke-pulihkan"
# Every app usable with a finger: apps whose toolkit ignores touch on Wayland start through XWayland
install -Dm755 -t "$root/usr/local/bin" "$kit/sentuh/uke-sentuh" "$kit/sentuh/uke-x11"
install -Dm644 -t "$root/etc/systemd/user" "$kit/sentuh/uke-sentuh.path" "$kit/sentuh/uke-sentuh.service"
in_root systemctl --global enable uke-sentuh.path uke-sentuh.service
in_root dnf -y install xwayland-satellite
install -Dm644 "$kit/scripts/aocsyslabs.actions" "$root/etc/dnf/libdnf5-plugins/actions.d/aocsyslabs.actions"

if [[ $edition == aocsyslabs ]]; then
# KDE theme and memory settings; each user applies the look once with uke-kde-rice, which the first KDE login runs.
in_root dnf -y install papirus-icon-theme papirus-icon-theme-dark python3 cosmic-monitor xdg-dbus-proxy alacritty clamav clamav-freshclam strace bubblewrap
# AocStore replaces Discover. Plain `dnf remove` would take Dolphin, Bluetooth and KDE Connect along.
in_root bash -c 'd=$(rpm -qa "plasma-discover*"); [[ -z $d ]] || rpm -e --nodeps $d; sed -i "/^excludepkgs=/{/plasma-discover/!s/$/,plasma-discover*/}" /etc/dnf/dnf.conf'
# Rustyard: the exact package in sources.lock (the hash is its SHA-256)
read -r url hash < <(awk '$1 == "rustyard" { print $2, $3 }' "$kit/sources.lock")
curl -fsSL --proto '=https' "$url" -o "$root/tmp/rustyard.rpm"; sha256sum -c <<< "$hash  $root/tmp/rustyard.rpm"
in_root dnf -y install /tmp/rustyard.rpm
install -Dm755 "$kit/keamanan/uke-pindai" "$root/usr/local/bin/uke-pindai"
install -Dm644 "$kit/terminal/alacritty.toml" "$root/etc/alacritty/alacritty.toml"
mkdir "$root/tmp/kt"; cp -r "$kit/kde" "$kit/branding" "$root/tmp/kt/"
in_root python3 /tmp/kt/kde/buat-tema.py /tmp/kt/tema; in_root bash /tmp/kt/kde/pasang-tema.sh /tmp/kt/tema; rm -rf "$root/tmp/kt"
install -Dm755 "$kit/kde/uke-kde-baterai" "$root/usr/local/bin/uke-kde-baterai"
install -Dm644 "$kit/kde/uke-kde-rice.desktop" "$root/etc/skel/.config/autostart/uke-kde-rice.desktop"

# Light shell (Rust) and terminal
in_root dnf -y install cargo rust fish zoxide eza bat fzf mako
if [[ ! -x $root/usr/local/bin/aocstore ]]; then
for app in ringan pengaturan; do
    mkdir "$root/tmp/$app"; cp -r "$kit/$app"/{Cargo.toml,Cargo.lock,src} "$root/tmp/$app/"
    in_root env CARGO_HOME=/tmp/cargo cargo build --release --locked --manifest-path "/tmp/$app/Cargo.toml"
    for b in uke-$app uke-keyboard aocstore; do if [[ -e $root/tmp/$app/target/release/$b ]]; then install -Dm755 "$root/tmp/$app/target/release/$b" "$root/usr/local/bin/$b"; fi; done
done
# pengaturan shares a source file with ringan, so both stay until here
rm -rf "$root/tmp/cargo" "$root/tmp/ringan" "$root/tmp/pengaturan"
fi
# Ready for programming. RSCode and Claude Code belong to a user: `uke-coding` fetches them.
in_root dnf -y install gcc-c++ clang clang-tools-extra lld lldb gdb cmake ninja-build meson golang nodejs nodejs-npm java-latest-openjdk-devel \
    python3-pip python3-devel python3-virtualenv rust cargo rustfmt clippy rust-analyzer rust-src ruby php-cli lua zig sqlite git-lfs gh jq shellcheck
install -Dm755 "$kit/terminal/uke-coding" "$root/usr/local/bin/uke-coding"
install -Dm644 -t "$root/usr/local/share/applications" "$kit"/pengaturan/*.desktop
install -Dm755 "$kit/hemat/uke-lega" "$root/usr/local/bin/uke-lega"
install -Dm644 "$kit/hemat/uke-lega.service" "$root/etc/systemd/user/uke-lega.service"; in_root systemctl --global enable uke-lega.service
install -Dm755 "$kit/ringan/uke-keyboard-kde" "$root/usr/local/bin/uke-keyboard-kde"
install -Dm644 "$kit/ringan/uke-keyboard.desktop" "$root/usr/local/share/applications/uke-keyboard.desktop"
sed -i "s#^InputMethod=.*#InputMethod=/usr/local/share/applications/uke-keyboard.desktop#" "$root/etc/xdg/kwinrc"
install -Dm755 "$kit/hemat/uke-lonjakan" "$root/usr/local/bin/uke-lonjakan"
mkdir "$root/tmp/hemat"; cp "$kit/hemat/pasang-batas.sh" "$root/tmp/hemat/"; in_root bash /tmp/hemat/pasang-batas.sh; rm -rf "$root/tmp/hemat"
install -Dm755 "$kit/ringan/uke-hemat" "$root/usr/local/sbin/uke-hemat"
install -Dm755 "$kit/ringan/uke-dorong" "$root/usr/local/sbin/uke-dorong"
install -Dm644 "$kit/ringan/uke-hemat.service" "$root/etc/systemd/system/uke-hemat.service"
install -Dm644 "$kit/ringan/user-hemat.conf" "$root/etc/systemd/system/user@.service.d/60-uke-hemat.conf"
install -Dm755 "$kit/terminal/uke-blur" "$root/usr/local/bin/uke-blur"
# Icons in the prompt, as in end-4's dots: Nerd Fonts' symbols, the exact release in sources.lock
read -r url hash < <(awk '$1 == "nerd-fonts-symbols" { print $2, $3 }' "$kit/sources.lock")
curl -fsSL --proto '=https' "$url" -o "$root/tmp/symbols.tar.xz"; sha256sum -c <<< "$hash  $root/tmp/symbols.tar.xz"
mkdir -p "$root/usr/local/share/fonts/nerd-symbols"; tar xJf "$root/tmp/symbols.tar.xz" -C "$root/usr/local/share/fonts/nerd-symbols" --wildcards '*.ttf' LICENSE; rm "$root/tmp/symbols.tar.xz"
in_root fc-cache -f /usr/local/share/fonts > /dev/null
install -Dm755 "$kit/terminal/uke-benahi" "$root/usr/local/bin/uke-benahi"
install -Dm644 "$kit/terminal/aocsyslabs.fish" "$root/etc/fish/conf.d/aocsyslabs.fish"
install -Dm644 "$kit/terminal/foot.ini" "$root/etc/xdg/foot/foot.ini"

# mako belongs to the light shell, which starts it itself; over D-Bus it would take the notifications away from KDE
ln -sfn /dev/null "$root/etc/systemd/user/mako.service"
fi

# Xiaomi's firmware may not be redistributed: take it out, Linux copies it from the tablet on first start.
install -m644 "$kit/firmware/firmware.tsv" "$share/firmware.tsv"
install -Dm755 "$kit/firmware/uke-firmware-import" "$root/usr/local/sbin/uke-firmware-import"
install -Dm644 "$kit/firmware/uke-firmware-import.service" "$root/etc/systemd/system/uke-firmware-import.service"
in_root systemctl enable uke-firmware-import.service
grep -v '^#' "$share/firmware.tsv" | cut -f1 | while read -r f; do rm -f "$root$f"; done
rm -rf "$root"/var/cache/uke-speaker-runtime/* "$root"/usr/lib/firmware/*/qcom/uke/*.mbn

# Android owns boot_a: nothing in Linux may stage a kernel into the inactive slot,
# and versions only move when the user asks.
for u in uke-userdata-stage uke-userdata-accept uke-userdata-fallback; do ln -sfn /dev/null "$root/etc/systemd/system/$u.service"; done
for u in dnf-automatic.timer dnf5-automatic.timer packagekit-offline-update.service; do ln -sfn /dev/null "$root/etc/systemd/system/$u"; done
in_root /usr/local/bin/uke-sentuh scan --sistem
in_root dnf clean all > /dev/null; rm -f "$root/root/.bash_history" "$root"/var/log/dnf5.log*
echo "customized"
