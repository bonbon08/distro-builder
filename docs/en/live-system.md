# Live system

[Deutsch](../live-system.md) | **English**

Every x86_64 ISO boots into a live system. On the **Live & Installer** page you decide whether that is all, or whether the
graphical installer is included as well.

| Medium | Purpose |
|---|---|
| **Live system with graphical installer** (default) | try it out, then install |
| **Live system only** | systems meant to run directly from the stick: rescue, kiosk, presentation, school or gaming ISO |

With "Nur Live-System" (Live system only), the installer and its dependencies are left out. Everything else (branding, packages,
desktop, AI models, Flatpaks) is included in the live system.

## Live user

| Setting | Default | Effect |
|---|---|---|
| User name | `live` | account the live system starts with |
| Password | none | stored only as a SHA-512 hash (`$6$…`), see below |
| Administrator rights | sudo without password | sudo without password · sudo with password · no sudo |
| Log in automatically | on | desktop or console starts without a login screen |
| Load completely into RAM | off | boot parameter `copytoram` |

- With the installer, "sudo without password" is always set, because the installer starts its root backend with `sudo -n`.
- With a password, the root account is locked as well. Otherwise root would be accessible without a password in the live system.
- Automatic login applies to the desktop (sddm, gdm or lightdm) and to the console on tty1. Without a desktop, the console therefore logs in as your live user, not as root as on the Arch ISO; use `sudo -i` to become root.
- If automatic login is off and no password is set, you log in with the user name and no password.

### How the password is stored

Enter the password in the "Neues Passwort setzen" (Set new password) field and confirm with the check mark. Distro Builder
immediately computes a SHA-512-crypt hash with a random salt, in the same format as `/etc/shadow`, and stores only this hash:

- in the project file as `live.password_hash`,
- in the live system in the script `/usr/local/bin/live-setup`, which creates the user at boot with `usermod -p`.

The plain text is not stored anywhere, neither in the project nor in the ISO. To change it, simply set a new password;
"Entfernen" (Remove) makes the account passwordless again. You can also create a hash yourself and enter it in the project file,
for example with `openssl passwd -6`.

> A hash in an ISO is still public once you pass the ISO on: anyone who has it can attack the hash offline. Use a strong
> password for ISOs you distribute.

## Loading completely into RAM (copytoram)

With this option, Distro Builder appends `copytoram` to all live boot entries (UEFI, GRUB and Syslinux; PXE entries are not
changed). At boot, the complete system image is copied to memory:

- Booting takes longer; after that everything runs from RAM and is noticeably faster.
- The USB stick can be removed after booting.
- You need more RAM than the size of the system image (size of `arch/x86_64/airootfs.sfs` in the ISO plus memory for the system).

## What works in a pure live system

| Function | In the pure live system |
|---|---|
| Branding, desktop, packages | yes |
| Ollama and preinstalled models | yes (`ollama run …`) |
| Flatpak apps | yes. Included apps go directly into the SquashFS at build time and are not unpacked to RAM at boot |
| Docker/Podman | yes, but only the program itself |
| Preloaded container images, container apps (Compose), Distrobox containers | no, they are only set up after an installation |

Changes in the live system (new files, installed packages) are kept in RAM and are gone after a restart.

## Technical details

- `/usr/local/bin/live-setup` and `live-setup.service` create the user at boot, before the display manager and before the console login.
- `/etc/sudoers.d/00-live` contains the sudo rule (or is absent with "no sudo").
- `/etc/systemd/system/getty@tty1.service.d/autologin.conf` logs in the console automatically. Without autologin, the file is removed from the releng profile.
- With "live system only" and included Flatpaks, the one-time pacman hook `zz-<id>-flatpak-live.hook` unpacks the Flatpak archive in the chroot during `mkarchiso`. It is marked with `# remove from airootfs!` and is then removed again by the releng hook.
- When installing from an ISO with the installer, all these live files are removed again; the live user does not exist in the installed system.
