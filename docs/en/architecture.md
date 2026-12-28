# Architecture

[Deutsch](../architektur.md) | **English**

Distro Builder consists of two parts:

1. **Builder** (runs on your computer): GTK interface, profile generator and downloader
2. **Live system and installer** (run in the ISO): the binaries `distro-installer` and
   `distro-installer-backend`, which the builder copies into the profile when generating it

```
 Interface (crates/distro-builder)
      │  project JSON (distro-builder-core::config)
      ▼
 profile.generate() ──► ~/DistroBuilder/<id>/profile/   (archiso profile)
      │
 fetch.prepare_assets() ──► cache/ ──► profile/airootfs/…  (models, images)
      │
 pkexec bash build.sh ──► mkarchiso ──► out/<id>-<version>-<date>-x86_64.iso
```

For ARM64 and the Raspberry Pi the process is different: instead of using archiso, `build.sh` builds a disk
image from Arch Linux ARM. See [ARM and Raspberry Pi](arm-and-raspberry-pi.md) for details.

## Project folder

```
~/DistroBuilder/<id>/
  project.json     copy of the settings from the last generation
  build.sh         calls mkarchiso (can also be used by hand: sudo bash build.sh)
  profile/         generated archiso profile
  cache/ollama/    downloaded models (Ollama format)
  cache/images/    container images as docker-archive (.tar)
  work/            working folder of mkarchiso (deleted after the build)
  out/             finished ISO files
  mirror/          your own mirror server: cache/, archlinux/, repo/, server-kit/
```

`profile/` is rebuilt completely every time it is generated. Your own changes to the profile are therefore lost
if you click "Profil erzeugen" (generate profile) or "ISO bauen" (build ISO) again afterwards. `cache/` is kept;
models and images are only downloaded once.

## The generated profile

It is based on `/usr/share/archiso/configs/releng`, the profile of the official Arch ISO.
`distro-builder-core::profile::generate()` changes the following:

| File | Change |
|---|---|
| `profiledef.sh` | `iso_name`, `iso_label`, `iso_publisher`, `iso_application`, `iso_version`, compression (zstd or xz), additional `file_permissions` |
| `packages.x86_64` | releng packages (or a slim list) **plus all packages of the target system** plus installer dependencies |
| `pacman.conf` | generated from the repository settings; the same file ends up as `/etc/pacman.conf` in the system |
| `efiboot/`, `grub/`, `syslinux/` | "Arch Linux" is replaced by your name, `syslinux/splash.png` by the wallpaper (640×480) |
| `airootfs/` | see below |

The live system contains all packages of the target system. Only this lets the installer work offline: it copies
the live image and then removes the packages that are only needed in the live system.

### airootfs: branding (live system and installed system)

These files are placed in the profile twice: directly in `airootfs/` and as a copy in
`airootfs/usr/share/<id>/overlay/`. The installer needs the copy for online installation.

| Path | Purpose |
|---|---|
| `/usr/share/<id>/os-release` | template for `/usr/lib/os-release` |
| `/usr/local/bin/<id>-apply-branding` | writes `os-release`, `lsb-release` and `GRUB_DISTRIBUTOR` |
| `/etc/pacman.d/hooks/90-<id>-branding.hook` | runs the script again after updates of `filesystem`, `grub` and `lsb-release` |
| `/usr/share/<id>/logo.png`, `/usr/share/pixmaps/<id>.png` | logo, also used as `LOGO=<id>` in os-release |
| `/usr/share/<id>/logo.txt` | ASCII logo |
| `/etc/xdg/fastfetch/config.jsonc` | system-wide fastfetch configuration |
| `/usr/local/bin/neofetch` | alias: calls fastfetch |
| `/usr/local/bin/fastfetch` | only in image mode: real pixels in Kitty/Konsole/WezTerm/Ghostty, otherwise chafa |
| `/usr/share/<id>/wallpaper.*`, `/usr/local/bin/<id>-set-wallpaper`, `/etc/xdg/autostart/<id>-wallpaper.desktop` | sets the wallpaper once per user (KDE, GNOME, Xfce, Cinnamon, LXQt) |
| `/etc/motd` | welcome text |
| `/etc/systemd/zram-generator.conf` | zram swap |
| `/etc/systemd/system/ollama.service.d/10-<id>.conf` | Ollama model path (see [AI and containers](ai-and-containers.md)) |
| `/etc/<id>/compose/…`, `<id>-compose@.service`, `<id>-container-import.service` | containers |
| `/usr/local/bin/<id>-flatpak-setup`, `<id>-flatpak-setup.service` | Flatpak remotes and apps on first start (see [Flatpak and Distrobox](flatpak-and-distrobox.md)) |
| `/etc/<id>/distrobox.ini`, `/etc/systemd/user/<id>-distrobox.service` | Distrobox containers at first login |

### airootfs: live system only

| Path | Purpose |
|---|---|
| `/usr/local/bin/live-setup` + `live-setup.service` | creates the live user at boot (name, password hash and sudo as described in [Live system](live-system.md)) |
| `/etc/systemd/system/getty@tty1.service.d/autologin.conf` | console autologin as the live user (absent if autologin is off) |
| `/etc/systemd/system/display-manager.service` | link to sddm, gdm or lightdm |
| `/etc/sddm.conf.d/autologin.conf` or gdm/lightdm | automatic login as the live user |
| `/usr/local/bin/distro-installer`, `/usr/local/lib/distro-installer/distro-installer-backend` | the installer (precompiled binaries, not templates) |
| `/etc/distro-installer.json` | configuration for the installer, see below |
| `/usr/share/applications/distro-installer.desktop` (+ autostart) | launcher |
| `/etc/vconsole.conf`, `/etc/X11/xorg.conf.d/00-keyboard.conf` | keyboard layout in the live system |

With a desktop, `systemd-networkd`/`iwd` from releng is replaced by NetworkManager.

### /etc/distro-installer.json

The link between builder and installer:

```json
{
  "name": "NebulaOS", "id": "nebulaos", "hostname": "nebula", "logo": "/usr/share/nebulaos/logo.png",
  "packages": ["base", "linux", "…"],
  "services": ["NetworkManager.service", "sddm.service", "ollama.service", "…"],
  "kernel_params": ["zswap.enabled=0"],
  "data_paths": ["/var/lib/ollama/models"],
  "live_files": ["/etc/mkinitcpio.conf.d/archiso.conf", "…"],
  "live_dirs": ["/etc/systemd/system/getty@tty1.service.d", "…"],
  "defaults": {"source": "offline", "encrypt": false, "bootloader": "grub", "filesystem": "ext4", "…": "…"}
}
```

- `packages`: packages of the target system. Offline, they are marked as explicitly installed; everything else is removed as orphaned.
- `live_files` / `live_dirs`: deleted after the offline copy. Computed from all files of the releng `airootfs` (except `passwd`, `shadow`, `resolv.conf`, timesyncd/resolved and others) plus the live files of Distro Builder.
- `data_paths`: copied from the ISO to the target system during online installation.

## Permissions

`mkarchiso` copies `airootfs` with `--no-preserve=ownership,mode`. All executable files are therefore set to
`0:0:755` through `file_permissions+=(…)` in `profiledef.sh`.

## Who runs with which privileges

| Step | User |
|---|---|
| Interface, profile generation, downloads | you |
| `build.sh` / `mkarchiso` | root via `pkexec`; `out/` belongs to you again afterwards |
| Installer interface | `live` |
| Installer backend | root via `sudo -n` (the user `live` may do this without a password) |
