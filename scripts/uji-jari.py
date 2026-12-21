#!/usr/bin/env python3
"""A finger for tests, at kernel level: a virtual touchscreen through /dev/uinput, so any compositor
(KWin, Hyprland) sees it like the real one. Root only. Coordinates are physical pixels of the panel.
  uji-jari.py X Y              tap
  uji-jari.py X Y X2 Y2        swipe
  uji-jari.py --tahan X Y      long press
"""
import fcntl, os, struct, sys, time

W, H = 3200, 2136
EV_SYN, EV_KEY, EV_ABS, SYN_REPORT, BTN_TOUCH = 0, 1, 3, 0, 0x14a
ABS_X, ABS_Y, ABS_MT_SLOT, ABS_MT_POSITION_X, ABS_MT_POSITION_Y, ABS_MT_TRACKING_ID = 0, 1, 0x2f, 0x35, 0x36, 0x39
UI_SET_EVBIT, UI_SET_KEYBIT, UI_SET_ABSBIT, UI_SET_PROPBIT = 0x40045564, 0x40045565, 0x40045567, 0x4004556e
UI_DEV_SETUP, UI_ABS_SETUP, UI_DEV_CREATE, UI_DEV_DESTROY = 0x405c5503, 0x401c5504, 0x5501, 0x5502
INPUT_PROP_DIRECT = 1


def emit(fd, kind, code, value):
    os.write(fd, struct.pack('llHHi', 0, 0, kind, code, value))


def device():
    fd = os.open('/dev/uinput', os.O_WRONLY | os.O_NONBLOCK)
    fcntl.ioctl(fd, UI_SET_EVBIT, EV_KEY); fcntl.ioctl(fd, UI_SET_KEYBIT, BTN_TOUCH)
    fcntl.ioctl(fd, UI_SET_EVBIT, EV_ABS); fcntl.ioctl(fd, UI_SET_PROPBIT, INPUT_PROP_DIRECT)
    for code, top in ((ABS_X, W - 1), (ABS_Y, H - 1), (ABS_MT_SLOT, 9), (ABS_MT_POSITION_X, W - 1), (ABS_MT_POSITION_Y, H - 1), (ABS_MT_TRACKING_ID, 65535)):
        fcntl.ioctl(fd, UI_SET_ABSBIT, code)
        fcntl.ioctl(fd, UI_ABS_SETUP, struct.pack('HHiiiiii', code, 0, 0, 0, top, 0, 0, 0))
    fcntl.ioctl(fd, UI_DEV_SETUP, struct.pack('HHHH80sI', 6, 0x1234, 0x5678, 1, b'uji-jari', 0))
    fcntl.ioctl(fd, UI_DEV_CREATE)
    time.sleep(0.8)  # the compositor has to notice the new device first
    return fd


def at(fd, x, y, first=False):
    if first:
        emit(fd, EV_ABS, ABS_MT_SLOT, 0); emit(fd, EV_ABS, ABS_MT_TRACKING_ID, 1); emit(fd, EV_KEY, BTN_TOUCH, 1)
    emit(fd, EV_ABS, ABS_MT_POSITION_X, round(x)); emit(fd, EV_ABS, ABS_MT_POSITION_Y, round(y))
    emit(fd, EV_ABS, ABS_X, round(x)); emit(fd, EV_ABS, ABS_Y, round(y)); emit(fd, EV_SYN, SYN_REPORT, 0)


def lift(fd):
    emit(fd, EV_ABS, ABS_MT_TRACKING_ID, -1); emit(fd, EV_KEY, BTN_TOUCH, 0); emit(fd, EV_SYN, SYN_REPORT, 0)


def main(a):
    hold = a[:1] == ['--tahan']
    n = [float(v) for v in a[1:] if hold] or [float(v) for v in a]
    assert len(n) in (2, 4) and all(v >= 0 for v in n), __doc__
    fd = device()
    try:
        at(fd, n[0], n[1], first=True)
        if len(n) == 4:
            for k in range(1, 21): time.sleep(0.012); at(fd, n[0] + (n[2] - n[0]) * k / 20, n[1] + (n[3] - n[1]) * k / 20)
        time.sleep(0.9 if hold else 0.06); lift(fd); time.sleep(0.2)
    finally:
        fcntl.ioctl(fd, UI_DEV_DESTROY); os.close(fd)


if __name__ == '__main__': main(sys.argv[1:])
