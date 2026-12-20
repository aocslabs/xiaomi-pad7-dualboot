// SPDX-License-Identifier: MIT
// uke-slot status|mark|a|b  -- thin CLI over the reviewed slot code of uke-linux-hardware-support.
// That project's own updater only switches to slots holding its kernels; slot A here holds Android.
#define main uke_kernel_update_main
#include "kernel-update.cpp"
#undef main

// The Xiaomi bootloader counts boot tries in the primary GPT only, and Android's boot control moves
// the active flags there only. slot::snapshot() rightly refuses the stale backup this leaves.
// Copy the valid primary over the backup when nothing but the flag byte of *_a/*_b entries differs.
static bool sync_backup_gpt(int fd, uint64_t size, unsigned sector) {
    const auto last = size / sector - 1;
    const auto primary = slot::read_at(fd, sector, sector);
    auto backup = slot::read_at(fd, last * sector, sector);
    slot::header(primary, 1, last); slot::header(backup, last, 1);
    const uint64_t count = le32(primary, 80), at = le64(primary, 72) * sector, copy = le64(backup, 72) * sector;
    need(count && count <= 4096 && le32(primary, 84) == 128 && le32(backup, 80) == count && le32(backup, 84) == 128 &&
         at >= 2 * sector && at + count * 128 <= le64(primary, 40) * sector &&
         copy > le64(primary, 48) * sector && copy + count * 128 <= last * sector, "Unsupported GPT layout");
    const auto good = slot::read_at(fd, at, count * 128), stale = slot::read_at(fd, copy, count * 128);
    need(crc32(0, good.data(), good.size()) == le32(primary, 88), "Primary GPT array CRC mismatch");
    if (good == stale) return false;
    for (size_t i = 0; i < good.size(); ++i) {
        if (good[i] == stale[i]) continue;
        std::string name;
        for (size_t c = i / 128 * 128 + 56; c < i / 128 * 128 + 128 && good[c]; c += 2) name += char(good[c]);
        need(i % 128 == 54 && (name.ends_with("_a") || name.ends_with("_b")), "GPT copies differ outside slot flags");
    }
    const uint32_t array_crc = htole32(le32(primary, 88));
    memcpy(backup.data() + 88, &array_crc, 4);
    std::fill(backup.begin() + 16, backup.begin() + 20, 0);
    const uint32_t header_crc = htole32(crc32(0, backup.data(), le32(backup, 12)));
    memcpy(backup.data() + 16, &header_crc, 4);
    slot::write_at(fd, copy, good); slot::write_at(fd, last * sector, backup);  // primary is never touched
    (void)slot::snapshot(fd, size, sector);
    return true;
}

int main(int argc, char **argv) {
    try {
        if (argc == 3 && std::string(argv[1]) == "--sync-file") {  // test entry point: image of a 4K-sector LUN
            need(fs::is_regular_file(argv[2]), "Regular file required");
            Fd file{open(argv[2], O_RDWR | O_CLOEXEC)}; need(file.value >= 0, "Cannot open image");
            std::cout << (sync_backup_gpt(file.value, fs::file_size(argv[2]), 4096) ? "synced\n" : "already equal\n");
            return 0;
        }
        const std::string cmd = argc == 2 ? argv[1] : "";
        need(cmd == "status" || cmd == "mark" || cmd == "a" || cmd == "b", "Usage: uke-slot status|mark|a|b");
        need(geteuid() == 0, "Root required");
        const auto controller = ufs_controller(fs::path("/sys/class/block") / partition("boot_a").first);
        auto bsg = ufs_bsg(controller);
        // The two LUNs metadata() manages on this tablet. The XBL LUNs (sdb, sdc) are left alone.
        if (cmd != "status") for (const char *member : {"boot_a", "vbmeta_system_a"}) {
            const auto disk = "/dev" / fs::canonical(fs::path("/sys/class/block") / partition(member).first).parent_path().filename();
            Fd lun{open(disk.c_str(), O_RDWR | O_CLOEXEC)}; need(lun.value >= 0, "Cannot open slot LUN");
            uint64_t bytes = 0; int sector = 0;
            need(!ioctl(lun.value, BLKGETSIZE64, &bytes) && !ioctl(lun.value, BLKSSZGET, &sector), "Cannot size slot LUN");
            if (sync_backup_gpt(lun.value, bytes, sector)) std::cout << "Backup GPT of " << disk.filename().string() << " synced\n";
        }
        auto disks = metadata(controller, cmd != "status");
        // The kernel forces its own command line; bootloader values only show up in bootconfig.
        std::string boot_info = read_text("/proc/bootconfig");
        for (size_t at; (at = boot_info.find(" = \"")) != std::string::npos;) boot_info.replace(at, 4, "=");
        std::erase(boot_info, '"');
        const unsigned running = slot::current(boot_info);
        const unsigned selected = slot::boot_lun(bsg.value) - 1;
        slot::Disk *boot = nullptr;
        for (auto &d : disks) if (d->gpt->parts.contains("boot_a")) boot = d->gpt.get();
        need(boot, "boot_a/boot_b metadata not found");
        for (auto &d : disks) d->gpt->require_selected(selected);

        if (cmd == "status") {
            std::cout << "running=" << "ab"[running] << " next=" << "ab"[selected] << '\n';
            for (const char *n : {"boot_a", "boot_b"}) {
                const auto f = boot->parts.at(n).attrs;
                std::cout << n << " successful=" << bool(f & slot::successful) << " unbootable=" << bool(f & slot::unbootable)
                          << " retries=" << ((f & slot::retries) >> 51) << '\n';
            }
            return 0;
        }
        CriticalSignals signals;
        if (cmd == "mark") {
            if (selected != running) { std::cout << "Other slot already selected; not marking\n"; return 0; }
            if (boot->parts.at(running ? "boot_b" : "boot_a").attrs & slot::successful) return 0;
            boot->success(running);
            try { boot->commit(); } catch (...) { boot->restore(); throw; }
            return 0;
        }
        const unsigned target = cmd == "b";
        if (selected == target) { std::cout << "Slot " << cmd << " already selected\n"; return 0; }
        need(!(boot->parts.at(target ? "boot_b" : "boot_a").attrs & slot::unbootable), "Target slot is marked unbootable");
        std::vector<SlotMetadata *> changed;
        for (auto &d : disks) if (d->gpt->prepare(selected, target)) changed.push_back(d.get());
        need(!changed.empty(), "No slot metadata to change");
        try {
            for (auto *d : changed) d->gpt->commit();
            (void)slot::boot_lun(bsg.value, target + 1);
        } catch (const std::exception &e) {
            for (auto *d : changed) d->gpt->restore();
            (void)slot::boot_lun(bsg.value, selected + 1);
            throw std::runtime_error(std::string("Switch failed, previous slot restored: ") + e.what());
        }
        std::cout << "Next boot: slot " << cmd << '\n';
    } catch (const std::exception &e) { std::cerr << "uke-slot: " << e.what() << '\n'; return 1; }
}
