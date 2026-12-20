# Scanner before installing

[Rustyard](https://github.com/rustyardorg/rustyard) checks where an app comes from, not what it does. `uke-pindai` adds that check: each app is downloaded to quarantine first, and installed only after it passes.

| Check | Rejected | Warned |
|---|---|---|
| Origin | no checksum, needs admin access, known serious vulnerability | release less than 7 days old, fewer than 1,000 stars, not an official package |
| Content | crypto miner, browser login stealer, setuid, not ARM64 | `curl \| sh` script, Discord/Telegram webhook, packed content |
| Virus | ClamAV finds something, or fails to scan | virus definitions more than 3 days old |
| Behavior | touches bait data (SSH keys, browser data, fake password wallet), quietly runs `curl`/`wget`/`ssh`, tries to reach the internet when only asked for its version or help | tries to reach the internet during a normal run |

After installing, the files are compared again with the ones that were checked. If they differ, they are removed.

```bash
uke-pindai pasang zellij      # check, then install
uke-pindai periksa zellij     # check only
uke-pindai perbarui zellij    # new version through the same check
uke-pindai berkas unduhan.zip # a file you downloaded yourself
uke-pindai uji                # test the scanner itself
```

**Limits:** passing means nothing suspicious was found, not a guarantee of safety. A program that waits for days before acting maliciously can still pass. This check applies only to Rustyard and `uke-pindai berkas`. The app store uses signed Fedora packages and does not go through here.
