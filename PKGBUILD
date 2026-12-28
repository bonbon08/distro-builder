# Maintainer: bonbon08 <mail@jan-schmitt.eu>
pkgname=distro-builder
pkgver=0.2.0
pkgrel=1
pkgdesc="Baukasten für eigene Arch-basierte Linux-Distributionen: GUI, archiso-ISO und grafischer Installer"
arch=('x86_64')
url="https://github.com/bonbon08/distro-builder"
license=('MIT')
depends=('gtk4' 'libadwaita' 'archiso' 'polkit' 'pacman' 'gcc-libs' 'glibc')
makedepends=('cargo')
# makepkg's default LTO makes the C/asm objects of `ring` LTO bitcode, which
# the Rust linker cannot resolve (undefined ring_core_* symbols).
options=('!lto')
optdepends=('skopeo: Container-Images in die ISO packen'
            'docker: Alternative zu skopeo für Container-Images'
            'qemu-desktop: fertige ISO in einer VM testen'
            'edk2-ovmf: VM-Test im UEFI-Modus'
            'xdg-utils: Ausgabeordner öffnen'
            'arch-install-scripts: ARM64-/Raspberry-Pi-Images bauen (arch-chroot)'
            'qemu-user-static-binfmt: ARM64-/Raspberry-Pi-Images auf x86_64 bauen'
            'flatpak: Flatpak-Apps beim Bauen mitliefern'
            'rsync: vollständiger Spiegel für den eigenen Spiegelserver')
source=("$pkgname-$pkgver.tar.gz::$url/archive/refs/tags/v$pkgver.tar.gz")
# Regenerate with `updpkgsums` once the release tarball for this version exists.
sha256sums=('8265e4c96578970a3fd4ba05d3a74ca86591a449e381e6dbc66ee50fe05b980a')

prepare() {
  cd "$pkgname-$pkgver"
  cargo fetch --locked
}

build() {
  cd "$pkgname-$pkgver"
  cargo build --release --locked --workspace
}

check() {
  cd "$pkgname-$pkgver"
  cargo test --release --locked --workspace
}

package() {
  cd "$pkgname-$pkgver"
  make DESTDIR="$pkgdir" PREFIX=/usr install
}
