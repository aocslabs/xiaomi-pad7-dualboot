#!/usr/bin/env python3
"""TuxMetal command line: is this phone supported, and what is the next step to install Linux on it?

  tuxmetal.py check                      look at the connected device (read-only)
  tuxmetal.py devices                    list the device ports in this repository
  tuxmetal.py next  --work DIR           the next step, worked out from the real state of the device
  tuxmetal.py run STEP --work DIR [--confirm PHRASE]
  tuxmetal.py selftest                   test the decisions without a device

Add --json for machine-readable output. Needs Python 3.9+, adb and fastboot; nothing from PyPI.
Exit codes: 0 fine, 1 failed, 3 device not supported, 4 no device, 5 a person has to do something.
Serial numbers are never printed.
"""
import argparse, hashlib, json, lzma, os, re, shutil, subprocess, sys, urllib.request
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
RELEASE = 'https://github.com/aocslabs/tuxmetal/releases/download'
OK, FAILED, UNSUPPORTED, NO_DEVICE, HUMAN = 0, 1, 3, 4, 5


class Stop(Exception):
    def __init__(self, code, text): super().__init__(text); self.code = code


def ports():
    return {p.parent.name: json.loads(p.read_text('utf-8')) for p in sorted((REPO / 'devices').glob('*/device.json'))}


def call(*args, timeout=30):
    try: r = subprocess.run(args, capture_output=True, text=True, timeout=timeout, stdin=subprocess.DEVNULL, errors='replace')
    except FileNotFoundError: raise Stop(FAILED, f'{args[0]} is not installed. Get it from https://developer.android.com/tools/releases/platform-tools')
    except subprocess.TimeoutExpired: return ''
    return r.stdout + r.stderr


def probe():
    """What is connected, and in which state. Only reads."""
    lines = [l.split() for l in call('adb', 'devices').splitlines()[1:] if l.strip() and not l.startswith('*')]
    fast = [l for l in call('fastboot', 'devices').splitlines() if l.split()[1:2] == ['fastboot']]
    if len(lines) + len(fast) > 1: raise Stop(HUMAN, 'More than one device is connected. Leave only the one to install on.')
    if fast:
        var = lambda n: (re.search(rf'^(?:\(bootloader\) )?{re.escape(n)}: *(\S+)', call('fastboot', 'getvar', n), re.M) or [None, ''])[1]
        return dict(mode='fastboot', codename=var('product'), unlocked=var('unlocked') == 'yes', linux=var('partition-size:linux') not in ('', '0x0'), root=None, rom=None, bytes=None)
    if not lines: return None
    if lines[0][1] == 'unauthorized': raise Stop(HUMAN, 'Unlock the screen and allow USB debugging for this computer.')
    if lines[0][1] != 'device': raise Stop(HUMAN, f'The device is in "{lines[0][1]}" mode. Start Android normally or enter fastboot.')
    prop = lambda n: call('adb', 'shell', 'getprop', n).strip()
    su = lambda c: call('adb', 'shell', f"su -c '{c}'").strip()
    root = su('id -u') == '0'
    size = su('blockdev --getsize64 /dev/block/sda') if root else ''
    return dict(mode='android', codename=prop('ro.product.device'), name=prop('ro.product.marketname') or prop('ro.product.model'), soc=prop('ro.soc.model'),
                rom=prop('ro.build.version.incremental'), unlocked=prop('ro.boot.flash.locked') == '0' or prop('ro.boot.verifiedbootstate') == 'orange',
                root=root, bytes=int(size) if size.isdigit() else None, linux=root and 'yes' in su('[ -e /dev/block/by-name/linux ] && echo yes'))


def verdict(dev, known):
    """(supported, reasons). A port exists only for hardware somebody really ran it on."""
    port = known.get(dev['codename'])
    if not port: return False, [f'There is no port for "{dev["codename"]}" yet. Do not flash the files of another device: that can make it unbootable.']
    if port['status'] != 'native': return False, [f'{port["name"]}: work in progress, not installable yet.']
    why = []
    if dev['mode'] == 'android' and dev['rom'] not in port['tested_roms']: why.append(f'ROM {dev["rom"] or "?"} is untested. Tested: {", ".join(port["tested_roms"])}.')
    if dev['bytes'] and not port['disk_bytes'][0] <= dev['bytes'] <= port['disk_bytes'][1]: why.append(f'Storage of {dev["bytes"] / 1e9:.0f} GB is untested. Tested: {port["storage"]}.')
    return not why, why or [f'{port["name"]} ({port["soc"]}) runs TuxMetal natively.']


def sha(path):
    h = hashlib.sha256()
    with open(path, 'rb') as f:
        while b := f.read(1 << 22): h.update(b)
    return h.hexdigest()


def step(id, who, text, confirm=None, **more): return dict(id=id, who=who, what=text, confirm=confirm, **more)


def next_step(dev, work, port, done):
    """Pure decision. `done` holds what earlier steps left behind: files, backup, partitioned, rom, flashed."""
    if 'flashed' in done: return step('finish', 'human', 'Choose Linux in the boot menu and create your account. Then, in Android, install menu-kembali-magisk.zip in Magisk so the menu also comes back after using Android.')
    if not dev['unlocked']: return step('unlock', 'human', "Unlock the bootloader with the maker's official tool. This erases the device. Never lock it again while Linux is installed.")
    if 'files' not in done: return step('files', 'agent', f'Download release {port["release"]} and check it against its SHA-256 sums.')
    if 'partitioned' not in done and not dev['linux']:
        if dev['mode'] != 'android': return step('android', 'human', 'Start Android: the backup and the partitioning need it.')
        if not dev['root']: return step('root', 'human', 'Root Android with Magisk, then allow superuser access for "Shell". scripts/root-init-boot.sh patches the init_boot.img of your own ROM.')
        if 'backup' not in done: return step('backup', 'agent', 'Back up every partition except your files. The result is unique to this device: never share or upload it.')
        return step('partition', 'agent', f'Shrink Android to {port["android_gib"]} GiB and add a Linux partition. THIS ERASES ALL PHOTOS, APPS AND FILES IN ANDROID.', 'ERASE-ANDROID-DATA')
    if 'rom' not in done: return step('rom', 'human', 'Flash the same official ROM version again with flash_all (NEVER flash_all_lock), start Android once, then go to fastboot.', 'ROM-FLASHED')
    if dev['mode'] != 'fastboot': return step('fastboot', 'agent', 'Restart into fastboot.')
    if not dev['linux']: return step('help', 'human', 'The Linux partition is missing after flashing the ROM. Stop here and read docs/RECOVERY.md.')
    return step('flash', 'agent', 'Write Linux to the linux partition and its kernel to slot B, then start it. Slot A (Android) is not touched.', 'FLASH-LINUX')


def stream(*args, **kw):
    if subprocess.run(args, stdin=subprocess.DEVNULL, **kw).returncode: raise Stop(FAILED, 'Failed: ' + ' '.join(map(str, args[:4])))


def bash():
    # On Windows plain `bash` is WSL, which cannot see adb; the scripts need the one that comes with Git.
    if os.name != 'nt': return 'bash'
    git = shutil.which('git')
    for d in (Path(git).resolve().parents if git else []):
        if (d / 'bin/bash.exe').exists(): return str(d / 'bin/bash.exe')
    raise Stop(FAILED, 'Git for Windows is needed for its bash: https://git-scm.com')


def do(s, dev, work, port, mark):
    files, backup, plan = work / 'files', work / 'backup', work / 'plan'
    if s['id'] == 'files':
        files.mkdir(exist_ok=True)
        def get(n):
            print(f'  downloading {n}', file=sys.stderr)
            with urllib.request.urlopen(f'{RELEASE}/{port["release"]}/{n}') as r, open(files / (n + '.part'), 'wb') as f: shutil.copyfileobj(r, f, 1 << 22)
            os.replace(files / (n + '.part'), files / n)
        get('SHA256SUMS')
        sums = {n.lstrip('*'): h for h, n in (l.split(None, 1) for l in (files / 'SHA256SUMS').read_text().splitlines() if l.strip())}
        # GitHub takes files up to 2 GB, so a large image comes as image.xz.00, image.xz.01, ...
        parts = sorted(n for n in sums if n == port['image'] + '.xz' or re.fullmatch(re.escape(port['image']) + r'\.xz\.\d\d', n))
        if not parts: raise Stop(FAILED, f'Release {port["release"]} has no {port["image"]}.')
        for n in parts + [port['boot'], *port['extra']]:
            if not (files / n).exists() or sha(files / n) != sums[n]: get(n)
            if sha(files / n) != sums[n]: raise Stop(FAILED, f'{n} is damaged. Run this step again.')
        image, unpack = files / port['image'], lzma.LZMADecompressor()
        with open(image, 'wb') as f:
            for n in parts:
                with open(files / n, 'rb') as r:
                    while b := r.read(1 << 22): f.write(unpack.decompress(b))
        if not unpack.eof or sha(image) != sums[port['image']]: raise Stop(FAILED, 'The unpacked image is damaged.')
    elif s['id'] == 'backup':
        shutil.rmtree(backup, ignore_errors=True)  # an unfinished one: a finished backup is marked and never gets here
        stream(bash(), 'backup.sh', backup.as_posix(), cwd=REPO / 'scripts')
    elif s['id'] == 'partition':
        shutil.rmtree(plan, ignore_errors=True)
        size = (backup / 'sda.bytes').read_text().strip()
        stream(sys.executable, REPO / 'scripts/gpt_split.py', 'plan', backup / 'sda-head.bin', backup / 'sda-tail.bin', size, str(port['android_gib']), plan)
        stream(bash(), 'partition.sh', backup.as_posix(), plan.as_posix(), 'ERASE-ANDROID-DATA', cwd=REPO / 'scripts'); mark('partitioned'); return
    elif s['id'] == 'fastboot': stream('adb', 'reboot', 'bootloader'); return
    elif s['id'] == 'rom': pass  # a person did it; the Linux partition is checked again before flashing
    elif s['id'] == 'flash':
        sums = {n.lstrip('*'): h for h, n in (l.split(None, 1) for l in (files / 'SHA256SUMS').read_text().splitlines() if l.strip())}
        for n in (port['image'], port['boot']):
            if sha(files / n) != sums[n]: raise Stop(FAILED, f'{n} changed since it was checked. Nothing was written.')
        stream('fastboot', 'flash', 'linux', files / port['image']); stream('fastboot', 'flash', 'boot_b', files / port['boot'])
        stream('fastboot', 'set_active', 'b'); stream('fastboot', 'reboot'); mark('flashed'); return
    else: raise Stop(HUMAN, s['what'])
    mark(s['id'])


def main(argv=None):
    if hasattr(sys.stdout, 'reconfigure'): sys.stdout.reconfigure(encoding='utf-8')
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument('command', choices=['check', 'devices', 'next', 'run', 'selftest']); a.add_argument('step', nargs='?')
    a.add_argument('--work', type=Path); a.add_argument('--confirm'); a.add_argument('--json', action='store_true')
    a.add_argument('--edition', default='aocsyslabs', help='aocsyslabs (KDE, Hyprland, Serpantinum; default) or fedora (KDE as Fedora ships it)')
    o = a.parse_args(argv)
    def say(code, data, text): print(json.dumps(dict(data, exit=code), indent=2) if o.json else text); return code
    try:
        if o.command == 'selftest': return selftest()
        known = ports()
        if o.command == 'devices': return say(OK, dict(devices=known), '\n'.join(f'{k:10} {v["status"]:8} {v["name"]}, {v["soc"]}, {v["storage"]}' for k, v in known.items()))
        dev = probe()
        if not dev: raise Stop(NO_DEVICE, 'No device found. Connect it with USB debugging on, or in fastboot.')
        good, why = verdict(dev, known)
        if o.command == 'check' or not good:
            return say(OK if good else UNSUPPORTED, dict(supported=good, reasons=why, device=dev), ('SUPPORTED: ' if good else 'NOT SUPPORTED: ') + ' '.join(why))
        if not o.work: raise Stop(FAILED, 'Give a folder for downloads and the backup: --work DIR')
        work = o.work.resolve(); work.mkdir(parents=True, exist_ok=True); port, note = dict(known[dev['codename']]), work / 'state.json'
        if o.edition not in port['editions']: raise Stop(FAILED, f'Editions: {", ".join(port["editions"])}')
        port['image'] = port['editions'][o.edition]
        done = json.loads(note.read_text()) if note.exists() else []
        s = next_step(dev, work, port, done)
        if o.command == 'next': return say(HUMAN if s['who'] == 'human' else OK, dict(step=s, done=done), f'{s["id"]} ({s["who"]}): {s["what"]}' + (f'\nA person must type: --confirm {s["confirm"]}' if s['confirm'] else ''))
        if o.step != s['id']: raise Stop(FAILED, f'The next step is "{s["id"]}", not "{o.step}".')
        if s['confirm'] and o.confirm != s['confirm']: raise Stop(HUMAN, f'{s["what"]}\nAsk the owner of the device. Only when they agree: --confirm {s["confirm"]}')
        def mark(name): done.append(name); note.write_text(json.dumps(done))
        do(s, dev, work, port, mark)
        return say(OK, dict(finished=s['id'], done=done), f'{s["id"]}: done')
    except Stop as e: return say(e.code, dict(error=str(e)), str(e))


def selftest():
    known = ports(); port = known['uke']
    android = dict(mode='android', codename='uke', rom=port['tested_roms'][0], unlocked=True, root=True, linux=False, bytes=port['disk_bytes'][0])
    fast = dict(android, mode='fastboot', rom=None, root=None, bytes=None, linux=True)
    assert verdict(android, known)[0] and verdict(fast, known)[0]
    for bad in (dict(codename='muyu'), dict(rom='OS1.0.0.0'), dict(rom=''), dict(bytes=250 * 10**9)): assert not verdict(dict(android, **bad), known)[0], bad
    at = lambda dev, *done: next_step(dev, None, port, list(done))
    assert at(dict(android, unlocked=False))['id'] == 'unlock' and at(android)['id'] == 'files'
    assert at(dict(android, root=False), 'files')['id'] == 'root' and at(android, 'files')['id'] == 'backup'
    assert at(fast | dict(linux=False), 'files')['id'] == 'android'
    p = at(android, 'files', 'backup'); assert p['id'] == 'partition' and p['confirm'] == 'ERASE-ANDROID-DATA'
    d = ['files', 'backup', 'partitioned']
    assert at(android, *d)['id'] == 'rom' and at(android, *d, 'rom')['id'] == 'fastboot'
    assert at(fast | dict(linux=False), *d, 'rom')['id'] == 'help'
    f = at(fast, *d, 'rom'); assert f['id'] == 'flash' and f['confirm']
    assert at(fast, *d, 'rom', 'flashed')['id'] == 'finish'
    for name, v in known.items(): assert v['status'] in ('native', 'porting') and v['tested_roms'] is not None, name
    print('selftest ok'); return OK


if __name__ == '__main__': sys.exit(main())
