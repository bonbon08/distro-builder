# Your own mirror server

[Deutsch](../spiegelserver.md) | **English**

On the **Repositories** page you set up a mirror server for your distribution. The distribution enters it in its `pacman.conf`: for
the ISO build, in the live system and in every installed system. pacman then asks your mirror first and uses the official mirrors
only if yours cannot be reached.

## Two types

| Type | Storage | Purpose |
|---|---|---|
| **Caching proxy** (default) | only what is needed, usually a few GB | several computers on the LAN, repeated ISO builds, slow internet |
| **Full mirror** (rsync) | all repositories in use, 80 GB and more for core + extra | working completely offline, running your own public mirror |

The **caching proxy** downloads each package from the official mirror on first request and keeps it. From the second computer (or
second ISO build) on, everything comes from the LAN. Repository databases (`core.db` and so on) are cached for at most 5 minutes so
that updates arrive promptly. If the upstream cannot be reached, the proxy continues to serve from its cache.

The **full mirror** synchronises exactly the repositories your distribution uses (e.g. `core`, `extra`, `multilib`) via rsync. This
only works for x86_64, because Arch Linux ARM offers no public rsync sources. Use the caching proxy for ARM.

## Setup

1. Turn on **Repositories → Eigener Spiegelserver → "Distro nutzt den eigenen Spiegel"** (distribution uses your own mirror).
2. Enter the **address**. "Dieser Rechner" (This computer) fills in the LAN address of this PC with the port, e.g. `http://192.168.1.10:8080`.
3. **Server → Starten** (Start). The built-in server runs while Distro Builder is open. "Letzte Anfrage" (Last request) shows what is being served, and the status shows how much is already stored.
4. Build the ISO. `mkarchiso` already uses the mirror, so the second build is much faster.

> For other computers to reach the mirror, the port must be open in the firewall, e.g. `sudo ufw allow 8080/tcp`. `localhost` as the
> address only works on this computer; installed systems cannot reach it that way.

### Generated pacman.conf

```ini
[myos]                         # only with your own repository
SigLevel = Optional TrustAll
Server = http://192.168.1.10:8080/$repo/os/$arch

[core]
Server = http://192.168.1.10:8080/$repo/os/$arch
Include = /etc/pacman.d/mirrorlist   # fallback, can be turned off

[extra]
Server = http://192.168.1.10:8080/$repo/os/$arch
Include = /etc/pacman.d/mirrorlist
```

Without "Offizielle Mirrors als Ausweich" (Official mirrors as fallback), the `Include` line is absent. Every build and every update
then needs your mirror.

## Your own package repository

Under **Eigenes Paket-Repository** (Your own package repository), use **+** to add finished packages (`.pkg.tar.zst`), for example AUR
packages you built yourself:

```bash
git clone https://aur.archlinux.org/yay-bin.git && cd yay-bin && makepkg
# then add yay-bin-*.pkg.tar.zst in Distro Builder
```

Distro Builder copies the packages to `~/DistroBuilder/<id>/mirror/repo/<id>/os/<arch>/` and registers them with
`repo-add --new --remove`. Older versions of the same package are removed. The mirror serves the repository as `[<id>]`, and the
distribution places it **before** the official repositories. You can then enter your own packages under
`Pakete → Eigene Pakete` (Packages → Custom packages), and they end up in the ISO and every installed system, including updates.

Your own repository exists only on your mirror (without a fallback). The mirror must therefore be reachable during the ISO build. The
"Bauen" (Build) page checks this first and offers to start the built-in server. The same applies if the official mirrors are turned
off as a fallback.

Packages are not signed, hence `SigLevel = Optional TrustAll`. If there is a `.sig` file next to a package, it is copied too.

## Permanent operation

The server in the interface is meant for trying things out and for a PC that is running anyway. For a server or Raspberry Pi in
permanent operation there are two ways.

### 1. Without the interface

```bash
distro-builder --mirror-server ~/DistroBuilder/myos/project.json
```

This starts the same built-in server without a GTK window and logs every request in the terminal. As a systemd service:

```ini
# /etc/systemd/system/myos-mirror.service
[Unit]
Description=MyOS mirror server
After=network-online.target
Wants=network-online.target

[Service]
User=mirror
ExecStart=/usr/bin/distro-builder --mirror-server /srv/myos/project.json
Restart=on-failure

[Install]
WantedBy=multi-user.target
```

The cache is stored in `<build.project_dir>/<id>/mirror/` as given in the project file.

### 2. Server bundle (nginx/Docker)

**Server → Server-Paket exportieren** (Export server bundle) writes to `~/DistroBuilder/<id>/mirror/server-kit/`:

| File | Contents |
|---|---|
| `README.md` | instructions for exactly your project |
| `nginx.conf` | caching proxy (packages cached for 90 days, databases never) or static mirror, plus your own repository |
| `compose.yaml` | `nginx:alpine` with this configuration: `docker compose up -d` |
| `sync-mirror.sh` | full mirror only: rsync of the repositories in use, with a lock against parallel runs |
| `<id>-mirror-sync.service` / `.timer` | full mirror only: hourly synchronisation |
| `repo/` | copy of your own repository |

Copy the folder to the server and run `docker compose up -d`. For ARM, the nginx configuration maps the different path scheme of Arch
Linux ARM (`$arch/$repo`) with `rewrite`.

## Technical details

- The built-in server speaks HTTP/1.1 with GET and HEAD and supports `Range: bytes=N-` so that pacman can resume interrupted downloads. It only serves paths of the form `/<repo>/os/<arch>/<file>`; `..` and other special characters are rejected.
- Upstream of the proxy: the "Quelle des Proxys" (Proxy source) field, otherwise your own mirror under "Paketquelle" (Package source), otherwise `https://geo.mirror.pkgbuild.com/$repo/os/$arch` (x86_64) or `http://mirror.archlinuxarm.org/$arch/$repo` (ARM).
- Downloads first go to a `.part` file and are then renamed. An interrupted download therefore leaves no broken packages in the cache.
- pacman checks package integrity itself as usual (checksums and signatures from the database); the mirror does not change the files.

| Path | Contents |
|---|---|
| `~/DistroBuilder/<id>/mirror/cache/` | cache of the proxy (laid out like an Arch mirror) |
| `~/DistroBuilder/<id>/mirror/archlinux/` | full mirror |
| `~/DistroBuilder/<id>/mirror/repo/` | your own repository |
| `~/DistroBuilder/<id>/mirror/server-kit/` | exported server bundle |

You may delete the cache at any time; it fills up again as needed.
