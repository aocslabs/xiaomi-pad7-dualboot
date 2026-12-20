#!/usr/bin/env python3
"""Remove OEM firmware and logos from the initramfs embedded in a Uke kernel image, in place.

usage: strip-boot.py IN.img OUT.img SPLASH_DIR     (IN: linux.img before the AVB footer is added)
SPLASH_DIR holds our PNG files, named like the theme's logos they replace.
The files keep their slot in the archive but become empty names with zeroed data, so every
offset in the kernel stays the same. Linux loads touch firmware later, from the root filesystem.
"""
import pathlib, re, sys, zlib
OEM = re.compile(rb'usr/lib/firmware/.*\.(bin|mbn|fw|fsm|acdb|tlv|b[0-9a-f]+)$')

def strip(cpio, splash):
    out, at, hit = bytearray(cpio), 0, []
    while cpio[at:at + 6] == b'070701':
        field = [int(cpio[at + 6 + 8 * k:at + 14 + 8 * k], 16) for k in range(13)]
        name = cpio[at + 110:at + 110 + field[11] - 1]
        if name == b'TRAILER!!!': return bytes(out), hit
        data = (at + 110 + field[11] + 3) & ~3
        if OEM.match(name) and field[6]:
            out[data:data + field[6]] = bytes(field[6])
            out[at + 110 + len(name) - 4:at + 110 + len(name)] = b'.off'
            hit.append(name.decode())
        art = splash / name.decode().rpartition('/')[2]
        if b'/plymouth/themes/' in name and art.is_file():
            png = art.read_bytes()                  # PNG readers stop at IEND, so zero padding is harmless
            if len(png) > field[6]: sys.exit(f'{art.name} is larger than the file it replaces ({field[6]} bytes)')
            out[data:data + field[6]] = png.ljust(field[6], b'\0'); hit.append('logo ' + art.name)
        at = (data + field[6] + 3) & ~3
    sys.exit('initramfs archive is damaged')

def main(src, dst, splash):
    image = bytearray(open(src, 'rb').read())
    for m in re.finditer(rb'\x1f\x8b\x08', bytes(image)):
        unzip = zlib.decompressobj(31)
        try: cpio = unzip.decompress(bytes(image[m.start():]))
        except zlib.error: continue
        if cpio[:6] != b'070701' or not unzip.eof: continue
        size = len(image) - m.start() - len(unzip.unused_data)
        clean, hit = strip(cpio, pathlib.Path(splash))
        if not any(OEM.match(h.encode()) for h in hit): sys.exit('no OEM firmware found')
        z = zlib.compressobj(9, zlib.DEFLATED, 31); packed = z.compress(clean) + z.flush()
        if len(packed) > size: sys.exit('repacked initramfs does not fit')
        image[m.start():m.start() + size] = packed + bytes(size - len(packed))  # the kernel skips zero padding
        assert not any(OEM.match(h.encode()) for h in strip(zlib.decompress(packed, 31), pathlib.Path(splash))[1])
        open(dst, 'wb').write(image); print('removed or replaced', *hit, sep='\n  '); return
    sys.exit('no gzip initramfs found')

if __name__ == '__main__': main(*sys.argv[1:])
