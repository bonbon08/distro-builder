# Nothing desktop

[Deutsch](../nothing-desktop.md) | **English**

**Pakete → Desktop-Umgebung → Nothing** (Packages → Desktop environment) installs
[Nothing_Wayland](https://github.com/bonbon08/Nothing_Wayland). This is a Wayland desktop environment in the style of Nothing OS
with its own compositor (`nothing-wm`, wlroots 0.20), bar, dock, widgets and settings app. Login is handled by SDDM with the
`nothing` session. GNOME Console is included as the terminal and Nautilus as the file manager.

The `nothing-de` package is not in any repository. Distro Builder therefore builds it from source at build time. Below the
desktop field you can enter a local checkout of Nothing_Wayland. If the field is empty, the current version is cloned from GitHub.

## ISO (x86_64)

`build.sh` builds `nothing-de` on this computer before running `mkarchiso`:

1. Copy or clone the sources to `<project>/cache/nothing-de-src`.
2. Install the build dependencies from the `PKGBUILD` (`depends`, `makedepends`, plus `base-devel`) with
   `pacman -S --needed --asdeps` **on this computer**.
3. Run `makepkg` as your user, not as root.
4. Put the package in `<project>/cache/localrepo` and register it with `repo-add` as the repository `[<id>-local]`.

Only the `pacman.conf` for mkarchiso knows `[<id>-local]`. The entry is absent in the live system and the installed system, because
the path does not exist there. `nothing-de` appears there as a foreign package (`pacman -Qm`). It is updated when you build a new
version of your distribution.

With the Nothing desktop, the installer only installs from the ISO (offline). Installing online with `pacstrap` would not work,
because no mirror has `nothing-de`.

## ARM64 and Raspberry Pi

Here `nothing-de` is built inside the image, that is, for aarch64 under QEMU emulation. `image-build.sh` puts the sources in
`/root/nothing-de-src`. `setup.sh` installs the build tools, builds the package with a temporary user, installs it and then removes
the build tools again.

## CMF Phone 1

On the phone, the Nothing shell uses the GPU wlroots of cmf-phone1-arch. This is only created in the second stage on the phone, so
`scripts/setup-nothing.sh` builds `nothing-de` there too. See [CMF Phone 1](cmf-phone1.md).
