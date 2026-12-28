# Troubleshooting

[Deutsch](../fehlerbehebung.md) | **English**

Messages and labels are quoted in German, as the program shows them, followed by a translation.

## While building

**"archiso-Vorlage nicht gefunden" (archiso template not found) / "mkarchiso nicht gefunden" (mkarchiso not found)**
Install `archiso`, either with the button on the "Bauen" (Build) page or with `sudo pacman -S archiso`.

**Nothing happens after the password / "Abgebrochen (keine Berechtigung)" (cancelled, no permission)**
`pkexec` needs a running Polkit agent, which every common desktop includes. Alternatively, choose "Nur Profil erzeugen"
(only generate profile) and then run `sudo bash ~/DistroBuilder/<id>/build.sh` in a terminal.

**`error: target not found: <package>`**
The package does not exist in the selected repositories. "Prüfen" (Check) on the "Pakete" (Packages) page finds unknown
names. Your local pacman does not know packages from custom repositories; they are always reported as unknown there.

**Steam / 32-bit packages missing** → enable **multilib** under "Repositories".

**Signature errors with custom repositories**
For repositories without an imported key, choose `SigLevel = Optional TrustAll`. With `Required`, the key must be known on
the build machine (`pacman-key --recv-keys … && pacman-key --lsign-key …`) and later in the system as well.

**Not enough storage**
A build needs about 15–30 GB in `~/DistroBuilder/<id>/work`, plus models and images. You can move the project folder to
another disk. Cancelled builds leave `work/` behind; the next build cleans it up, or you delete it yourself
(`sudo rm -rf …/work`).

**Container images cannot be downloaded**
Install `skopeo` (button on the "Bauen" page). If Docker is used as a fallback, your user must be allowed to use Docker.
For private registries, run `skopeo login` or `docker login` first.

**Model not found (404)**
Look up the exact name on ollama.com, for example `qwen3:8b` instead of `qwen3-8b`. "Größe prüfen" (Check size) shows errors immediately.

**"ARM-Emulation fehlt" (ARM emulation missing) with an ARM or Raspberry Pi image**
Run `sudo pacman -S qemu-user-static qemu-user-static-binfmt` and then `sudo systemctl restart systemd-binfmt`.
Check with `ls /proc/sys/fs/binfmt_misc/qemu-aarch64`.

**`target not found` only with the ARM image**
The package does not exist in Arch Linux ARM (many proprietary programs, for example). Look it up at
[archlinuxarm.org/packages](https://archlinuxarm.org/packages), or include the app as a Flatpak.

**Flatpak apps are missing after installation**
Without `flatpak` on the build machine, or without a network connection during the build, they are only downloaded on first
boot. Status: `systemctl status <id>-flatpak-setup`. The service tries again at every boot until all apps are there.

**Distrobox containers were not created**
They are created at first login and need internet access: `systemctl --user status <id>-distrobox`.
To trigger it again, run `rm ~/.local/state/<id>/distrobox.done` and log in again, or directly run
`distrobox assemble create --file /etc/<id>/distrobox.ini`.

**The build takes very long**
xz compression, NVIDIA DKMS, CUDA/ROCm and large models make the build considerably longer. For test builds, use zstd and
turn off the Arch rescue tools.

## Mirror server

**"Spiegelserver konnte nicht starten" (mirror server could not start):** the port is in use. Choose another port under
"Repositories → Eigener Spiegelserver" (Your own mirror server) and adjust the address ("Dieser Rechner", this computer).

**Other computers cannot reach the mirror:** open the port in the firewall (`sudo ufw allow 8080/tcp`) and enter the LAN IP
instead of `localhost` as the address.

**The build fails with `failed to retrieve some files` for your own repository:** the mirror was not running during the
build. Click "Starten" (Start) before building; the "Bauen" page also asks about it.

**`repo-add` not found:** it is part of `pacman`, so it is only available on Arch-based systems.

## In the live system

**No graphical desktop:** was a desktop selected under "Pakete"? Without one, the system starts to the console and logs in as
the live user (root via `sudo -i`).

**The installer does not start**
Run `distro-installer` in a terminal to see the error message. The backend runs through `sudo -n`, which the live user may use
without a password. That is why "sudo without password" is always set when the installer is included.

**The live system asks for a password**
A live password is set under "Live & Installer", or automatic login is off. You can set a new password or remove it there;
then rebuild the ISO.

**NVIDIA: black screen**
In the boot menu, press `e` (systemd-boot) or `Tab` (syslinux) and append the parameter `nomodeset`.

## Installation

"Details anzeigen" (Show details) on the progress page shows the complete log.

**"Das System-Abbild der ISO (airootfs.sfs) wurde nicht gefunden" (system image of the ISO not found)**
This happens with unusual boot methods (PXE or some multiboot sticks). Choose "Aus dem Internet" (From the internet) as the source.

**pacstrap failed:** there is no internet connection, or a package is no longer in the repositories. Use the offline source.

**A disk is not shown:** only disks of 8 GB or more are listed; the boot medium is hidden.

**Installing again after an abort:** simply start the installer again. It unmounts everything first and closes open LUKS containers.

## After installation

**Does not boot (UEFI):** choose the entry with the distribution name in the firmware boot menu. GRUB is also installed as a
fallback (`EFI/BOOT/BOOTX64.EFI`).

**`pacman -S` reports missing databases:** run `sudo pacman -Syu` once after an offline installation.

**Ollama does not find the models:** `systemctl cat ollama` should show the drop-in with
`OLLAMA_MODELS=/var/lib/ollama/models`. Then run `sudo systemctl restart ollama`.

**Container apps do not run:**
```bash
systemctl status <id>-container-import <id>-compose@<name>
journalctl -u <id>-compose@<name>
```

## AUR packages

AUR packages cannot be entered directly. The easiest way is to build the package with `makepkg` and add it with **+** under
"Repositories → Eigenes Paket-Repository" (Your own package repository). Your mirror server then delivers it to the ISO build
and to installed systems (see [Mirror server](mirror-server.md#your-own-package-repository)).

It also works by hand without a mirror server:

```bash
mkdir -p ~/myrepo && cd ~/aur-package && makepkg -s
cp *.pkg.tar.zst ~/myrepo/
repo-add ~/myrepo/myrepo.db.tar.zst ~/myrepo/*.pkg.tar.zst
```

Then add a custom repository `myrepo` under "Repositories" with `Server = file:///home/<you>/myrepo` and
`SigLevel = Optional TrustAll`, and enter the package under "Pakete". For the installed system to receive updates, put the
repository on a web server (for example GitHub Pages) and enter its URL.
