# CMF Phone 1

[Deutsch](../cmf-phone1.md) | **English**

With **Allgemein → Zielplattform → CMF Phone 1 (Nothing)** (General → Target platform), Distro Builder builds your
distribution for the CMF Phone 1 (code name Tetris, MediaTek Dimensity 7300). The hardware support comes from
[cmf-phone1-arch](https://github.com/bonbon08/cmf-phone1-arch): Nothing's Android kernel 6.1, a small initramfs, a
Halium container for GPU, modem and camera, and its own services. Distro Builder adds the name, branding, packages,
Flatpaks, containers and region.

> Flashing erases all data on the phone. The bootloader must be unlocked. Nothing OS is kept on slot a; your
> distribution runs on slot b. Read the sections "Status" and "Risks" in the README of cmf-phone1-arch first.

## Interfaces

For the phone, the **Pakete** (Packages) page shows its own set of interfaces. Each corresponds to a profile of
cmf-phone1-arch:

| Interface | Profile | Result |
|---|---|---|
| Nothing shell (phone layout) | `phone` | [Nothing_Wayland](https://github.com/bonbon08/Nothing_Wayland) in its phone layout. The second stage builds and enables it. |
| Phosh | `phone` | Phosh, as in cmf-phone1-arch without the Nothing shell |
| GNOME over RDP | `desktop` | GNOME as a headless session, accessed via RDP (port 3389) |
| Server without interface | `server` | Docker, Ollama as a container, SSH, `<hostname>.local` |

## What you have to provide yourself

These files are not in the repository because they are proprietary or too large. Put them in the cmf-phone1-arch checkout:

| Path in the checkout | Contents |
|---|---|
| `firmware/Tetris_B4.1-260928-1140/images/` | fastboot images of Nothing OS **B4.1** |
| `toolchain/clang-r487747c/` | Android Clang **r487747c** |
| `downloads/alarm/usr/bin/busybox` | static busybox from the Arch Linux ARM package `busybox` |
| Halium `system.img` (any location) | LuneOS halium_arm64, only needed in the second stage |

Enter the path to your checkout under **Allgemein → CMF Phone 1**. If the field is empty, the build clones the
repository to `<project>/cache/cmf-phone1-arch`, and the files belong there. The build downloads the base system
`ArchLinuxARM-aarch64-latest.tar.gz` itself.

The build machine (Arch Linux, x86_64) also needs:

```bash
sudo pacman -S --needed arch-install-scripts qemu-user-static qemu-user-static-binfmt \
    android-tools erofs-utils lz4 cpio git base-devel bc
```

On the **Bauen** (Build) page, the "Installieren" (Install) button installs these.

## What build.sh does

1. Fetch or update cmf-phone1-arch and check that the files listed above are present.
2. `scripts/fetch-sources.sh`: Nothing's kernel sources and the patches.
3. `scripts/build-kernel.sh` and `scripts/build-debug-boot.sh`. They only run if `kernel/`, `patches/`, `mainline/` or
   `initramfs/` have changed since the last build. Force a rebuild with `REBUILD_KERNEL=1 sudo bash build.sh`.
4. `scripts/build-rootfs.sh` with the matching profile (`PROFILE=phone|server|desktop`).
5. The root file system is enlarged to the configured image size. Distro Builder's overlay, `pacman.conf`, package list
   and Flatpaks are added, and `setup.sh` sets up packages, language, time zone, user and services in the chroot. The
   image is then shrunk to its minimum size again.
6. Result in `<project>/out/`:

```
myos-1.0-cmf-phone1-2026.11.14.simg          userdata (sparse image)
myos-1.0-cmf-phone1-2026.11.14-flash/
  boot_b.img  init_boot_b.img  vendor_boot_b.img
  flash.sh                                     flash everything, activate slot b, reboot
  zweite-stufe.sh                              second stage on the phone
```

Kernel, initramfs and vendor modules come from cmf-phone1-arch. The kernel and bootloader packages of Arch Linux ARM
are therefore not included in the image.

## Flashing and second stage

```bash
# Phone in fastboot mode (Power + Volume Down). Once beforehand, if necessary:
# cmf-phone1-arch/scripts/flash-stock.sh (stock on both slots, AVB off)
out/myos-1.0-cmf-phone1-…-flash/flash.sh
```

After the first boot the screen stays black. This is intended: the GPU wlroots, libhybris and the modem plugin still
have to be built on the phone. The phone can be reached over USB at `172.16.42.1`. Give your computer the address
`172.16.42.2/24` on the USB network, share the internet connection
(`sudo cmf-phone1-arch/scripts/host-nat.sh up`) and start the second stage:

```bash
out/myos-1.0-cmf-phone1-…-flash/zweite-stufe.sh /path/to/halium/system.img
```

`zweite-stufe.sh` calls `scripts/setup-phone.sh`. For Phosh, `PHOSH=1` is set; for the Nothing shell, `NOTHING_SRC` is
set to the configured Nothing_Wayland checkout. With the GNOME profile, the script waits for the phone after the reboot
and then runs `scripts/setup-desktop.sh`. The file contains the sudo password of the phone and is therefore readable
only by you (`chmod 700`).

## Settings and limits

| Setting | On the phone |
|---|---|
| User | always `alarm` (UID 1000), because the services of cmf-phone1-arch require it. SSH is on. |
| Initial password | set for `alarm` and passed to the second stage. It must not contain `'` and does not expire. |
| Automatic login | not available. cmf-phone1-arch starts the session itself. |
| Image size | space during the build (at least 8 GB). The finished image is shrunk and grows on the phone to the whole userdata partition through `tetris-growfs`. |
| Graphics driver | Mesa only. cmf-phone1-arch uses the GPU (Mali-G615) through libhybris. |
| Kernel | `tetris-6.1`, built from Nothing's sources |
| Hostname | replaces `tetris`; the phone is then called `<hostname>.local` on the LAN |

Arch Linux ARM has no Ollama package. In the server profile, cmf-phone1-arch therefore runs Ollama as a container
(`tetris-ai.service`).
