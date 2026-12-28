# Project file

[Deutsch](../projektdatei.md) | **English**

A project is a JSON file (menu → "Projekt speichern unter …" (Save project as), Ctrl+S). Missing keys are filled with default values
when loading, so older projects remain valid. At build time a copy is saved as `~/DistroBuilder/<id>/project.json`. The interface
saves the latest state automatically in `~/.config/distro-builder/autosave.json`.

## All settings

| Key | Default | Meaning |
|---|---|---|
| `general.name` | `"MeinOS"` | display name of the distribution |
| `general.id` | `"meinos"` | `[a-z0-9-]`, at most 31 characters; ISO name, paths, service names |
| `general.version` | `"1.0"` | version (`VERSION_ID`, ISO version) |
| `general.publisher` | `""` | ISO publisher (default: name) |
| `general.homepage` | `""` | `HOME_URL` |
| `general.support_url` | `""` | `SUPPORT_URL` |
| `general.bug_url` | `""` | `BUG_REPORT_URL` |
| `general.hostname` | `"meinos"` | hostname in the live system and suggestion in the installer |
| `branding.logo` | `""` | path to the logo (converted to PNG, at most 512 px) |
| `branding.logo_mode` | `"image"` | `image` · `chafa` · `ascii` · `builtin` |
| `branding.ascii_logo` | `"  __  __      _       ___  ____\n \| …"` | ASCII logo for `ascii` |
| `branding.color` | `"#1793d1"` | accent colour `#rrggbb` |
| `branding.wallpaper` | `""` | path to the wallpaper |
| `branding.motd` | `"Willkommen bei MeinOS!"` | contents of `/etc/motd` |
| `branding.fastfetch_on_terminal` | `true` | fastfetch in new terminals |
| `repos.core` | `true` | always active |
| `repos.extra` | `true` |  |
| `repos.multilib` | `false` | 32-bit |
| `repos.core_testing` | `false` |  |
| `repos.extra_testing` | `false` |  |
| `repos.mirror` | `""` | your own `Server =` entry instead of the mirror list |
| `repos.custom` | `[]` | list of `{name, server, siglevel, first}` |
| `packages.kernel` | `"linux"` | `linux` · `linux-lts` · `linux-zen` · `linux-hardened`; ARM: `linux-aarch64`, Raspberry Pi: `linux-rpi` · `linux-rpi-16k`; CMF Phone 1: `tetris-6.1` (from cmf-phone1-arch) |
| `packages.desktop` | `"kde"` | `none` · `kde` · `gnome` · `xfce` · `cinnamon` · `lxqt` · `nothing`; CMF Phone 1: `nothing` · `phosh` · `gnome` (desktop profile, RDP) · `none` (server profile) |
| `packages.presets` | `["audio", "firefox", "fonts", "utils"]` | collections: `audio`, `bluetooth`, `printing`, `firefox`, `chromium`, `office`, `media`, `fonts`, `flatpak`, `dev`, `utils`, `gaming` |
| `packages.custom` | `""` | your own packages, separated by spaces/lines |
| `packages.rescue_tools` | `true` | releng package list instead of the minimal list in the live system |
| `packages.gpu` | `"mesa"` | `mesa` · `amd` · `intel` · `nvidia` |
| `packages.nothing_src` | `""` | Nothing desktop: local checkout of [Nothing_Wayland](https://github.com/bonbon08/Nothing_Wayland); empty = download from GitHub |
| `installer.enabled` | `true` | `true` = live system with installer (needs a desktop), `false` = live system only |
| `installer.autostart` | `true` | open the installer automatically in the live system |
| `installer.locale` | `"de_DE.UTF-8"` | default value |
| `installer.timezone` | `"Europe/Berlin"` | default value |
| `installer.keyboard` | `"de"` | X11 layout, default value and live keyboard |
| `installer.filesystem` | `"ext4"` | `ext4` · `btrfs` |
| `installer.zram` | `true` | zram swap |
| `installer.source` | `"offline"` | `offline` · `online` |
| `installer.allow_online` | `true` | offer the online source |
| `installer.encrypt` | `false` | preselect encryption |
| `installer.bootloader` | `"grub"` | `grub` · `systemd-boot` |
| `installer.swap_gb` | `0` | swap file in GB |
| `installer.welcome` | `"Dieser Assistent installiert das Sys…"` | text on the welcome page |
| `containers.engine` | `"none"` | `none` · `docker` · `podman` |
| `containers.preload` | `true` | pack images into the ISO |
| `containers.images` | `""` | additional images, one per line |
| `containers.stacks` | `[]` | list of `{name, title, compose, autostart, url}` |
| `ai.ollama` | `false` | install Ollama |
| `ai.accel` | `"cpu"` | `cpu` · `cuda` · `rocm` · `vulkan` |
| `ai.models` | `[]` | model names, e.g. `llama3.2:3b` |
| `ai.expose` | `false` | `OLLAMA_HOST=0.0.0.0` |
| `ai.dev` | `false` | PyTorch, Jupyter and others |
| `live.username` | `"live"` | user of the live system |
| `live.password_hash` | `""` | SHA-512-crypt hash (`$6$…`), empty = no password; never plain text |
| `live.autologin` | `true` | desktop/console without a login screen |
| `live.sudo` | `"nopasswd"` | `nopasswd` · `password` · `none`; always `nopasswd` with the installer |
| `live.copytoram` | `false` | boot parameter `copytoram` |
| `mirror_server.enabled` | `false` | distribution uses your own mirror |
| `mirror_server.mode` | `"proxy"` | `proxy` (caching proxy) · `full` (rsync, x86_64 only) |
| `mirror_server.url` | `""` | address of the mirror, e.g. `http://192.168.1.10:8080` |
| `mirror_server.port` | `8080` | port of the built-in server |
| `mirror_server.upstream` | `""` | source of the proxy in pacman format, empty = default of the platform |
| `mirror_server.rsync_upstream` | `"rsync://ftp.halifax.rwth-aachen.de/archlinux/"` | source of the full mirror |
| `mirror_server.fallback` | `true` | enter official mirrors as a fallback |
| `mirror_server.own_repo` | `false` | serve your own package repository `[<id>]` |
| `flatpak.enabled` | `false` | set up Flatpak |
| `flatpak.flathub` | `true` | Flathub as a remote |
| `flatpak.store` | `true` | install Discover or GNOME Software |
| `flatpak.preload` | `true` | download apps at build time and include them |
| `flatpak.remotes` | `[]` | your own remotes: list of `{name, url}` (URL of a `.flatpakrepo` file) |
| `flatpak.apps` | `[]` | app IDs, e.g. `org.gimp.GIMP` or `remote:app.id` |
| `distrobox.enabled` | `false` | install Distrobox |
| `distrobox.boxes` | `[]` | list of `{name, image, packages, export}` |
| `image.username` | `"user"` | ARM only: user in the finished image |
| `image.password` | `"user"` | ARM only: initial password |
| `image.expire_password` | `true` | ARM only: change the password at first login |
| `image.autologin` | `false` | ARM only: log in automatically |
| `image.size_gb` | `8` | ARM only: size of the image file |
| `build.arch` | `"x86_64"` | `x86_64` (ISO) · `aarch64` (ARM64 image) · `rpi` (Raspberry Pi image) · `cmf-phone1` (CMF Phone 1) |
| `build.project_dir` | `"~/DistroBuilder"` | base folder; the project is in `<project_dir>/<id>` |
| `build.compression` | `"zstd"` | `zstd` (fast) · `xz` (small); applies to the SquashFS or the ARM image |
| `build.phone_repo` | `""` | CMF Phone 1: local checkout of [cmf-phone1-arch](https://github.com/bonbon08/cmf-phone1-arch); empty = clone to `<project>/cache` |

## Example

```json
{
  "general": {
    "name": "NebulaOS",
    "id": "nebulaos",
    "version": "1.0",
    "publisher": "",
    "homepage": "",
    "support_url": "",
    "bug_url": "",
    "hostname": "nebula"
  },
  "branding": {
    "logo": "",
    "logo_mode": "image",
    "ascii_logo": "",
    "color": "#1793d1",
    "wallpaper": "",
    "motd": "Welcome to NebulaOS!",
    "fastfetch_on_terminal": true
  },
  "repos": {
    "core": true,
    "extra": true,
    "multilib": false,
    "core_testing": false,
    "extra_testing": false,
    "mirror": "",
    "custom": [
      {
        "name": "nebula",
        "server": "https://repo.example.org/$arch",
        "siglevel": "Optional TrustAll",
        "first": true
      }
    ]
  },
  "packages": {
    "kernel": "linux",
    "desktop": "kde",
    "presets": [
      "audio",
      "firefox",
      "fonts",
      "utils"
    ],
    "custom": "",
    "rescue_tools": true,
    "gpu": "mesa"
  },
  "installer": {
    "enabled": true,
    "autostart": true,
    "locale": "de_DE.UTF-8",
    "timezone": "Europe/Berlin",
    "keyboard": "de",
    "filesystem": "ext4",
    "zram": true,
    "source": "offline",
    "allow_online": true,
    "encrypt": false,
    "bootloader": "grub",
    "swap_gb": 0,
    "welcome": "This assistant installs the system on your disk."
  },
  "mirror_server": {
    "enabled": false,
    "mode": "proxy",
    "url": "http://192.168.1.10:8080",
    "port": 8080,
    "upstream": "",
    "rsync_upstream": "rsync://ftp.halifax.rwth-aachen.de/archlinux/",
    "fallback": true,
    "own_repo": false
  },
  "live": {
    "username": "live",
    "password_hash": "",
    "autologin": true,
    "sudo": "nopasswd",
    "copytoram": false
  },
  "containers": {
    "engine": "docker",
    "preload": true,
    "images": "",
    "stacks": [
      {
        "name": "portainer",
        "title": "Portainer",
        "compose": "services:\n  portainer:\n    image: docker.io/portainer/portainer-ce:latest\n",
        "autostart": true,
        "url": "https://localhost:9443"
      }
    ]
  },
  "ai": {
    "ollama": true,
    "accel": "vulkan",
    "models": [
      "llama3.2:3b"
    ],
    "expose": false,
    "dev": false
  },
  "build": {
    "project_dir": "~/DistroBuilder",
    "compression": "zstd"
  }
}
```

## Building without the interface

```rust
use distro_builder_core::{config, fetch, profile};

let cfg = config::load(std::path::Path::new("nebulaos.json"))?;
let bins = profile::locate_installer_binaries();
let pth = profile::generate(&cfg, |l| println!("{l}"), std::path::Path::new(profile::RELENG), bins.as_ref())?; // ISO profile or ARM image
fetch::prepare_assets(&cfg, &pth, &mut |l: &str| println!("{l}"), None)?; // models and images
```

```bash
sudo bash ~/DistroBuilder/nebulaos/build.sh
```
