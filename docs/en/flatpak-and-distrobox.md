# Flatpak and Distrobox

[Deutsch](../flatpak-und-distrobox.md) | **English**

The **Flatpak & Distrobox** page adds two more sources to the packages from the Arch repositories: apps from Flatpak remotes
such as Flathub, and entire other distributions as containers.

## Flatpak

| Setting | Effect |
|---|---|
| Set up Flatpak | package `flatpak`, service `<id>-flatpak-setup.service` |
| Flathub as a remote | remote `flathub` (`https://dl.flathub.org/repo/flathub.flatpakrepo`) |
| App store with Flatpak support | KDE/LXQt: `discover`, otherwise `gnome-software` |
| Include apps at build time | the apps are downloaded on the build machine and put in the image, so they work without internet access |

Choose apps from the presets or enter the app ID as shown on [flathub.org](https://flathub.org), e.g. `org.inkscape.Inkscape`.

### Your own remotes

Under "Eigene Flatpak-Quellen" (Your own Flatpak remotes), enter a name and the address of a `.flatpakrepo` file, for example
`kde` → `https://distribute.kde.org/kdeapps.flatpakrepo`. Enter apps from it as `remote:app.id`, e.g. `kde:org.kde.kate`.

### Process

1. **At build time** (only with "include apps at build time" and `flatpak` installed), `build.sh` installs the apps into a separate Flatpak installation in `~/DistroBuilder/<id>/cache/flatpak-<arch>`. Your own Flatpak installation is not touched.
   - **ISO:** the installation is packed into the image as `/var/lib/<id>/flatpak.tar` (mkarchiso would otherwise lose the file permissions).
   - **ARM image:** it is copied directly to `/var/lib/flatpak`.
2. **On first boot** of the installed system, `<id>-flatpak-setup.service` unpacks the archive, sets up the remotes and installs missing apps from the internet. Only when everything is there does the service write `/var/lib/<id>/flatpak-setup.done`; otherwise it tries again at the next boot.

If preloading fails (no `flatpak` on the build machine, no network), the build does not abort. The apps are then downloaded on
first boot.

In the live system of an ISO with an installer, the Flatpaks are not set up yet; this happens after installation. With "live
system only" they can be used directly in the live system (see [Live system](live-system.md)).

```bash
flatpak list
systemctl status <id>-flatpak-setup
```

## Distrobox

[Distrobox](https://distrobox.it) runs other distributions as containers that share your home directory, Wayland/X11, audio and
USB. This lets you run Ubuntu or Fedora programs on your distribution, for example.

| Setting | Effect |
|---|---|
| Install Distrobox | packages `distrobox` and, if no container engine is selected, `podman` with `podman.socket`. With Docker as the engine, Distrobox uses Docker (`/etc/distrobox/distrobox.conf`). |
| Containers | name, image, additional packages in the container, and apps to add to the application menu |

Presets: Ubuntu 24.04, Debian 12, Fedora 42 (Toolbox image), openSUSE Tumbleweed, Alpine and Arch Linux (x86_64 only).

### Process

- The containers are listed in `/etc/<id>/distrobox.ini` (format of `distrobox assemble`).
- The user service `/etc/systemd/user/<id>-distrobox.service` is enabled for all users. It creates the containers **at first login** with `distrobox assemble create` and records this in `~/.local/state/<id>/distrobox.done`.
- Distrobox containers belong to the respective user (rootless Podman). They are therefore not packed into the ISO, and creating them needs internet access. If it fails, the service tries again at the next login.
- No containers are created in the live system of the ISO.

```bash
distrobox list
distrobox enter ubuntu
systemctl --user status <id>-distrobox
```
