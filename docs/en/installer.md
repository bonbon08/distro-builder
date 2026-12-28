# The graphical installer

[Deutsch](../installer.md) | **English**

The installer is a GTK4/libadwaita app in the ISO. It is included if "Installer einbinden" (Include installer) is active under
**Installer** **and** a desktop has been selected. Without a desktop, only `archinstall` from the Arch ISO is available in the
live system. With "Nur Live-System" (Live system only) there is no installer at all (see [Live system](live-system.md)).

> ⚠️ The installer **completely erases all disks** that you select as the system disk or as an additional disk. Existing
> partitions cannot be reused, and there is no manual partitioning.

## Steps

| Page | Contents |
|---|---|
| Welcome | logo, welcome text, internet connection check |
| Region | language (all UTF-8 locales), time zone, keyboard layout with test field |
| Disks | system disk and use of the other disks |
| Options | file system, swap file, encryption, bootloader, installation source |
| User | name, user name, computer name, password, root password, automatic login |
| Summary | everything at a glance, confirmation dialog |
| Installation | progress and expandable log |
| Done | restart (or an error message with the log) |

Disks of 8 GB or more are shown. The boot medium itself, write-protected devices, and loop, zram and optical drives are hidden.

## Partitioning

All disks use GPT.

**System disk, UEFI**

| No. | Size | Type | Contents |
|---|---|---|---|
| 1 | 1 GB | EFI (`ef00`) | FAT32, mounted as `/boot` (kernel and initramfs are stored here) |
| 2 | rest | Linux root (`8304`) or LUKS (`8309`) | system |

**System disk, BIOS**

| No. | Size | Type | Contents |
|---|---|---|---|
| 1 | 1 MB | BIOS boot (`ef02`) | space for GRUB |
| 2 | 1 GB | Linux (`8300`) | ext4, `/boot` (unencrypted so that GRUB can read it) |
| 3 | rest | Linux root or LUKS | system |

**Additional disks:** one partition each, covering the whole disk.

| Use | Result |
|---|---|
| `/home (Benutzerdaten)` (user data) | separate file system for `/home` (at most one disk) |
| `Datenlaufwerk (/data)` (data drive) | `/data`, `/data2`, `/data3` … |
| `btrfs-Spiegel (RAID 1)` (btrfs mirror) | combined with the system partition into one btrfs file system with `-d raid1 -m raid1` (btrfs only) |

## File systems

**ext4**: one partition for `/`.

**btrfs** with zstd compression and `noatime`:

| Subvolume | Mount point |
|---|---|
| `@` | `/` |
| `@home` | `/home` (omitted if a separate `/home` disk is selected) |
| `@log` | `/var/log` |
| `@pkg` | `/var/cache/pacman/pkg` |
| `@snapshots` | `/.snapshots` |
| `@swap` | `/swap` (only with a swap file) |

With btrfs, `btrfs-scrub@-.timer` is also enabled.

**Swap file** (0–128 GB): ext4 → `/swapfile`, btrfs → `/swap/swapfile`. A swap file is not possible on btrfs RAID.
Independently of this, zram is available if it is enabled in the builder; `zswap.enabled=0` is then set as well.

## Encryption (LUKS2)

- The system partition (and the RAID mirror, if any) is encrypted with LUKS2 and your passphrase.
- It is unlocked in the initramfs with `sd-encrypt` through `rd.luks.name=<UUID>=cryptroot` (`cryptroot2` and so on for mirrors). systemd asks for the password **once** and tries it on all devices.
- `/home` and data drives get a random 512-byte key file in `/etc/cryptsetup-keys.d/<name>.key` on the encrypted system and an entry in `/etc/crypttab`. The passphrase is added as a second key so that you can open the disk by hand if necessary.
- `/boot` stays unencrypted: the EFI partition, or a separate ext4 partition with BIOS.
- The password is either the user password (at least 8 characters) or a separate one.

## Installation sources

### Offline from the ISO (default)

1. `airootfs.sfs` from the boot medium (or from `copytoram`) is unpacked into the target system with `unsquashfs`.
2. Live files from `live_files` and `live_dirs` are deleted: autologin, installer, archiso hooks, releng services and so on.
3. The pacman keyring is created again (`pacman-key --init`, `--populate`).
4. All packages are marked as dependencies and the target packages (with groups resolved) as explicit. Orphaned packages are then removed with `pacman -Rns`. This removes `mkinitcpio-archiso`, the rescue tools, the installer dependencies and so on.
5. `mkarchiso` empties `/boot` in the image. `vmlinuz-<pkgbase>` is therefore restored from `/usr/lib/modules/*/`.

No internet access is needed. AI models, container images and packages from custom repositories are available immediately.
The pacman sync databases are missing after installation and are downloaded with the first `pacman -Syu`.

### Online (pacstrap)

`pacstrap` installs the target packages from the internet using the ISO's `pacman.conf`, which gives you the latest versions.
The branding overlay and `data_paths` (models, images) are taken from the ISO. This source can be hidden in the builder
("Online-Installation zur Auswahl anbieten", offer online installation).

## Configuration of the target system

- `genfstab -U`, swap entry, `crypttab`
- `pacman.conf` and mirror list of the ISO
- new `machine-id`
- locale (plus `en_US.UTF-8`), time zone, hardware clock, console and X11 keyboard
- hostname and `/etc/hosts`
- user in the groups `wheel`, `audio`, `video`, `storage`, `network`, `lp` and, where they exist, `docker`, `render`, `ollama`; sudo for `wheel`
- root either gets the same password or is locked
- optional automatic login (sddm, gdm or lightdm)
- all services from `services` (display manager, NetworkManager, Docker, Ollama, container stacks …)
- branding script

**Initramfs:** `/etc/mkinitcpio.conf.d/20-<id>.conf` with
`HOOKS=(base systemd autodetect microcode modconf kms keyboard sd-vconsole block [sd-encrypt] filesystems fsck)`,
then `mkinitcpio -P`.

**Bootloader**

- **GRUB**: UEFI with `--bootloader-id=<name>` plus the fallback `--removable`, BIOS on the system disk. Kernel parameters go into `GRUB_CMDLINE_LINUX`.
- **systemd-boot** (UEFI only): `bootctl install`, one normal and one emergency entry per kernel, `systemd-boot-update.service`.

## Calling the backend directly

The interface writes your choices to a temporary JSON file (with permissions `0600`, deleted afterwards) and starts:

```bash
sudo /usr/local/lib/distro-installer/distro-installer-backend selection.json
```

Example of `selection.json`:

```json
{
  "disk": "/dev/nvme0n1",
  "extra_disks": [{"path": "/dev/sda", "role": "home"}],
  "filesystem": "btrfs", "swap_gb": 8,
  "encrypt": true, "luks_password": "…",
  "bootloader": "systemd-boot", "source": "offline",
  "locale": "en_US.UTF-8", "timezone": "Europe/Berlin", "keyboard": "us",
  "fullname": "Max Sample", "username": "max", "hostname": "pc", "password": "…",
  "root_same": false, "autologin": false
}
```

The backend prints log lines. It reports progress as `##PROGRESS <0..1> <text>` and errors as `##ERROR## <text>`. On an error it
unmounts everything and closes opened LUKS containers.
