#!/usr/bin/env bash
# Hardware and desktop check for the Pad 7 under Linux. Run on the tablet inside the
# Hyprland session: `sudo -E uke-cek` (root reads dmesg and debug info). Prints one line per
# part, OK / CEK / GAGAL, ready to paste into an issue. Leaves out serials, MACs and SSIDs.
set -u
ok=0 warn=0 bad=0
line() { printf '%-6s %-14s %s\n' "$1" "$2" "$3"; case $1 in OK) ((ok++)) ;; CEK) ((warn++)) ;; *) ((bad++)) ;; esac; }
has() { command -v "$1" > /dev/null; }
user=${SUDO_USER:-$(id -un)}
as_user() { if [[ $EUID -eq 0 && -n ${SUDO_USER-} ]]; then sudo -u "$SUDO_USER" -E "$@"; else "$@"; fi; }

echo "uke-cek $(date -I) · kernel $(uname -r) · $(tr -d '\0' 2> /dev/null < /proc/device-tree/model || echo 'model ?')"
echo

# CPU: 8 cores in three clusters, peaks about 1.9 / 2.6 / 2.8 GHz.
cores=$(nproc --all)
peaks=$(for p in /sys/devices/system/cpu/cpufreq/policy*; do [[ -r $p/cpuinfo_max_freq ]] && echo $(( $(cat "$p/cpuinfo_max_freq") / 1000 )); done | sort -n | paste -sd/)
gov=$(cat /sys/devices/system/cpu/cpufreq/policy0/scaling_governor 2> /dev/null)
if [[ $cores == 8 && -n $peaks ]]; then line OK CPU "8 inti, puncak ${peaks} MHz, governor ${gov:-?}"; else line CEK CPU "$cores inti, frekuensi: ${peaks:-tidak terbaca}"; fi

# RAM: about 7.2 GiB usable on the 8 GB model.
mem=$(awk '/MemTotal/ { printf "%.1f", $2 / 1048576 }' /proc/meminfo)
swap=$(awk '/SwapTotal/ { printf "%.1f", $2 / 1048576 }' /proc/meminfo)
if awk -v m="$mem" 'BEGIN { exit !(m > 6.5) }'; then line OK RAM "${mem} GiB, swap/zram ${swap} GiB"; else line CEK RAM "${mem} GiB, kurang dari perkiraan 7,2 GiB"; fi

# GPU: Adreno 732 must render with Freedreno/Turnip, not llvmpipe (software).
renderer=""
if has eglinfo; then renderer=$(as_user eglinfo -B 2> /dev/null | grep -m1 -i 'renderer' | cut -d: -f2-); fi
if [[ -z $renderer ]] && has vulkaninfo; then renderer=$(as_user vulkaninfo --summary 2> /dev/null | grep -m1 deviceName | cut -d= -f2-); fi
if [[ -z $renderer ]]; then
    log=$(ls -t /run/user/"$(id -u "$user")"/hypr/*/hyprland.log 2> /dev/null | head -1)
    [[ -n $log ]] && renderer=$(grep -m1 -iE 'GL_RENDERER|renderer:' "$log" | sed 's/.*[Rr]enderer:* *//')
fi
gpufreq=$(cat /sys/class/devfreq/*gpu*/max_freq 2> /dev/null | head -1)
case ${renderer,,} in
    *llvmpipe* | *softpipe*) line GAGAL GPU "render lewat CPU ($renderer). Lihat issue #21" ;;
    *adreno* | *freedreno* | *turnip*) line OK GPU "${renderer# }${gpufreq:+, maks $((gpufreq / 1000000)) MHz}" ;;
    "") if lsmod 2> /dev/null | grep -q '^msm'; then line CEK GPU "driver msm aktif, renderer tidak terbaca (pasang mesa-demos)"; else line GAGAL GPU "driver msm tidak termuat"; fi ;;
    *) line CEK GPU "renderer: $renderer" ;;
esac

# Display: O82 panel, 3200x2136, 30-144 Hz.
if has hyprctl; then
    mon=$(as_user hyprctl monitors -j 2> /dev/null | jq -r 2> /dev/null '.[] | select(.name == "DSI-1") | "\(.width)x\(.height) @ \(.refreshRate | floor) Hz, skala \(.scale)"')
    [[ -n $mon ]] && line OK Layar "$mon" || line GAGAL Layar "DSI-1 tidak terdeteksi oleh Hyprland"
fi
if compgen -G '/sys/class/backlight/*' > /dev/null; then
    b=$(ls /sys/class/backlight | head -1)
    line OK Kecerahan "$b $(cat /sys/class/backlight/"$b"/brightness)/$(cat /sys/class/backlight/"$b"/max_brightness)"
else line GAGAL Kecerahan "tidak ada /sys/class/backlight"; fi

# Input: NT36532 touch, power and volume keys.
inputs=$(cat /proc/bus/input/devices)
if grep -qiE 'N: Name=.*(nt36|novatek|touch)' <<< "$inputs"; then line OK Sentuh "$(grep -m1 -ioE 'Name=".*(nt36|novatek|touch)[^"]*"' <<< "$inputs")"; else line GAGAL Sentuh "perangkat sentuh tidak ada. Lihat issue #5"; fi
if grep -qiE 'Name=".*(gpio.keys|pwrkey|resin|volume)' <<< "$inputs"; then line OK Tombol "power/volume terdaftar"; else line CEK Tombol "tombol power/volume tidak ditemukan. Lihat issue #6"; fi

# Rotation and light sensors.
if compgen -G '/sys/bus/iio/devices/iio:device*' > /dev/null; then
    names=$(cat /sys/bus/iio/devices/iio:device*/name 2> /dev/null | sort -u | paste -sd, | cut -c1-70)
    line OK Sensor "IIO: $names"
else line CEK Sensor "tidak ada perangkat IIO, rotasi otomatis tidak akan jalan"; fi

# Storage: UFS SK hynix, watch for OCS errors and a read-only root (issue #12).
rootopt=$(findmnt -no OPTIONS /)
ocs=$( (dmesg 2> /dev/null || journalctl -k -b 2> /dev/null) | grep -ci 'ocs error')
if [[ $rootopt == ro,* ]]; then line GAGAL Penyimpanan "root read-only! Lihat issue #12"
elif [[ $ocs -gt 0 ]]; then line GAGAL Penyimpanan "$ocs kali OCS error di log kernel. Lihat issue #12"
else line OK Penyimpanan "root rw, $(df -h --output=avail / | tail -1 | tr -d ' ') kosong, tanpa OCS error"; fi

# Wi-Fi (ath12k) and Bluetooth (btqca).
if has nmcli; then
    w=$(nmcli -t -f TYPE,STATE device 2> /dev/null | grep -m1 '^wifi:' | cut -d: -f2)
    case $w in connected) line OK Wi-Fi "terhubung" ;; "") line GAGAL Wi-Fi "tidak ada adaptor Wi-Fi. Lihat issue #15" ;; *) line CEK Wi-Fi "adaptor ada, status: $w" ;; esac
fi
if has bluetoothctl; then
    if bluetoothctl show 2> /dev/null | grep -q 'Powered: yes'; then line OK Bluetooth "adaptor menyala"
    elif bluetoothctl list 2> /dev/null | grep -q Controller; then line CEK Bluetooth "adaptor ada tapi mati"
    else line GAGAL Bluetooth "tidak ada adaptor. Lihat issue #16"; fi
fi

# Audio: four speakers and microphones through PipeWire.
if has wpctl; then
    st=$(as_user wpctl status 2> /dev/null)
    sinks=$(sed -n '/Sinks:/,/Sources:/p' <<< "$st" | grep -cE '[0-9]+\.')
    srcs=$(sed -n '/Sources:/,/Filters:/p' <<< "$st" | grep -cE '[0-9]+\.')
    if grep -qi 'dummy' <<< "$st" || [[ $sinks -eq 0 ]]; then line GAGAL Audio "tidak ada speaker nyata. Lihat issue #17"
    else line OK Audio "$sinks keluaran, $srcs masukan"; fi
fi

# Camera: rear OV13B10, front OV08D10 through libcamera.
if has cam; then
    n=$(as_user cam -l 2> /dev/null | grep -cE '^[0-9]+:')
    if [[ $n -ge 2 ]]; then line OK Kamera "$n kamera terdeteksi libcamera"; elif [[ $n -eq 1 ]]; then line CEK Kamera "hanya 1 kamera"; else line GAGAL Kamera "libcamera tidak menemukan kamera. Lihat issue #18"; fi
else
    v=$(ls /dev/video* 2> /dev/null | wc -l)
    [[ $v -gt 0 ]] && line CEK Kamera "$v perangkat /dev/video, pasang libcamera-tools untuk cek pasti" || line GAGAL Kamera "tidak ada /dev/video"
fi

# Battery and charging.
bat=$(ls -d /sys/class/power_supply/*/ 2> /dev/null | while read -r d; do [[ $(cat "$d/type" 2> /dev/null) == Battery ]] && echo "$d"; done | head -1)
if [[ -n $bat ]]; then line OK Baterai "$(cat "$bat/capacity")%, $(cat "$bat/status")"; else line GAGAL Baterai "baterai tidak terbaca. Lihat issue #19"; fi

# Boot slots: Linux on B, Android on A.
if has uke-slot; then line OK Slot "$(uke-slot status 2> /dev/null | tr '\n' ' ' | cut -c1-70)"; fi

# Desktop: Serpantinum running, Quickshell 0.3+, keyboard up.
runtime=/run/user/$(id -u "$user")
if kill -0 "$(cat "$runtime/serpantinumd.pid" 2> /dev/null)" 2> /dev/null; then
    line OK Serpantinum "versi $(cat /usr/share/serpantinum/version.txt 2> /dev/null) berjalan"
elif pgrep -u "$user" -f 'uke-panel' > /dev/null; then line CEK Serpantinum "mati, panel cadangan yang jalan. Lihat ~/.cache/quickshell/crashes"
else line GAGAL Serpantinum "tidak ada shell yang berjalan"; fi
if has qs; then line OK Quickshell "$(qs --version 2> /dev/null | head -1)"; fi
pgrep -u "$user" -f 'uke-keyboard' > /dev/null && line OK Keyboard "keyboard layar berjalan" || line CEK Keyboard "keyboard layar tidak berjalan: qs -c uke-keyboard"

echo
echo "Hasil: $ok OK, $warn perlu dicek, $bad gagal"
[[ $bad -eq 0 ]]
