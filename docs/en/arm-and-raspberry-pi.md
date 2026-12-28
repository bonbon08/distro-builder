# ARM and Raspberry Pi

[Deutsch](../arm-und-raspberry-pi.md) | **English**

Under **Allgemein → Zielplattform** (General → Target platform) you choose which hardware to build for:

| Platform | Result | Base |
|---|---|---|
| **x86_64** (default) | bootable ISO with live system and graphical installer | Arch Linux, archiso |
| **ARM64 (UEFI)** | fully installed disk image (`.img.zst` or `.img.xz`), GPT, GRUB | Arch Linux ARM, `ArchLinuxARM-aarch64-latest` |
| **Raspberry Pi 4/400/5** | fully installed SD card image, MBR, Raspberry Pi firmware | Arch Linux ARM, `ArchLinuxARM-rpi-aarch64-latest` |
| **CMF Phone 1 (Nothing)** | `userdata` image (`.simg`) and boot images for fastboot, see [CMF Phone 1](cmf-phone1.md) | Arch Linux ARM via [cmf-phone1-arch](https://github.com/bonbon08/cmf-phone1-arch) |

There is no installer for ARM: the image contains a completely configured system. Write it to an SD card, USB
stick or SSD and boot it directly.

```bash
# for example with Raspberry Pi Imager ("Use custom") or:
zstd -dc myos-1.0-rpi-2026.10.28.img.zst | sudo dd of=/dev/sdX bs=4M status=progress conv=fsync
```

On first boot, `<id>-growfs.service` expands the root partition to the whole medium.

## Requirements on the build machine

Building still happens on Arch Linux (x86_64). The ARM programs run under QEMU emulation:

```bash
sudo pacman -S --needed arch-install-scripts qemu-user-static qemu-user-static-binfmt
```

On the **Bauen** (Build) page, the "Installieren" (Install) button does this. An ARM64 computer with Arch Linux
ARM needs no emulation.

## Settings

For ARM, the **Installer** page shows the settings of the finished system instead:

| Setting | Effect |
|---|---|
| User name, initial password | user with sudo rights (group `wheel`). `root` is locked. |
| Change password at first login | `chage -d 0`: the initial password must be changed immediately (not with automatic login) |
| Log in automatically | autologin via sddm, gdm or lightdm |
| Image size | size of the image file. It must hold the system, AI models, Flatpaks and container images. It grows to fill the medium on first boot. |
| Language, time zone, keyboard | set directly in the system |

Kernels:

| Platform | Kernel |
|---|---|
| ARM64 | `linux-aarch64` |
| Raspberry Pi | `linux-rpi` (Pi 4/400/5) or `linux-rpi-16k` (Pi 5 only, slightly faster) |

Not available on ARM (the check reports it): NVIDIA drivers, CUDA/ROCm, multilib and Steam. Arch Linux ARM has no
testing repositories; the setting is ignored. Instead of `[multilib]`, the `pacman.conf` contains `[alarm]` and `[aur]`.

> Not every Arch package exists for ARM. "Prüfen" (Check) on the **Pakete** (Packages) page queries the x86_64
> repositories of your computer, so for ARM it is only an indication. An unknown package aborts the build with
> `target not found`.

## How the image is created

Instead of an archiso profile, `profile.generate()` creates:

```
~/DistroBuilder/<id>/
  build.sh               builds the image (sudo bash build.sh)
  profile/airootfs/      branding, settings, services, models, container images
  profile/pacman.conf    for Arch Linux ARM (Architecture = aarch64)
  profile/packages.txt   packages to install
  profile/setup.sh       setup inside the image (runs via arch-chroot)
  cache/ArchLinuxARM-…   base system (only downloaded again if it changed)
  out/<id>-<version>-<platform>-<date>.img.zst
```

`build.sh`:

1. downloads the Arch Linux ARM base system and checks the MD5 and, if `gpg` and the key server are available, the signature (key `68B3537F39A313B3E574D06777193F152BDBE6A6`)
2. creates an image file: 512 MB FAT32 for `/boot` plus ext4 for `/`
3. unpacks the base system and copies `profile/airootfs` into it
4. optionally downloads the Flatpak apps for aarch64 (see [Flatpak and Distrobox](flatpak-and-distrobox.md))
5. runs `setup.sh` via `arch-chroot`: package keys, kernel, packages, locale, users, services, `fstab`, bootloader (`cmdline.txt`/`config.txt` on the Pi, GRUB for ARM64)
6. removes the package cache, pacman keys, SSH host keys and `machine-id`; each device creates its own on first boot
7. compresses the image with zstd or xz (compression setting)

Under emulation, installing the packages takes much longer than for an ISO, often 30–60 minutes with a desktop.

Container images are downloaded for `linux/arm64` (separate cache `cache/images-arm64`). AI models are independent
of the platform.
