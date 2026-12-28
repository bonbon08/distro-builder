# Distro Builder

[Deutsch](README.md) | **English**

A construction kit for your own Linux distribution based on **Arch Linux**. In a
GTK4/libadwaita interface you put together the name, logo, repositories, packages, desktop,
AI models and containers. Distro Builder turns this into a bootable **ISO with its own graphical
installer** for PCs, a **ready-made image for ARM64 and the Raspberry Pi**, or a **flashable
system for the CMF Phone 1**.

![Branding page with fastfetch preview](docs/screenshots/builder-branding.png)

- **Branding:** name, `/etc/os-release`, logo for fastfetch/neofetch (image, character graphics or ASCII art), accent colour, wallpaper, boot menu, motd
- **Repositories:** core, extra, multilib, testing, your own mirror, custom repos with SigLevel and ordering
- **Your own mirror server:** built-in caching proxy or full rsync mirror for your machines, your own package repository (e.g. for AUR packages you built), headless via `distro-builder --mirror-server` or as an nginx/Docker bundle for your own server
- **Packages:** kernel (linux, lts, zen, hardened), desktop (KDE Plasma, GNOME, Xfce, Cinnamon, LXQt, [Nothing](https://github.com/bonbon08/Nothing_Wayland)), graphics drivers (Mesa, AMD, Intel, NVIDIA), package collections, package search
- **AI:** Ollama with CPU, CUDA, ROCm or Vulkan. Models such as Llama, Qwen, Gemma or Mistral are **packed directly into the ISO**. PyTorch and Jupyter are optional.
- **Containers:** Docker or Podman, preloaded images, container apps as Compose stacks (Open WebUI, Portainer, SearXNG or your own)
- **Platforms:** x86_64 (ISO with installer), ARM64 with UEFI and Raspberry Pi 4/400/5 (ready-made disk image based on Arch Linux ARM), CMF Phone 1 (userdata and boot images via [cmf-phone1-arch](https://github.com/bonbon08/cmf-phone1-arch))
- **Flatpak:** apps from Flathub or your own Flatpak remotes, optionally preinstalled, plus Discover or GNOME Software
- **Distrobox:** Ubuntu, Fedora, Debian and others as containers that are set up at first login
- **Live system:** optionally **without an installer** (rescue, kiosk or gaming ISO), custom user name and password (stored only as a SHA-512 hash), sudo rule, autologin, `copytoram`
- **Graphical installer:** installs **offline directly from the ISO**, multiple disks (`/home`, data drives, btrfs RAID 1), **LUKS2 encryption**, ext4 or btrfs, GRUB or systemd-boot
- **Building:** one click, progress and log, then test the ISO directly in QEMU

> **Project status 0.2.0: early version.** Profile generation, user interfaces and downloads are
> tested (see [Development](#development)). The complete path from ISO build to installation on real
> hardware has not been tested extensively yet. Try your ISO in a VM first.
> The installer **completely erases the disks you select**.

## Installation

### Arch Linux

```bash
git clone https://github.com/bonbon08/distro-builder.git
cd distro-builder
makepkg -si
```

The finished package is also available under [Releases](https://github.com/bonbon08/distro-builder/releases)
(`sudo pacman -U distro-builder-*.pkg.tar.zst`).

### Directly from the source folder

```bash
sudo pacman -S --needed rust gtk4 libadwaita archiso
cargo build --release --workspace
cargo run --release -p distro-builder
```

Requires Rust/Cargo, GTK ≥ 4.12, libadwaita ≥ 1.5, `archiso` and `polkit` (for `pkexec`).
ISOs can only be built on Arch Linux or an Arch-based distribution, because `mkarchiso` needs pacman.

Optional:

| Package | Purpose |
|---|---|
| `skopeo` (or docker/podman) | pack container images into the ISO |
| `qemu-desktop`, `edk2-ovmf` | start the finished ISO with "In VM testen" (test in VM, UEFI) |
| `qemu-user-static`, `qemu-user-static-binfmt` | build ARM64/Raspberry Pi images |
| `flatpak` | include Flatpak apps at build time |

## Quick start

The interface is in German; the labels below are given as they appear, with a translation.

1. Start `distro-builder`.
2. **Allgemein** (General): enter a name and choose the target platform (x86_64, ARM64 or Raspberry Pi). The ID used in file names is generated automatically.
3. **Branding:** choose a logo and wallpaper. The preview shows what fastfetch will look like.
4. **Pakete** (Packages): choose desktop and kernel, add collections and your own packages.
5. Optional, **Container & KI** (Containers & AI): Ollama and models, Docker and container apps.
6. Optional, **Flatpak & Distrobox:** Flatpak apps and Distrobox containers.
7. **Bauen** (Build): click "ISO bauen" or "Image bauen" and enter the password for `pkexec`.
8. The result is in `~/DistroBuilder/<id>/out/`. Start an ISO directly in QEMU with **In VM testen**; write an ARM image to an SD card or USB stick.

Save projects as JSON with Ctrl+S. The latest state is saved automatically when you close the app.

<p>
  <img src="docs/screenshots/builder-extras.png" width="49%" alt="Containers and AI">
  <img src="docs/screenshots/builder-repos.png" width="49%" alt="Repositories">
</p>

### The installer in the live system

<p>
  <img src="docs/screenshots/installer-welcome.png" width="49%" alt="Installer: welcome">
  <img src="docs/screenshots/installer-options.png" width="49%" alt="Installer: options">
</p>

Welcome → region → disks → options → user → summary → installation.

## How it works

1. Distro Builder copies the official archiso profile `releng` to `~/DistroBuilder/<id>/profile` and adapts it: packages, `pacman.conf`, branding, live user with autologin, NetworkManager and installer.
2. AI models and container images are downloaded to `~/DistroBuilder/<id>/cache` and placed in the profile.
3. `build.sh` calls `mkarchiso` through `pkexec`. You can also run `sudo bash build.sh` yourself, for example after editing the profile by hand.

For ARM64 and the Raspberry Pi, a finished disk image is created instead of an ISO: the Arch Linux ARM
base system is unpacked into an image file and set up with `arch-chroot` under QEMU emulation.

## Documentation

More documentation:

- [Architecture and generated files](docs/en/architecture.md)
- [Live system](docs/en/live-system.md): live system only, live user and password, copytoram
- [Your own mirror server](docs/en/mirror-server.md): caching proxy, full mirror, package repo, permanent operation
- [The graphical installer](docs/en/installer.md): partitioning, encryption, offline installation
- [AI and containers](docs/en/ai-and-containers.md): Ollama, models, Docker/Podman, Compose stacks
- [Flatpak and Distrobox](docs/en/flatpak-and-distrobox.md)
- [ARM and Raspberry Pi](docs/en/arm-and-raspberry-pi.md): platforms, disk images, requirements
- [CMF Phone 1](docs/en/cmf-phone1.md): build the phone image, flash it, second stage
- [Nothing desktop](docs/en/nothing-desktop.md): how nothing-de is built
- [Project file (JSON)](docs/en/project-file.md): all settings
- [Troubleshooting](docs/en/troubleshooting.md)
- [Changelog](CHANGELOG.md)

## Development

```bash
make check                     # = cargo test --release --locked --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked
```

The ARM image tests always run. The ISO profile tests (`distro-builder-core`) use the releng template from
`/usr/share/archiso/configs/releng` and are `#[ignore]`d by default because they need `archiso`. Set
`DISTRO_BUILDER_RELENG` for a different path; run them with
`cargo test -p distro-builder-core -- --include-ignored`. GitHub CI runs formatting, linting and tests
(including the profile tests) in an `archlinux` container.

```
Cargo.toml                          workspace with four crates
crates/
  distro-builder-core/              configuration, profile generation, downloads (library)
    src/config.rs                  defaults, presets, package lists, validation
    src/profile.rs                 generates the archiso profile or the ARM image profile
    src/fetch.rs                   downloads Ollama models and container images
    src/passwd.rs                  SHA-512-crypt for password hashes
    src/mirror.rs                  mirror server (HTTP, caching proxy), own repo, server bundle
    src/installer_conf.rs          shared JSON schema for /etc/distro-installer.json
    templates/                     shell scripts for the ISO (branding, live setup) and ARM image (build, setup)
  distro-builder/                   GTK4/libadwaita interface (binary "distro-builder")
  distro-installer/                 graphical installer in the live system (binary "distro-installer")
  distro-installer-backend/         root backend of the installer (partitioning, pacstrap, bootloader)
docs/                                documentation (German; English in docs/en/)
```

Please report bugs and ideas as an [issue](https://github.com/bonbon08/distro-builder/issues).

## Notes

- Distro Builder is an independent project and is not affiliated with Arch Linux. Before publishing a distribution, read the [Arch Linux trademark policy](https://terms.archlinux.org/docs/trademark-policy/).
- AUR packages cannot be included directly. Build them yourself and provide them through your own package repository on the [mirror server](docs/en/mirror-server.md#your-own-package-repository).

## License

[MIT](LICENSE)
