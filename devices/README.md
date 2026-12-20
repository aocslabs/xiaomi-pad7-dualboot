# Device ports

One folder per device, named after its Android codename (`adb shell getprop ro.product.device`). A device is listed as `native` only after somebody started Linux on the real hardware and ran `uke-cek` on it.

| Codename | Device | Status |
|---|---|---|
| `uke` | Xiaomi Pad 7, Snapdragon 7+ Gen 3, 128 GB | `native`, tested |

## Adding one

TuxMetal runs a real Linux kernel on the hardware, not proot or a chroot inside Android. That needs, in this order:

1. **An unlocked bootloader** and the official ROM at hand to go back.
2. **A kernel with a device tree for it.** Look at [postmarketOS](https://wiki.postmarketos.org/wiki/Devices) and the mainline `arch/arm64/boot/dts/qcom` folder first. Without a working display, touch and storage there is nothing to install.
3. **A free boot slot or partition**, so Android stays as it was.
4. `devices/<codename>/device.json` with `"status": "porting"`. The CLI then recognises the device but refuses to flash it.
5. A pull request with the output of `uke-cek`, photos, and which ROM versions were tested. Then the status becomes `native`.

Never flash the files of another device, not even a sibling model.
