#!/usr/bin/env bash
# Install the Aocsyslabs KDE theme system-wide. usage (root, on the tablet or in its root): pasang-tema.sh GENERATED_DIR
set -euo pipefail
from=$(realpath -e "$1") kit=$(cd "$(dirname "$0")/.." && pwd) share=/usr/share/aocsyslabs
cp -r --no-preserve=ownership "$from"/* /usr/share/
install -Dm644 "$kit/branding/wallpaper/aocsyslabs.png" "$share/wallpaper/aocsyslabs.png"
install -Dm644 -t "$share/wallpaper" "$kit"/branding/wallpaper/8bit/*.png   # 8-bit set, listed in Pengaturan > Tampilan
install -Dm644 "$kit/branding/logo-terang.svg" /usr/share/icons/hicolor/scalable/apps/aocsyslabs-terang.svg
mkdir -p "$share/cosmic"; cp -r --no-preserve=ownership "$kit"/kde/cosmic/. "$share/cosmic/"
install -Dm755 "$kit/kde/uke-kde-rice" /usr/local/bin/uke-kde-rice
# Violet folders from Papirus under their plain names
dir=/usr/share/icons/Aocsyslabs/places/folder; mkdir -p "$dir"
tint() { rm -f "$2"; sed 's/#7e57c2/#a23bf0/gI; s/#5d399b/#6a1cb8/gI; s/#644397/#6a1cb8/gI; s/#654599/#6a1cb8/gI' "$1" > "$2"; }
for f in /usr/share/icons/Papirus/64x64/places/folder-violet*.svg; do n=${f##*/folder-violet}; tint "$f" "$dir/folder$n"; done
for pair in user-home:-home user-desktop:-desktop; do f=/usr/share/icons/Papirus/64x64/places/user-violet${pair#*:}.svg; if [[ -e $f ]]; then tint "$f" "$dir/${pair%:*}.svg"; fi; done
# Icon lookup shortens "preferences-system-users" to our "preferences-system" before it asks Papirus, so link the full names
for f in /usr/share/icons/Papirus/64x64/{apps,categories,devices}/{preferences,bluetooth,battery,camera}-*.svg; do
    n=/usr/share/icons/Aocsyslabs/apps/scalable/${f##*/}; if [[ -e $f && ( ! -e $n || -L $n ) ]]; then ln -sfn "$f" "$n"; fi
done
ln -sfn folder.svg "$dir/inode-directory.svg"
# Colours for the panels, from the same recipe as the colour scheme
colours() { awk -F= -v OFS== '
    /^\[/ { s = $0 }
    /^BackgroundNormal=/ { $2 = s ~ /View/ ? "24,18,30" : s ~ /Button/ ? "58,28,98" : s ~ /Selection/ ? "150,45,225" : s ~ /Tooltip/ ? "46,22,78" : "33,20,50" }
    /^BackgroundAlternate=/ { $2 = s ~ /View/ ? "31,23,41" : "46,22,78" }
    /^(DecorationFocus|DecorationHover)=/ { $2 = "174,61,251" }
    /^ForegroundActive=/ && s !~ /Selection/ { $2 = "208,140,255" }
    /^ForegroundLink=/ { $2 = "194,100,244" }
    /^(activeBackground|inactiveBackground)=/ { $2 = "33,20,50" }
    /^Name(\[.*\])?=/ || /^ColorScheme=/ { $2 = "Aocsyslabs" }
    { print }' /usr/share/color-schemes/BreezeDark.colors; }
colours > /usr/share/color-schemes/Aocsyslabs.colors; cp /usr/share/color-schemes/Aocsyslabs.colors /usr/share/plasma/desktoptheme/aocsyslabs/colors
# Login screen, and the mark as picture of accounts that have none
install -Dm644 "$kit/branding/wallpaper/masuk.png" "$share/wallpaper/masuk.png"; install -Dm644 "$kit/branding/akun.png" "$share/akun.png"
for h in /home/*; do
    u=${h##*/}; a=/var/lib/AccountsService; if [[ ! -d $a/icons || -e $a/icons/$u ]]; then continue; fi
    cp "$share/akun.png" "$a/icons/$u"; mkdir -p "$a/users"
    if grep -qs "^Icon=" "$a/users/$u"; then sed -i "s#^Icon=.*#Icon=$a/icons/$u#" "$a/users/$u"; elif grep -qs "^\[User\]" "$a/users/$u"; then sed -i "/^\[User\]/a Icon=$a/icons/$u" "$a/users/$u"; else printf "[User]\nIcon=%s\n" "$a/icons/$u" >> "$a/users/$u"; fi
done
printf '[Greeter][Wallpaper][org.kde.image][General]\nImage=file://%s/wallpaper/masuk.png\n' "$share" > /etc/plasmalogin.conf.d/10-aocsyslabs.conf
# Huge pages only for programs that ask: "always" inflates every heap to 2 MB blocks, which hurts on 8 GB
printf 'w /sys/kernel/mm/transparent_hugepage/enabled - - - - madvise\n' > /etc/tmpfiles.d/aocsyslabs-memori.conf
# PackageKit (~160 MB) quits soon after Discover is closed, instead of after several minutes
if [[ -e /etc/PackageKit/PackageKit.conf ]]; then sed -i '/^#\?ShutdownTimeout=/d; /^\[Daemon\]/a ShutdownTimeout=30' /etc/PackageKit/PackageKit.conf; fi
# glibc otherwise opens up to 64 heaps per program on 8 cores and rarely gives memory back
mkdir -p /etc/environment.d
printf 'MALLOC_ARENA_MAX=2\nMALLOC_TRIM_THRESHOLD_=131072\n' > /etc/environment.d/60-aocsyslabs-memori.conf
gtk-update-icon-cache -q /usr/share/icons/Aocsyslabs 2>/dev/null || true
if command -v restorecon > /dev/null; then restorecon -R /usr/share/icons/Aocsyslabs /usr/share/plasma /usr/share/color-schemes "$share" /usr/local/bin /etc/plasmalogin.conf.d 2>/dev/null || true; fi
