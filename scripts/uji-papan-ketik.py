#!/usr/bin/env python3
"""A USB keyboard for tests, at kernel level: a uinput device with the letter keys, so the system sees
a real keyboard plugged in. Root only.  uji-papan-ketik.py SECONDS   (stays plugged in, then unplugs)"""
import fcntl, os, struct, sys, time
EV_KEY, UI_SET_EVBIT, UI_SET_KEYBIT, UI_DEV_SETUP, UI_DEV_CREATE, UI_DEV_DESTROY = 1, 0x40045564, 0x40045565, 0x405c5503, 0x5501, 0x5502
fd = os.open('/dev/uinput', os.O_WRONLY | os.O_NONBLOCK)
fcntl.ioctl(fd, UI_SET_EVBIT, EV_KEY)
for code in range(1, 128): fcntl.ioctl(fd, UI_SET_KEYBIT, code)      # Esc to the keypad: a full keyboard
fcntl.ioctl(fd, UI_DEV_SETUP, struct.pack('HHHH80sI', 3, 0x1234, 0x5679, 1, b'Uji USB Keyboard', 0))   # 3: USB
fcntl.ioctl(fd, UI_DEV_CREATE)
time.sleep(float(sys.argv[1]) if sys.argv[1:] else 10)
fcntl.ioctl(fd, UI_DEV_DESTROY)
