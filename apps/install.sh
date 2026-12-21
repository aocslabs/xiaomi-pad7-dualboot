#!/usr/bin/env bash
# Install uke-app and the KDE/Hyprland app tuning. Two uses:
#   on the tablet, now:        sudo bash apps/install.sh
#   while building the image:  apps/install.sh ROOT   (called by scripts/customize-root.sh)
set -euo pipefail
root=${1:-/}
here=$(cd "$(dirname "$0")" && pwd)
[[ $EUID -eq 0 ]] || { echo "jalankan dengan sudo" >&2; exit 1; }

install -Dm755 "$here/uke-app" "$root/usr/local/bin/uke-app"
[[ -f $root/etc/uke/apps.conf ]] || install -Dm644 "$here/apps.conf" "$root/etc/uke/apps.conf"
install -Dm644 "$here/uke-app.desktop" "$root/etc/xdg/autostart/uke-app.desktop"
install -Dm644 "$here/environment.conf" "$root/etc/environment.d/90-uke.conf"
install -Dm644 "$here/baloofilerc" "$root/etc/xdg/baloofilerc"
install -Dm644 "$here/org.kde.discover.notifier.desktop" "$root/etc/skel/.config/autostart/org.kde.discover.notifier.desktop"

# On a running tablet the account already exists, so give it what new accounts get from skel.
if [[ $root == / && -n ${SUDO_USER-} ]]; then
    home=$(getent passwd "$SUDO_USER" | cut -d: -f6)
    sudo -u "$SUDO_USER" install -Dm644 "$here/org.kde.discover.notifier.desktop" "$home/.config/autostart/org.kde.discover.notifier.desktop"
    sudo -u "$SUDO_USER" env HOME="$home" XDG_DATA_DIRS="${XDG_DATA_DIRS:-/usr/local/share:/usr/share}" /usr/local/bin/uke-app enable
    command -v balooctl6 > /dev/null && sudo -u "$SUDO_USER" env HOME="$home" balooctl6 disable > /dev/null 2>&1 || true
    echo "Selesai. Logout lalu login lagi supaya pengaturan lingkungan berlaku."
fi
