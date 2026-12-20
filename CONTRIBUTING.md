# Contributing

Test reports from the Xiaomi Pad 7 (`uke`) are the most helpful right now.

## Reporting

- Use the [Bug report or Hardware test result](https://github.com/aocslabs/tuxmetal/issues/new/choose) templates.
- Remove serial numbers, MAC addresses, Wi-Fi names, and keys from logs.
- Do not upload ROMs, firmware, the contents of `persist`, or partition backups.

## Changing code

1. Create a branch from `main`, then open a pull request.
2. CI must be green: ShellCheck, the boot menu self-test, and the Python check.
3. State in the pull request whether the change was tried on the tablet or only on a PC.

Testing the boot menu on a PC (Fedora):

```sh
HW=/path/ke/uke-linux-hardware-support/components/uke-boot/src bash bootmenu/build.sh
```

## Safety rules

- Scripts that write to the tablet must check the model, read the result back, and be able to abort.
- No script locks the bootloader, writes XBL/ABL, or writes `persist`.
- The Linux kernel must not be written to `boot_a`, because that belongs to Android.

## Tracker

Every step towards the MVP has an issue. Closing the issue ticks the step in [PROGRESS](docs/PROGRESS.md), and ticking it there closes the issue.
