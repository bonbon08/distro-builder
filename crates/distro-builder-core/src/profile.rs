//! Erzeugt aus einer Projekt-Konfiguration ein archiso-Profil (basierend auf releng).

use std::collections::HashSet;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use regex::Regex;

use crate::config::{self as C, Config};
use crate::installer_conf::{InstallerConf, InstallerDefaults, OLLAMA_MODELS_DIR};

pub const RELENG: &str = "/usr/share/archiso/configs/releng";
/// Where the installer binaries are expected to live once installed
/// alongside `distro-builder` (see the Makefile).
pub const INSTALLER_LIB: &str = "/usr/local/lib/distro-installer";

#[derive(Debug, thiserror::Error)]
pub enum ProfileError {
    #[error("{0}")]
    Validation(String),
    #[error("archiso-Vorlage nicht gefunden ({0}). Ist 'archiso' installiert?")]
    MissingReleng(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub fn hex_to_ansi(hexcolor: &str) -> String {
    let h = hexcolor.trim_start_matches('#');
    let parse = || -> Option<(u8, u8, u8)> {
        if h.len() < 6 {
            return None;
        }
        let r = u8::from_str_radix(&h[0..2], 16).ok()?;
        let g = u8::from_str_radix(&h[2..4], 16).ok()?;
        let b = u8::from_str_radix(&h[4..6], 16).ok()?;
        Some((r, g, b))
    };
    let (r, g, b) = parse().unwrap_or((23, 147, 209));
    format!("38;2;{r};{g};{b}")
}

/// Shared escaping for bash double-quoted strings and `/etc/os-release` values.
pub fn quote_str(s: &str) -> String {
    let re = Regex::new(r#"([\\"$`])"#).unwrap();
    format!("\"{}\"", re.replace_all(s, "\\$1"))
}

pub struct Paths {
    pub base: PathBuf,
    pub profile: PathBuf,
    pub work: PathBuf,
    pub out: PathBuf,
    pub script: PathBuf,
}

pub fn paths(cfg: &Config) -> Paths {
    let dir = shellexpand_home(&cfg.build.project_dir);
    let base = dir.join(&cfg.general.id);
    Paths {
        profile: base.join("profile"),
        work: base.join("work"),
        out: base.join("out"),
        script: base.join("build.sh"),
        base,
    }
}

fn shellexpand_home(p: &str) -> PathBuf {
    if p == "~" {
        return dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"));
    }
    if let Some(rest) = p.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    PathBuf::from(p)
}

fn write_file(path: &Path, content: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, content)
}

fn write_file_mode(path: &Path, content: &str, mode: u32) -> std::io::Result<()> {
    write_file(path, content)?;
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
}

fn template(name: &str, cfg: &Config) -> String {
    let text = match name {
        "apply-branding.sh" => include_str!("../templates/apply-branding.sh"),
        "branding.hook" => include_str!("../templates/branding.hook"),
        "live-setup.sh" => include_str!("../templates/live-setup.sh"),
        "live-setup.service" => include_str!("../templates/live-setup.service"),
        "set-wallpaper.sh" => include_str!("../templates/set-wallpaper.sh"),
        other => panic!("unknown template {other}"),
    };
    text.replace("@@ID@@", &cfg.general.id)
        .replace("@@NAME@@", &cfg.general.name)
}

fn symlink(target: &str, link: &Path) -> std::io::Result<()> {
    if let Some(parent) = link.parent() {
        fs::create_dir_all(parent)?;
    }
    if link.exists() || fs::symlink_metadata(link).is_ok() {
        let _ = fs::remove_file(link);
    }
    std::os::unix::fs::symlink(target, link)
}

fn remove_path(path: &Path) {
    if let Ok(meta) = fs::symlink_metadata(path) {
        if meta.is_dir() && !meta.file_type().is_symlink() {
            let _ = fs::remove_dir_all(path);
        } else {
            let _ = fs::remove_file(path);
        }
    }
}

/// Konvertiert ein Bild nach PNG (optional skaliert). Fällt auf Kopieren zurück,
/// wenn das Format nicht dekodiert werden kann.
fn save_image(src: &Path, dest: &Path, max_size: Option<u32>, exact: Option<(u32, u32)>) -> bool {
    let decoded = image::ImageReader::open(src)
        .and_then(|r| r.with_guessed_format())
        .ok()
        .and_then(|r| r.decode().ok());
    let Some(img) = decoded else {
        if exact.is_some() {
            return false;
        }
        if let Some(parent) = dest.parent() {
            let _ = fs::create_dir_all(parent);
        }
        return fs::copy(src, dest).is_ok();
    };
    let resized = if let Some((w, h)) = exact {
        img.resize_exact(w, h, image::imageops::FilterType::Triangle)
    } else if let Some(max) = max_size {
        let (w, h) = (img.width(), img.height());
        if w.max(h) > max {
            img.resize(
                (w as f64 * max as f64 / w.max(h) as f64).max(1.0) as u32,
                (h as f64 * max as f64 / w.max(h) as f64).max(1.0) as u32,
                image::imageops::FilterType::Triangle,
            )
        } else {
            img
        }
    } else {
        img
    };
    if let Some(parent) = dest.parent() {
        let _ = fs::create_dir_all(parent);
    }
    resized
        .save_with_format(dest, image::ImageFormat::Png)
        .is_ok()
}

fn console_keymaps() -> Vec<(&'static str, &'static str)> {
    vec![
        ("de", "de-latin1"),
        ("at", "de-latin1"),
        ("ch", "de_CH-latin1"),
        ("gb", "uk"),
        ("us", "us"),
        ("fr", "fr-latin1"),
        ("es", "es"),
        ("it", "it"),
        ("nl", "nl"),
        ("pl", "pl"),
        ("se", "sv-latin1"),
        ("no", "no-latin1"),
        ("dk", "dk-latin1"),
        ("fi", "fi"),
        ("pt", "pt-latin1"),
        ("ru", "ru"),
        ("tr", "trq"),
        ("cz", "cz"),
        ("hu", "hu"),
        ("be", "be-latin1"),
        ("br", "br-abnt2"),
    ]
}

pub fn console_keymap(layout: &str) -> String {
    if let Some((_, v)) = console_keymaps().into_iter().find(|(k, _)| *k == layout) {
        return v.to_string();
    }
    let short = Regex::new(r"^[a-z]{2,3}$").unwrap();
    if short.is_match(layout) {
        layout.to_string()
    } else {
        "us".to_string()
    }
}

pub fn os_release(cfg: &Config) -> String {
    let (g, b) = (&cfg.general, &cfg.branding);
    let mut lines = vec![
        format!("NAME={}", quote_str(&g.name)),
        format!(
            "PRETTY_NAME={}",
            quote_str(&format!("{} {}", g.name, g.version))
        ),
        format!("ID={}", g.id),
        "ID_LIKE=arch".to_string(),
        "BUILD_ID=rolling".to_string(),
        format!("VERSION_ID={}", quote_str(&g.version)),
        format!("ANSI_COLOR={}", quote_str(&hex_to_ansi(&b.color))),
        format!("LOGO={}", g.id),
    ];
    for (val, field) in [
        (&g.homepage, "HOME_URL"),
        (&g.support_url, "SUPPORT_URL"),
        (&g.bug_url, "BUG_REPORT_URL"),
    ] {
        if !val.is_empty() {
            lines.push(format!("{field}={}", quote_str(val)));
        }
    }
    lines.join("\n") + "\n"
}

pub fn fastfetch_config(cfg: &Config) -> String {
    let (b, gid) = (&cfg.branding, &cfg.general.id);
    let ansi = hex_to_ansi(&b.color);
    let logo = if matches!(b.logo_mode.as_str(), "image" | "chafa") && !b.logo.is_empty() {
        serde_json::json!({"type": "chafa", "source": format!("/usr/share/{gid}/logo.png"), "width": 32, "height": 16})
    } else if b.logo_mode == "ascii" && !b.ascii_logo.trim().is_empty() {
        serde_json::json!({"type": "file", "source": format!("/usr/share/{gid}/logo.txt"), "color": {"1": ansi}})
    } else {
        serde_json::json!({"source": "arch"})
    };
    let conf = serde_json::json!({
        "$schema": "https://github.com/fastfetch-cli/fastfetch/raw/dev/doc/json_schema.json",
        "logo": logo,
        "display": {"separator": "  ", "color": {"keys": ansi, "title": ansi}},
        "modules": ["title", "separator", "os", "host", "kernel", "uptime", "packages", "shell",
                    "display", "de", "wm", "theme", "icons", "terminal", "cpu", "gpu", "memory",
                    "disk", "locale", "break", "colors"],
    });
    serde_json::to_string_pretty(&conf).unwrap() + "\n"
}

/// Branding-Dateien, die im Live-System UND im installierten System landen.
fn build_overlay(cfg: &Config, root: &Path) -> std::io::Result<Vec<String>> {
    let (g, b) = (&cfg.general, &cfg.branding);
    let gid = &g.id;
    let share = root.join("usr/share").join(gid);
    fs::create_dir_all(&share)?;
    let mut execs = Vec::new();

    write_file(&share.join("os-release"), &os_release(cfg))?;
    write_file(
        &root
            .join("usr/local/bin")
            .join(format!("{gid}-apply-branding")),
        &template("apply-branding.sh", cfg),
    )?;
    execs.push(format!("/usr/local/bin/{gid}-apply-branding"));
    write_file(
        &root
            .join("etc/pacman.d/hooks")
            .join(format!("90-{gid}-branding.hook")),
        &template("branding.hook", cfg),
    )?;

    if !b.logo.is_empty() {
        let logo_src = Path::new(&b.logo);
        save_image(logo_src, &share.join("logo.png"), Some(512), None);
        fs::create_dir_all(root.join("usr/share/pixmaps"))?;
        let _ = fs::copy(
            share.join("logo.png"),
            root.join("usr/share/pixmaps").join(format!("{gid}.png")),
        );
    }
    if !b.ascii_logo.trim().is_empty() {
        write_file(
            &share.join("logo.txt"),
            &(b.ascii_logo.trim_end_matches('\n').to_string() + "\n"),
        )?;
    }
    write_file(
        &root.join("etc/xdg/fastfetch/config.jsonc"),
        &fastfetch_config(cfg),
    )?;
    write_file(
        &root.join("usr/local/bin/neofetch"),
        "#!/bin/sh\nexec fastfetch \"$@\"\n",
    )?;
    execs.push("/usr/local/bin/neofetch".to_string());
    if b.logo_mode == "image" && !b.logo.is_empty() {
        write_file(
            &root.join("usr/local/bin/fastfetch"),
            "#!/bin/sh\ncase \"${TERM:-}:${TERM_PROGRAM:-}:${KONSOLE_VERSION:+konsole}\" in\n  \
             *kitty*|*WezTerm*|*ghostty*|*konsole*) exec /usr/bin/fastfetch --logo-type kitty-direct \
             --logo-width 32 --logo-height 15 \"$@\" ;;\nesac\nexec /usr/bin/fastfetch \"$@\"\n",
        )?;
        execs.push("/usr/local/bin/fastfetch".to_string());
    }

    if !b.wallpaper.is_empty() {
        let ext = Path::new(&b.wallpaper)
            .extension()
            .map(|e| format!(".{}", e.to_string_lossy().to_lowercase()))
            .unwrap_or_else(|| ".png".to_string());
        let _ = fs::copy(&b.wallpaper, share.join(format!("wallpaper{ext}")));
        fs::create_dir_all(root.join("usr/share/backgrounds"))?;
        symlink(
            &format!("/usr/share/{gid}/wallpaper{ext}"),
            &root
                .join("usr/share/backgrounds")
                .join(format!("{gid}{ext}")),
        )?;
        let script = template("set-wallpaper.sh", cfg)
            .replace("@@WALLPAPER@@", &format!("/usr/share/{gid}/wallpaper{ext}"));
        write_file(
            &root
                .join("usr/local/bin")
                .join(format!("{gid}-set-wallpaper")),
            &script,
        )?;
        execs.push(format!("/usr/local/bin/{gid}-set-wallpaper"));
        write_file(
            &root.join("etc/xdg/autostart").join(format!("{gid}-wallpaper.desktop")),
            &format!(
                "[Desktop Entry]\nType=Application\nName={} Hintergrund\nExec=/usr/local/bin/{gid}-set-wallpaper\nNoDisplay=true\nX-GNOME-Autostart-Phase=Applications\n",
                g.name
            ),
        )?;
    }

    if !b.motd.trim().is_empty() {
        write_file(
            &root.join("etc/motd"),
            &(b.motd.trim_end_matches('\n').to_string() + "\n"),
        )?;
    }

    if C::desktop_info(cfg).display_manager == Some("lightdm") {
        write_file(
            &root.join("etc/lightdm/lightdm.conf.d/10-greeter.conf"),
            "[Seat:*]\ngreeter-session=lightdm-gtk-greeter\n",
        )?;
    }
    if cfg.installer.zram {
        write_file(
            &root.join("etc/systemd/zram-generator.conf"),
            "[zram0]\nzram-size = min(ram / 2, 8192)\ncompression-algorithm = zstd\n",
        )?;
    }
    execs.extend(build_ai_containers(cfg, root)?);
    execs.extend(build_apps(cfg, root)?);
    Ok(execs)
}

const NOT_LIVE: &str = "ConditionKernelCommandLine=!archisobasedir";

/// Ollama-Konfiguration, Container-Import beim ersten Start und Compose-Stacks.
fn build_ai_containers(cfg: &Config, root: &Path) -> std::io::Result<Vec<String>> {
    let (g, ai, ct) = (&cfg.general, &cfg.ai, &cfg.containers);
    let gid = &g.id;
    let mut execs = Vec::new();
    if ai.ollama {
        let mut conf = vec![
            "[Service]".to_string(),
            format!("Environment=\"OLLAMA_MODELS={OLLAMA_MODELS_DIR}\""),
        ];
        if ai.expose {
            conf.push("Environment=\"OLLAMA_HOST=0.0.0.0:11434\"".to_string());
        }
        conf.push(format!(
            "ExecStartPre=+/bin/sh -c 'mkdir -p {OLLAMA_MODELS_DIR} && find {OLLAMA_MODELS_DIR} \\( -type d -o -path \"*/manifests/*\" \\) ! -user ollama -exec chown ollama:ollama {{}} +'"
        ));
        write_file(
            &root
                .join("etc/systemd/system/ollama.service.d")
                .join(format!("10-{gid}.conf")),
            &(conf.join("\n") + "\n"),
        )?;
    }

    let engine = ct.engine.as_str();
    if engine == "none" {
        return Ok(execs);
    }
    let tool = if engine == "docker" {
        "/usr/bin/docker"
    } else {
        "/usr/bin/podman"
    };
    let dep = if engine == "docker" {
        "docker.service"
    } else {
        "network-online.target"
    };
    let images = C::container_images(cfg);
    if ct.preload && !images.is_empty() {
        let script = format!(
            "#!/bin/sh\n# Importiert die in die ISO gepackten Container-Images (einmalig)\nDIR=/var/lib/{gid}/container-images\nfor f in \"$DIR\"/*.tar; do\n  [ -e \"$f\" ] || continue\n  echo \"Importiere $f\"\n  {tool} load -i \"$f\" && rm -f \"$f\"\ndone\nrmdir \"$DIR\" 2>/dev/null\nexit 0\n"
        );
        write_file(
            &root
                .join("usr/local/bin")
                .join(format!("{gid}-container-import")),
            &script,
        )?;
        execs.push(format!("/usr/local/bin/{gid}-container-import"));
        write_file(
            &root.join("etc/systemd/system").join(format!("{gid}-container-import.service")),
            &format!(
                "[Unit]\nDescription={} : vorinstallierte Container-Images importieren\nAfter={dep}\nRequires={dep}\nConditionDirectoryNotEmpty=/var/lib/{gid}/container-images\n{NOT_LIVE}\n\n[Service]\nType=oneshot\nExecStart=/usr/local/bin/{gid}-container-import\nTimeoutStartSec=0\n\n[Install]\nWantedBy=multi-user.target\n",
                g.name
            ),
        )?;
    }
    if !ct.stacks.is_empty() {
        let up = if engine == "docker" {
            format!("{tool} compose up -d --remove-orphans")
        } else {
            "/usr/bin/podman-compose up -d".to_string()
        };
        let down = if engine == "docker" {
            format!("{tool} compose down")
        } else {
            "/usr/bin/podman-compose down".to_string()
        };
        write_file(
            &root.join("etc/systemd/system").join(format!("{gid}-compose@.service")),
            &format!(
                "[Unit]\nDescription={} Container-Stack %i\nAfter=network-online.target {dep} {gid}-container-import.service\nWants=network-online.target\nRequires={dep}\n{NOT_LIVE}\n\n[Service]\nType=oneshot\nRemainAfterExit=yes\nWorkingDirectory=/etc/{gid}/compose/%i\nExecStart={up}\nExecStop={down}\nTimeoutStartSec=0\n\n[Install]\nWantedBy=multi-user.target\n",
                g.name
            ),
        )?;
        for st in &ct.stacks {
            write_file(
                &root
                    .join("etc")
                    .join(gid)
                    .join("compose")
                    .join(&st.name)
                    .join("compose.yaml"),
                &(st.compose.trim_end().to_string() + "\n"),
            )?;
            let url_re = Regex::new(r"https?://[^\s)]+").unwrap();
            let url = if !st.url.is_empty() {
                st.url.clone()
            } else {
                url_re
                    .find(&st.compose)
                    .map(|m| m.as_str().to_string())
                    .unwrap_or_default()
            };
            if !url.is_empty() {
                let title = if st.title.is_empty() {
                    &st.name
                } else {
                    &st.title
                };
                write_file(
                    &root.join("usr/share/applications").join(format!("{gid}-{}.desktop", st.name)),
                    &format!(
                        "[Desktop Entry]\nType=Application\nName={title}\nComment=Container-App ({})\nExec=xdg-open {url}\nIcon=applications-internet\nCategories=Network;\n",
                        st.name
                    ),
                )?;
            }
        }
    }
    Ok(execs)
}

fn flatpak_setup_script(cfg: &Config) -> String {
    let gid = &cfg.general.id;
    let mut lines = vec![
        "#!/bin/sh".to_string(),
        "# Richtet Flatpak-Quellen ein und installiert die vorgesehenen Apps (einmalig, braucht Internet,".to_string(),
        "# wenn die Apps nicht schon beim Bauen mitgeliefert wurden)".to_string(),
        format!("TAR=/var/lib/{gid}/flatpak.tar"),
        "if [ -f \"$TAR\" ]; then".to_string(),
        "  mkdir -p /var/lib/flatpak && tar -xpf \"$TAR\" -C /var/lib/flatpak && rm -f \"$TAR\"".to_string(),
        "fi".to_string(),
        "ok=1".to_string(),
    ];
    for (name, url) in C::flatpak_remotes(cfg) {
        lines.push(format!(
            "flatpak remote-add --system --if-not-exists {} {} || ok=0",
            quote_str(&name),
            quote_str(&url)
        ));
    }
    for (remote, app) in C::flatpak_apps(cfg) {
        lines.push(format!(
            "flatpak info --system {app_q} >/dev/null 2>&1 || flatpak install --system --noninteractive {} {app_q} || ok=0",
            quote_str(&remote),
            app_q = quote_str(&app)
        ));
    }
    lines.push(format!(
        "[ \"$ok\" = 1 ] && mkdir -p /var/lib/{gid} && touch /var/lib/{gid}/flatpak-setup.done"
    ));
    lines.push("exit 0".to_string());
    lines.join("\n") + "\n"
}

fn distrobox_ini(cfg: &Config) -> String {
    let mut out = vec![
        "# Erzeugt von Distro Builder – wird beim ersten Anmelden mit 'distrobox assemble' angelegt"
            .to_string(),
        String::new(),
    ];
    for b in &cfg.distrobox.boxes {
        out.push(format!("[{}]", b.name));
        out.push(format!("image={}", b.image));
        out.push("pull=true".to_string());
        out.push("replace=false".to_string());
        let pkgs = C::split_list(&b.packages).join(" ");
        if !pkgs.is_empty() {
            out.push(format!("additional_packages=\"{pkgs}\""));
        }
        let apps = C::split_list(&b.export).join(" ");
        if !apps.is_empty() {
            out.push(format!("exported_apps=\"{apps}\""));
        }
        out.push(String::new());
    }
    out.join("\n")
}

/// Flatpak-Quellen/Apps und Distrobox-Container (werden beim ersten Start bzw. Anmelden eingerichtet).
fn build_apps(cfg: &Config, root: &Path) -> std::io::Result<Vec<String>> {
    let g = &cfg.general;
    let gid = &g.id;
    let mut execs = Vec::new();
    if cfg.flatpak.enabled {
        write_file(
            &root
                .join("usr/local/bin")
                .join(format!("{gid}-flatpak-setup")),
            &flatpak_setup_script(cfg),
        )?;
        execs.push(format!("/usr/local/bin/{gid}-flatpak-setup"));
        write_file(
            &root.join("etc/systemd/system").join(format!("{gid}-flatpak-setup.service")),
            &format!(
                "[Unit]\nDescription={}: Flatpak-Quellen und Apps einrichten\nWants=network-online.target\nAfter=network-online.target\nConditionPathExists=!/var/lib/{gid}/flatpak-setup.done\n{}\n[Service]\nType=oneshot\nExecStart=/usr/local/bin/{gid}-flatpak-setup\nTimeoutStartSec=0\n\n[Install]\nWantedBy=multi-user.target\n",
                g.name,
                // Reines Live-System: keine spätere Installation, also auch live einrichten
                if C::live_only(cfg) {
                    String::new()
                } else {
                    format!("{NOT_LIVE}\n")
                }
            ),
        )?;
    }
    if C::distrobox_active(cfg) && !cfg.distrobox.boxes.is_empty() {
        write_file(
            &root.join("etc").join(gid).join("distrobox.ini"),
            &distrobox_ini(cfg),
        )?;
        if cfg.containers.engine == "docker" {
            write_file(
                &root.join("etc/distrobox/distrobox.conf"),
                "container_manager=\"docker\"\n",
            )?;
        }
        let state = format!("%h/.local/state/{gid}");
        let unit = format!("{gid}-distrobox.service");
        write_file(
            &root.join("etc/systemd/user").join(&unit),
            &format!(
                "[Unit]\nDescription={}: Distrobox-Container einrichten\nConditionPathExists=!{state}/distrobox.done\n{NOT_LIVE}\n\n[Service]\nType=oneshot\nExecStart=/usr/bin/distrobox assemble create --file /etc/{gid}/distrobox.ini\nExecStartPost=/usr/bin/mkdir -p {state}\nExecStartPost=/usr/bin/touch {state}/distrobox.done\nTimeoutStartSec=0\n\n[Install]\nWantedBy=default.target\n",
                g.name
            ),
        )?;
        // global für alle Benutzer aktivieren (entspricht 'systemctl --global enable')
        symlink(
            &format!("/etc/systemd/user/{unit}"),
            &root
                .join("etc/systemd/user/default.target.wants")
                .join(&unit),
        )?;
    }
    Ok(execs)
}

/// Eigene Dienste, die im installierten System aktiviert werden.
fn extra_services(cfg: &Config) -> Vec<String> {
    let mut svcs = compose_services(cfg);
    if cfg.flatpak.enabled {
        svcs.push(format!("{}-flatpak-setup.service", cfg.general.id));
    }
    svcs
}

pub fn flatpak_preload(cfg: &Config) -> bool {
    cfg.flatpak.enabled && cfg.flatpak.preload && !C::flatpak_apps(cfg).is_empty()
}

/// Bash-Abschnitt für build.sh: lädt Flatpaks in eine eigene Installation im Cache (als root).
fn flatpak_preload_script(cfg: &Config, target: &str) -> String {
    if !flatpak_preload(cfg) {
        return String::new();
    }
    let farch = C::pacman_arch(cfg);
    let mut lines = vec![
        String::new(),
        "# Flatpak-Apps vorladen (schlägt das fehl, installiert sie das System beim ersten Start)"
            .to_string(),
        format!("FLATPAK_CACHE=\"$BASE/cache/flatpak-{farch}\""),
        "flatpak_preload() {".to_string(),
        "  mkdir -p -- \"$FLATPAK_CACHE\"".to_string(),
        "  export FLATPAK_SYSTEM_DIR=\"$FLATPAK_CACHE\"".to_string(),
    ];
    for (name, url) in C::flatpak_remotes(cfg) {
        lines.push(format!(
            "  flatpak remote-add --system --if-not-exists {} {} || return 1",
            quote_str(&name),
            quote_str(&url)
        ));
    }
    let mut by_remote: Vec<(String, Vec<String>)> = Vec::new();
    for (remote, app) in C::flatpak_apps(cfg) {
        match by_remote.iter_mut().find(|(r, _)| *r == remote) {
            Some((_, apps)) => apps.push(app),
            None => by_remote.push((remote, vec![app])),
        }
    }
    for (remote, apps) in by_remote {
        let apps_q: Vec<String> = apps.iter().map(|a| quote_str(a)).collect();
        lines.push(format!(
            "  flatpak install --system --noninteractive --or-update --arch={farch} {} {} || return 1",
            quote_str(&remote),
            apps_q.join(" ")
        ));
    }
    let (uid, gid) = unsafe { (libc_getuid(), libc_getgid()) };
    lines.extend([
        "}".to_string(),
        "if ! command -v flatpak >/dev/null; then".to_string(),
        "  echo \"WARNUNG: flatpak ist nicht installiert – die Apps werden erst beim ersten Start geladen.\"".to_string(),
        "elif echo '==> Lade Flatpak-Apps' && flatpak_preload; then".to_string(),
        target.to_string(),
        "else".to_string(),
        "  echo \"WARNUNG: Flatpak-Apps konnten nicht vorgeladen werden – sie werden beim ersten Start geladen.\"".to_string(),
        "fi".to_string(),
        format!("chown -R {uid}:{gid} -- \"$BASE/cache\" 2>/dev/null || true"),
        String::new(),
    ]);
    lines.join("\n")
}

/// Konfigurationsdateien für die automatische Anmeldung (Pfad -> Inhalt).
pub fn autologin_files(dm: &str, session: &str, user: &str) -> Vec<(&'static str, String)> {
    match dm {
        "sddm" => vec![(
            "etc/sddm.conf.d/autologin.conf",
            format!("[Autologin]\nUser={user}\nSession={session}\n"),
        )],
        "gdm" => vec![(
            "etc/gdm/custom.conf",
            format!("[daemon]\nAutomaticLoginEnable=True\nAutomaticLogin={user}\n"),
        )],
        "lightdm" => vec![(
            "etc/lightdm/lightdm.conf.d/50-autologin.conf",
            format!("[Seat:*]\nautologin-user={user}\nautologin-session={session}\n"),
        )],
        _ => vec![],
    }
}

fn compose_services(cfg: &Config) -> Vec<String> {
    let (gid, ct) = (&cfg.general.id, &cfg.containers);
    if ct.engine == "none" {
        return Vec::new();
    }
    let mut svcs = Vec::new();
    if ct.preload && !C::container_images(cfg).is_empty() {
        svcs.push(format!("{gid}-container-import.service"));
    }
    svcs.extend(
        ct.stacks
            .iter()
            .filter(|s| s.autostart)
            .map(|s| format!("{gid}-compose@{}.service", s.name)),
    );
    if ct.engine == "podman" && !ct.stacks.is_empty() {
        svcs.push("podman-restart.service".to_string());
    }
    svcs
}

/// Dateien aus releng, die im installierten System bleiben sollen.
fn releng_keep() -> HashSet<&'static str> {
    [
        "etc/resolv.conf",
        "etc/localtime",
        "etc/passwd",
        "etc/shadow",
        "etc/hostname",
        "etc/locale.conf",
        "etc/systemd/system/dbus-org.freedesktop.resolve1.service",
        "etc/systemd/system/dbus-org.freedesktop.timesync1.service",
        "etc/systemd/system/multi-user.target.wants/systemd-resolved.service",
        "etc/systemd/system/sysinit.target.wants/systemd-timesyncd.service",
    ]
    .into_iter()
    .collect()
}

/// Pfade, die der Installer nach dem Offline-Kopieren entfernt (Live-Konfiguration).
fn live_only_paths(
    releng_air: &Path,
    cfg: &Config,
    overlay_files: &HashSet<String>,
) -> (Vec<String>, Vec<String>) {
    let gid = &cfg.general.id;
    let keep = releng_keep();
    let mut files = Vec::new();
    let mut dirs = Vec::new();
    walk_releng(
        releng_air,
        releng_air,
        &keep,
        overlay_files,
        &mut files,
        &mut dirs,
    );
    files.extend([
        "/etc/systemd/system/live-setup.service".to_string(),
        "/etc/systemd/system/multi-user.target.wants/live-setup.service".to_string(),
        "/usr/local/bin/live-setup".to_string(),
        "/etc/sddm.conf.d/autologin.conf".to_string(),
        "/etc/gdm/custom.conf".to_string(),
        "/etc/lightdm/lightdm.conf.d/50-autologin.conf".to_string(),
        "/etc/systemd/system/display-manager.service".to_string(),
        INSTALLER_LIB.to_string(),
        "/etc/distro-installer.json".to_string(),
        "/usr/local/bin/distro-installer".to_string(),
        "/usr/share/applications/distro-installer.desktop".to_string(),
        "/etc/xdg/autostart/distro-installer.desktop".to_string(),
        format!("/usr/share/{gid}/overlay"),
        "/root/.zshrc.local".to_string(),
        "/etc/sudoers.d/00-live".to_string(),
    ]);
    let mut files: Vec<String> = files
        .into_iter()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    files.sort();
    let mut dirs: Vec<String> = dirs
        .into_iter()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    dirs.sort();
    (files, dirs)
}

fn walk_releng(
    base: &Path,
    dir: &Path,
    keep: &HashSet<&'static str>,
    overlay_files: &HashSet<String>,
    files: &mut Vec<String>,
    dirs: &mut Vec<String>,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let rel_dir = dir.strip_prefix(base).unwrap_or(Path::new(""));
    if !rel_dir.as_os_str().is_empty() {
        dirs.push(format!("/{}", rel_dir.to_string_lossy()));
    }
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        let rel = path
            .strip_prefix(base)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if meta.file_type().is_symlink() {
            if !keep.contains(rel.as_str()) && !overlay_files.contains(&rel) {
                files.push(format!("/{rel}"));
            }
        } else if meta.is_dir() {
            walk_releng(base, &path, keep, overlay_files, files, dirs);
        } else if !keep.contains(rel.as_str()) && !overlay_files.contains(&rel) {
            files.push(format!("/{rel}"));
        }
    }
}

pub fn pacman_conf(cfg: &Config) -> String {
    let r = &cfg.repos;
    let default_server = if !r.mirror.trim().is_empty() {
        format!("Server = {}", r.mirror.trim())
    } else {
        "Include = /etc/pacman.d/mirrorlist".to_string()
    };
    // Eigener Spiegel zuerst, die bisherige Quelle bleibt auf Wunsch als Ausweich dahinter
    let ms = &cfg.mirror_server;
    let mut servers = Vec::new();
    if ms.enabled {
        servers.push(crate::mirror::server_line(cfg));
    }
    if !ms.enabled || ms.fallback {
        servers.push(default_server);
    }
    let arm = C::is_image(cfg);
    let mut out = vec![
        "# Erzeugt von Distro Builder".to_string(),
        "[options]".to_string(),
        "HoldPkg     = pacman glibc".to_string(),
        format!(
            "Architecture = {}",
            if arm { C::pacman_arch(cfg) } else { "auto" }
        ),
        "Color".to_string(),
        "ILoveCandy".to_string(),
        "ParallelDownloads = 5".to_string(),
        "SigLevel    = Required DatabaseOptional".to_string(),
        "LocalFileSigLevel = Optional".to_string(),
    ];
    // Der Kernel des Telefons hat kein Landlock – pacmans Download-Sandbox scheitert dort
    if C::is_phone(cfg) {
        out.push("DisableSandbox".to_string());
    }
    out.push(String::new());
    if ms.enabled && ms.own_repo {
        out.push(format!("[{}]", cfg.general.id));
        out.push("SigLevel = Optional TrustAll".to_string());
        out.push(format!(
            "Server = {}/$repo/os/$arch",
            crate::mirror::base_url(cfg)
        ));
        out.push(String::new());
    }
    for repo in r.custom.iter().filter(|r| r.first) {
        out.push(format!("[{}]", repo.name));
        out.push(format!(
            "SigLevel = {}",
            if repo.siglevel.is_empty() {
                "Optional TrustAll"
            } else {
                &repo.siglevel
            }
        ));
        out.push(format!("Server = {}", repo.server));
        out.push(String::new());
    }
    // Arch Linux ARM: keine Testing- und multilib-Repos, dafür [alarm] und [aur]
    let official: Vec<(bool, &str)> = if arm {
        vec![
            (true, "core"),
            (r.extra, "extra"),
            (true, "alarm"),
            (true, "aur"),
        ]
    } else {
        vec![
            (r.core_testing, "core-testing"),
            (true, "core"),
            (r.extra_testing, "extra-testing"),
            (r.extra, "extra"),
            (r.multilib, "multilib"),
        ]
    };
    for (enabled, name) in official {
        if enabled {
            out.push(format!("[{name}]"));
            out.extend(servers.iter().cloned());
            out.push(String::new());
        }
    }
    for repo in r.custom.iter().filter(|r| !r.first) {
        out.push(format!("[{}]", repo.name));
        out.push(format!(
            "SigLevel = {}",
            if repo.siglevel.is_empty() {
                "Optional TrustAll"
            } else {
                &repo.siglevel
            }
        ));
        out.push(format!("Server = {}", repo.server));
        out.push(String::new());
    }
    out.join("\n")
}

/// Lokales Repo für Pakete, die der Build aus den Quellen baut (nothing-de).
fn local_repo_dir(cfg: &Config) -> PathBuf {
    paths(cfg).base.join("cache/localrepo")
}

fn local_repo_name(cfg: &Config) -> String {
    format!("{}-local", cfg.general.id)
}

/// pacman.conf für mkarchiso: wie [`pacman_conf`], dazu das lokale Repo des Builds.
/// Ins Live-System kommt es nicht – dort gibt es den Pfad nicht.
pub fn pacman_conf_build(cfg: &Config) -> String {
    let conf = pacman_conf(cfg);
    if C::local_packages(cfg).is_empty() {
        return conf;
    }
    let section = format!(
        "[{}]\nSigLevel = Optional TrustAll\nServer = file://{}\n\n",
        local_repo_name(cfg),
        local_repo_dir(cfg).display()
    );
    // Vor die offiziellen Repos, direkt nach [options]
    match conf.find("\n\n") {
        Some(i) => format!("{}\n\n{section}{}", &conf[..i], &conf[i + 2..]),
        None => conf + "\n" + &section,
    }
}

/// Bash: Quellen von Nothing_Wayland nach `$dest` holen (lokaler Checkout oder GitHub).
fn nothing_fetch_script(cfg: &Config, dest: &str) -> String {
    let src = cfg.packages.nothing_src.trim();
    let mut s = format!("NOTHING_DIR={dest}\nrm -rf -- \"$NOTHING_DIR\"\n");
    if src.is_empty() {
        s += &format!(
            "git clone -q --depth 1 {} \"$NOTHING_DIR\"\nrm -rf -- \"$NOTHING_DIR/.git\"\n",
            quote_str(C::NOTHING_REPO_URL)
        );
    } else {
        s += &format!(
            "mkdir -p -- \"$NOTHING_DIR\"\ntar -C {} --exclude=./.git --exclude=./src --exclude=./pkg --exclude=./build \\\n  --exclude=./.pytest_cache --exclude='./*.pkg.tar.*' -cf - . | tar -C \"$NOTHING_DIR\" -xf -\n",
            quote_str(src)
        );
    }
    s
}

/// Bash für build.sh der ISO: nothing-de auf dem Host bauen und ins lokale Repo legen.
fn nothing_iso_script(cfg: &Config, uid: u32, gid: u32) -> String {
    if !C::builds_nothing(cfg) {
        return String::new();
    }
    let repo = quote_str(&local_repo_dir(cfg).to_string_lossy());
    let db = local_repo_name(cfg);
    format!(
        "echo \"==> Baue {pkg} aus den Quellen\"\nfor t in git makepkg repo-add setpriv; do\n  command -v \"$t\" >/dev/null || {{ echo \"FEHLER: $t fehlt (pacman -S git base-devel pacman util-linux)\" >&2; exit 1; }}\ndone\nmkdir -p -- \"$BASE/cache\"\n{fetch}chown -R {uid}:{gid} -- \"$NOTHING_DIR\"\nas_user() {{ (cd \"$NOTHING_DIR\" && setpriv --reuid={uid} --regid={gid} --init-groups env HOME=\"$(getent passwd {uid} | cut -d: -f6)\" \"$@\"); }}\nBUILD_DEPS=$(as_user bash -c 'source ./PKGBUILD && printf \"%s\\n\" \"${{depends[@]}}\" \"${{makedepends[@]}}\"' | sed 's/[<>=].*//')\necho \"Bauabhängigkeiten auf diesem Rechner: $(echo $BUILD_DEPS)\"\npacman -S --needed --noconfirm --asdeps {makedeps} $BUILD_DEPS\nas_user makepkg -f --noconfirm --nocheck\nLOCALREPO={repo}\nmkdir -p -- \"$LOCALREPO\"\nrm -f -- \"$LOCALREPO\"/{pkg}-*.pkg.tar.* \"$LOCALREPO\"/{db}.*\ncp -- \"$NOTHING_DIR\"/{pkg}-[0-9]*.pkg.tar.* \"$LOCALREPO/\"\nrepo-add -q \"$LOCALREPO/{db}.db.tar.gz\" \"$LOCALREPO\"/*.pkg.tar.*\n",
        pkg = C::NOTHING_PKG,
        fetch = nothing_fetch_script(cfg, "\"$BASE/cache/nothing-de-src\""),
        makedeps = C::NOTHING_MAKEDEPS.join(" "),
    )
}

pub fn installer_json(cfg: &Config, live_files: &[String], live_dirs: &[String]) -> String {
    let (g, i) = (&cfg.general, &cfg.installer);
    let mut data_paths = Vec::new();
    if cfg.ai.ollama && !cfg.ai.models.is_empty() {
        data_paths.push(OLLAMA_MODELS_DIR.to_string());
    }
    if cfg.containers.preload && !C::container_images(cfg).is_empty() {
        data_paths.push(format!("/var/lib/{}/container-images", g.id));
    }
    if flatpak_preload(cfg) {
        data_paths.push(format!("/var/lib/{}/flatpak.tar", g.id));
    }
    let conf = InstallerConf {
        name: g.name.clone(),
        id: g.id.clone(),
        hostname: g.hostname.clone(),
        logo: if !cfg.branding.logo.is_empty() {
            format!("/usr/share/{}/logo.png", g.id)
        } else {
            String::new()
        },
        welcome: i.welcome.clone(),
        packages: C::target_packages(cfg),
        services: {
            let mut s = C::target_services(cfg);
            s.extend(extra_services(cfg));
            s
        },
        kernel_params: C::kernel_params(cfg),
        zram: i.zram,
        // Lokal gebaute Pakete gibt es nur auf der ISO
        allow_online: i.allow_online && C::local_packages(cfg).is_empty(),
        data_paths,
        live_files: live_files.to_vec(),
        live_dirs: live_dirs.to_vec(),
        desktop: cfg.packages.desktop.clone(),
        fastfetch_on_terminal: cfg.branding.fastfetch_on_terminal,
        defaults: InstallerDefaults {
            locale: i.locale.clone(),
            timezone: i.timezone.clone(),
            keyboard: i.keyboard.clone(),
            filesystem: i.filesystem.clone(),
            source: i.source.clone(),
            encrypt: i.encrypt,
            bootloader: i.bootloader.clone(),
            swap_gb: i.swap_gb,
        },
    };
    serde_json::to_string_pretty(&conf).unwrap()
}

fn rebrand_boot(profile: &Path, name: &str) -> std::io::Result<()> {
    for sub in ["efiboot", "grub", "syslinux"] {
        let dir = profile.join(sub);
        if !dir.exists() {
            continue;
        }
        for entry in walkdir(&dir) {
            if !matches!(
                entry.extension().and_then(|e| e.to_str()),
                Some("cfg") | Some("conf")
            ) {
                continue;
            }
            let Ok(text) = fs::read_to_string(&entry) else {
                continue;
            };
            let mut new = text.replace("Arch Linux install medium", &format!("{name} Live"));
            new = new
                .replace("install Arch Linux", &format!("install {name}"))
                .replace("Arch Linux", name);
            if new != text {
                fs::write(&entry, new)?;
            }
        }
    }
    Ok(())
}

pub fn live_setup_script(cfg: &Config) -> String {
    let l = &cfg.live;
    let flag = |b: bool| if b { "1" } else { "0" };
    template("live-setup.sh", cfg)
        .replace("@@LIVEUSER@@", &l.username)
        .replace("@@LIVEHASH@@", &l.password_hash)
        .replace("@@SUDO@@", &l.sudo)
        .replace("@@AUTOLOGIN@@", flag(l.autologin))
        .replace("@@FASTFETCH@@", flag(cfg.branding.fastfetch_on_terminal))
}

/// Hängt einen Kernel-Parameter an alle Live-Booteinträge an (UEFI, GRUB, Syslinux; ohne PXE).
fn add_boot_param(profile: &Path, param: &str) -> std::io::Result<()> {
    for sub in ["efiboot", "grub", "syslinux"] {
        for file in walkdir(&profile.join(sub)) {
            let name = file.file_name().map(|n| n.to_string_lossy().into_owned());
            if name.as_deref().is_none_or(|n| n.contains("pxe")) {
                continue;
            }
            let Ok(text) = fs::read_to_string(&file) else {
                continue;
            };
            let new: Vec<String> = text
                .lines()
                .map(|line| {
                    if line.contains("archisobasedir=") && !line.contains(param) {
                        format!("{line} {param}")
                    } else {
                        line.to_string()
                    }
                })
                .collect();
            let mut new = new.join("\n");
            if text.ends_with('\n') {
                new.push('\n');
            }
            if new != text {
                fs::write(&file, new)?;
            }
        }
    }
    Ok(())
}

fn walkdir(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(walkdir(&path));
        } else {
            out.push(path);
        }
    }
    out
}

fn edit_profiledef(
    cfg: &Config,
    profile: &Path,
    perms: &[(String, String)],
) -> std::io::Result<()> {
    let g = &cfg.general;
    let p = profile.join("profiledef.sh");
    let mut text = fs::read_to_string(&p)?;
    let label_re = Regex::new(r"[^A-Z0-9_]").unwrap();
    let mut label: String = label_re.replace_all(&g.id.to_uppercase(), "_").into_owned();
    label.truncate(22);
    let repl: Vec<(&str, String)> = vec![
        ("iso_name", quote_str(&g.id)),
        (
            "iso_label",
            format!("\"{label}_$(date --date=\"@${{SOURCE_DATE_EPOCH:-$(date +%s)}}\" +%Y%m)\""),
        ),
        (
            "iso_publisher",
            quote_str(if g.publisher.is_empty() {
                &g.name
            } else {
                &g.publisher
            }),
        ),
        (
            "iso_application",
            quote_str(&format!("{} Live/Installations-Medium", g.name)),
        ),
        (
            "iso_version",
            format!(
                "{}\"$(date --date=\"@${{SOURCE_DATE_EPOCH:-$(date +%s)}}\" +%Y.%m.%d)\"",
                quote_str(&format!("{}-", g.version))
            ),
        ),
    ];
    // Use a closure replacer (not a `$`-expanding string replacer) since the
    // replacement values themselves contain literal `$` (date substitutions).
    for (key, val) in &repl {
        let line_re = Regex::new(&format!(r"(?m)^{key}=.*$")).unwrap();
        let replacement = format!("{key}={val}");
        text = line_re
            .replace(&text, |_: &regex::Captures| replacement.clone())
            .into_owned();
    }
    if cfg.build.compression == "zstd" {
        let re = Regex::new(r"(?m)^airootfs_image_tool_options=.*$").unwrap();
        text = re
            .replace(&text, |_: &regex::Captures| {
                "airootfs_image_tool_options=('-comp' 'zstd' '-Xcompression-level' '15' '-b' '1M')"
                    .to_string()
            })
            .into_owned();
    }
    text.push_str("\n# Distro Builder\nfile_permissions+=(\n");
    for (path, mode) in perms {
        text.push_str(&format!("  [\"{path}\"]=\"{mode}\"\n"));
    }
    text.push(')');
    text.push('\n');
    fs::write(&p, text)
}

pub fn build_script(cfg: &Config) -> String {
    let pth = paths(cfg);
    let uid = unsafe { libc_getuid() };
    let gid = unsafe { libc_getgid() };
    // Flatpaks als Tar-Archiv: mkarchiso kopiert airootfs ohne Dateirechte, das Archiv behält sie
    let tar = format!(
        "\"$PROFILE/airootfs/var/lib/{}/flatpak.tar\"",
        cfg.general.id
    );
    let flatpak = flatpak_preload_script(
        cfg,
        &format!("  tar -C \"$FLATPAK_CACHE\" -cf {tar} . && chown {uid}:{gid} -- {tar}"),
    );
    let nothing = nothing_iso_script(cfg, uid, gid);
    format!(
        "#!/bin/bash\n# Erzeugt von Distro Builder – kann auch manuell mit 'sudo bash build.sh' ausgeführt werden.\nset -euo pipefail\nBASE={}\nPROFILE={}\nWORK={}\nOUT={}\nif ! command -v mkarchiso >/dev/null; then\n  echo \"FEHLER: mkarchiso nicht gefunden. Bitte 'pacman -S archiso' installieren.\" >&2\n  exit 1\nfi\ncleanup() {{ rm -rf -- \"$WORK\"; }}\ntrap cleanup EXIT\nrm -rf -- \"$WORK\"\nmkdir -p -- \"$OUT\"\n{nothing}{flatpak}\nmkarchiso -v -r -w \"$WORK\" -o \"$OUT\" \"$PROFILE\"\nchown -R {uid}:{gid} -- \"$OUT\"\necho \"##DONE##\"\n",
        quote_str(&pth.base.to_string_lossy()),
        quote_str(&pth.profile.to_string_lossy()),
        quote_str(&pth.work.to_string_lossy()),
        quote_str(&pth.out.to_string_lossy()),
    )
}

/// Minimal libc shims so the core crate doesn't need the `libc` crate just for
/// two syscalls already exposed indirectly via `std`.
mod ids {
    extern "C" {
        pub fn getuid() -> u32;
        pub fn getgid() -> u32;
    }
}
unsafe fn libc_getuid() -> u32 {
    ids::getuid()
}
unsafe fn libc_getgid() -> u32 {
    ids::getgid()
}

/// Paths to the two compiled installer binaries that get copied into the
/// generated profile. Resolve with [`locate_installer_binaries`].
pub struct InstallerBinaries {
    pub gui: PathBuf,
    pub backend: PathBuf,
}

/// Looks for `distro-installer` and `distro-installer-backend` next to the
/// running executable first (development builds, same `target/` dir), then
/// at the fixed installed location used by the Makefile.
pub fn locate_installer_binaries() -> Option<InstallerBinaries> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        // Next to our own binary first. `cargo test` binaries live deeper than
        // `cargo build`'s: in `target/<profile>/deps/`, and since Cargo's new
        // layout in `target/<profile>/build/<crate>/<hash>/out/`. So look in the
        // parent directories too.
        candidates.extend(exe.ancestors().skip(1).take(5).map(Path::to_path_buf));
    }
    candidates.push(PathBuf::from("/usr/lib/distro-builder/bin"));
    candidates.push(PathBuf::from("/usr/local/lib/distro-builder/bin"));
    for dir in candidates {
        let gui = dir.join("distro-installer");
        let backend = dir.join("distro-installer-backend");
        if gui.is_file() && backend.is_file() {
            return Some(InstallerBinaries { gui, backend });
        }
    }
    None
}

pub fn generate(
    cfg: &Config,
    mut log: impl FnMut(&str),
    releng: &Path,
    installer_binaries: Option<&InstallerBinaries>,
) -> Result<Paths, ProfileError> {
    let (errors, _warnings) = C::validate(cfg);
    if !errors.is_empty() {
        return Err(ProfileError::Validation(errors.join("\n")));
    }
    if C::is_image(cfg) {
        return generate_image(cfg, log);
    }
    if !releng.is_dir() {
        return Err(ProfileError::MissingReleng(
            releng.to_string_lossy().into_owned(),
        ));
    }

    let g = &cfg.general;
    let gid = &g.id;
    let pth = paths(cfg);
    fs::create_dir_all(&pth.base)?;
    let profile = &pth.profile;
    log(&format!("Erzeuge Profil in {}", profile.display()));
    remove_path(profile);
    copy_dir_all(releng, profile)?;
    let air = profile.join("airootfs");
    let systemd = air.join("etc/systemd/system");
    let mut perms: Vec<(String, String)> = Vec::new();

    // Pakete
    let releng_pkgs_text = fs::read_to_string(releng.join("packages.x86_64"))?;
    let releng_pkgs: Vec<String> = releng_pkgs_text
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.to_string())
        .collect();
    let pkgs = C::live_packages(cfg, &releng_pkgs);
    write_file(&profile.join("packages.x86_64"), &(pkgs.join("\n") + "\n"))?;
    log(&format!("{} Pakete für das Live-System", pkgs.len()));
    if !cfg.packages.rescue_tools {
        for unit in C::minimal_drop_units() {
            remove_path(&systemd.join(unit));
        }
    }

    // Repositories
    write_file(&profile.join("pacman.conf"), &pacman_conf_build(cfg))?;
    write_file(&air.join("etc/pacman.conf"), &pacman_conf(cfg))?;
    if C::builds_nothing(cfg) {
        log("Nothing-Desktop: nothing-de wird beim Bauen aus den Quellen gebaut");
    }

    // Branding
    write_file(&air.join("etc/hostname"), &(g.hostname.clone() + "\n"))?;
    let kb = &cfg.installer.keyboard;
    write_file(
        &air.join("etc/vconsole.conf"),
        &format!("KEYMAP={}\n", console_keymap(kb)),
    )?;
    write_file(
        &air.join("etc/X11/xorg.conf.d/00-keyboard.conf"),
        &format!(
            "Section \"InputClass\"\n    Identifier \"system-keyboard\"\n    MatchIsKeyboard \"on\"\n    Option \"XkbLayout\" \"{kb}\"\nEndSection\n"
        ),
    )?;
    let execs = build_overlay(cfg, &air)?;
    if flatpak_preload(cfg) {
        fs::create_dir_all(air.join("var/lib").join(gid))?;
    }
    let staging = air.join("usr/share").join(gid).join("overlay");
    build_overlay(cfg, &staging)?;
    let mut overlay_files = HashSet::new();
    for path in walkdir(&staging) {
        if let Ok(rel) = path.strip_prefix(&staging) {
            overlay_files.insert(rel.to_string_lossy().into_owned());
        }
    }
    for e in &execs {
        perms.push((e.clone(), "0:0:755".to_string()));
    }
    rebrand_boot(profile, &g.name)?;
    if !cfg.branding.wallpaper.is_empty()
        && save_image(
            Path::new(&cfg.branding.wallpaper),
            &profile.join("syslinux/splash.png"),
            None,
            Some((640, 480)),
        )
    {
        log("Bootmenü-Hintergrund ersetzt");
    }

    // Desktop-Live-Umgebung
    let desktop = C::desktop_info(cfg);
    if let Some(dm) = desktop.display_manager {
        log(&format!("Live-Desktop: {} ({dm})", desktop.label));
        for unit in [
            "multi-user.target.wants/systemd-networkd.service",
            "multi-user.target.wants/iwd.service",
            "sockets.target.wants/systemd-networkd.socket",
            "dbus-org.freedesktop.network1.service",
            "network-online.target.wants/systemd-networkd-wait-online.service",
        ] {
            remove_path(&systemd.join(unit));
        }
        symlink(
            "/usr/lib/systemd/system/NetworkManager.service",
            &systemd.join("multi-user.target.wants/NetworkManager.service"),
        )?;
        symlink(
            &format!("/usr/lib/systemd/system/{dm}.service"),
            &systemd.join("display-manager.service"),
        )?;
        let session = desktop.session.unwrap_or("");
        if cfg.live.autologin {
            for (rel, content) in autologin_files(dm, session, &cfg.live.username) {
                write_file(&air.join(rel), &content)?;
            }
        }
    }

    // Live-Benutzer (mit und ohne Desktop)
    let live = &cfg.live;
    log(&format!(
        "Live-Benutzer: {} ({}, {})",
        live.username,
        if live.password_hash.is_empty() {
            "ohne Passwort"
        } else {
            "mit Passwort"
        },
        C::sudo_modes()
            .into_iter()
            .find(|(k, _)| *k == live.sudo)
            .map(|(_, l)| l)
            .unwrap_or("sudo ohne Passwort")
    ));
    write_file(
        &air.join("usr/local/bin/live-setup"),
        &live_setup_script(cfg),
    )?;
    perms.push((
        "/usr/local/bin/live-setup".to_string(),
        "0:0:755".to_string(),
    ));
    write_file(
        &systemd.join("live-setup.service"),
        &template("live-setup.service", cfg),
    )?;
    symlink(
        "/etc/systemd/system/live-setup.service",
        &systemd.join("multi-user.target.wants/live-setup.service"),
    )?;
    // Konsole: statt root automatisch als Live-Benutzer anmelden (oder Anmeldemaske)
    let getty = systemd.join("getty@tty1.service.d/autologin.conf");
    if live.autologin {
        write_file(
            &getty,
            &format!(
                "[Service]\nExecStart=\nExecStart=-/usr/bin/agetty --noreset --noclear --autologin {} - ${{TERM}}\n",
                live.username
            ),
        )?;
    } else {
        remove_path(&getty);
    }
    if C::live_only(cfg) && cfg.flatpak.enabled {
        symlink(
            &format!("/etc/systemd/system/{gid}-flatpak-setup.service"),
            &systemd.join(format!(
                "multi-user.target.wants/{gid}-flatpak-setup.service"
            )),
        )?;
        if flatpak_preload(cfg) {
            // Mitgelieferte Flatpaks direkt ins SquashFS: Der Hook läuft während mkarchiso im
            // chroot (Dateirechte bleiben erhalten) und wird danach von releng wieder entfernt.
            write_file(
                &air.join("etc/pacman.d/hooks").join(format!("zz-{gid}-flatpak-live.hook")),
                &format!(
                    "# remove from airootfs!\n[Trigger]\nOperation = Install\nType = Package\nTarget = flatpak\n\n[Action]\nDescription = Flatpak-Apps ins Live-System übernehmen...\nWhen = PostTransaction\nExec = /bin/sh -c 'T=/var/lib/{gid}/flatpak.tar; [ -f \"$T\" ] && mkdir -p /var/lib/flatpak && tar -xpf \"$T\" -C /var/lib/flatpak && rm -f \"$T\"; exit 0'\n"
                ),
            )?;
        }
    }
    if live.copytoram {
        add_boot_param(profile, "copytoram")?;
        log("Live-System wird beim Start in den RAM geladen (copytoram)");
    }

    // Installer
    if C::installer_active(cfg) {
        log("Grafischer Installer wird eingebunden");
        match installer_binaries {
            Some(bins) => {
                let lib = PathBuf::from(format!("{}{INSTALLER_LIB}", air.display()));
                fs::create_dir_all(&lib)?;
                fs::copy(&bins.backend, lib.join("distro-installer-backend"))?;
                fs::set_permissions(
                    lib.join("distro-installer-backend"),
                    fs::Permissions::from_mode(0o755),
                )?;
                perms.push((
                    format!("{INSTALLER_LIB}/distro-installer-backend"),
                    "0:0:755".to_string(),
                ));
                fs::create_dir_all(air.join("usr/local/bin"))?;
                fs::copy(&bins.gui, air.join("usr/local/bin/distro-installer"))?;
                fs::set_permissions(
                    air.join("usr/local/bin/distro-installer"),
                    fs::Permissions::from_mode(0o755),
                )?;
                perms.push((
                    "/usr/local/bin/distro-installer".to_string(),
                    "0:0:755".to_string(),
                ));

                let (live_files, live_dirs) =
                    live_only_paths(&releng.join("airootfs"), cfg, &overlay_files);
                write_file(
                    &air.join("etc/distro-installer.json"),
                    &installer_json(cfg, &live_files, &live_dirs),
                )?;
                let icon = if !cfg.branding.logo.is_empty() {
                    gid.clone()
                } else {
                    "system-software-install".to_string()
                };
                let desktop_entry = format!(
                    "[Desktop Entry]\nType=Application\nName={} installieren\nComment={} auf der Festplatte installieren\nExec=distro-installer\nIcon={icon}\nTerminal=false\nCategories=System;\n",
                    g.name, g.name
                );
                write_file(
                    &air.join("usr/share/applications/distro-installer.desktop"),
                    &desktop_entry,
                )?;
                if cfg.installer.autostart {
                    write_file(
                        &air.join("etc/xdg/autostart/distro-installer.desktop"),
                        &desktop_entry,
                    )?;
                }
            }
            None => {
                return Err(ProfileError::Validation(
                    "Die distro-installer-Binärdateien wurden nicht gefunden – Installer kann nicht eingebunden werden.".to_string(),
                ));
            }
        }
    } else if cfg.branding.fastfetch_on_terminal {
        write_file(&air.join("root/.zshrc.local"), "fastfetch\n")?;
    }

    // KI im Live-System direkt nutzbar
    if cfg.ai.ollama {
        symlink(
            "/usr/lib/systemd/system/ollama.service",
            &systemd.join("multi-user.target.wants/ollama.service"),
        )?;
        if !cfg.ai.models.is_empty() {
            log(&format!("KI-Modelle: {}", cfg.ai.models.join(", ")));
        }
    }
    if cfg.containers.engine != "none" {
        let n_images = if cfg.containers.preload {
            C::container_images(cfg).len()
        } else {
            0
        };
        log(&format!(
            "Container: {}, {} Stack(s), {n_images} vorab geladene(s) Image(s)",
            cfg.containers.engine,
            cfg.containers.stacks.len()
        ));
    }

    edit_profiledef(cfg, profile, &perms)?;
    write_file_mode(&pth.script, &build_script(cfg), 0o755)?;
    write_file(
        &pth.base.join("project.json"),
        &serde_json::to_string_pretty(cfg).unwrap(),
    )?;
    log("Profil fertig");
    Ok(pth)
}

// ---------------------------------------------------------------- ARM: fertiges Disk-Image

/// Arch Linux ARM Build System
const ALARM_KEY: &str = "68B3537F39A313B3E574D06777193F152BDBE6A6";

fn image_services(cfg: &Config) -> Vec<String> {
    let gid = &cfg.general.id;
    let mut svcs = C::target_services(cfg);
    svcs.extend(extra_services(cfg));
    let mut own = vec![format!("{gid}-pacman-init.service")];
    // Auf dem Telefon vergrößert tetris-growfs die userdata-Partition
    if !C::is_phone(cfg) {
        own.insert(0, format!("{gid}-growfs.service"));
    }
    for s in own {
        if !svcs.contains(&s) {
            svcs.push(s);
        }
    }
    svcs
}

fn keyboard_conf(kb: &str) -> String {
    format!(
        "Section \"InputClass\"\n    Identifier \"system-keyboard\"\n    MatchIsKeyboard \"on\"\n    Option \"XkbLayout\" \"{kb}\"\nEndSection\n"
    )
}

/// Systemeinstellungen, die beim ISO der Installer setzt – hier direkt ins Image.
fn image_overlay(cfg: &Config, air: &Path) -> std::io::Result<()> {
    let (g, i, img) = (&cfg.general, &cfg.installer, &cfg.image);
    let (gid, host, kb) = (&g.id, &g.hostname, &i.keyboard);
    write_file(&air.join("etc/hostname"), &format!("{host}\n"))?;
    write_file(
        &air.join("etc/hosts"),
        &format!("127.0.0.1 localhost\n::1 localhost\n127.0.1.1 {host}.localdomain {host}\n"),
    )?;
    write_file(
        &air.join("etc/locale.conf"),
        &format!("LANG={}\n", i.locale),
    )?;
    write_file(
        &air.join("etc/vconsole.conf"),
        &format!("KEYMAP={}\n", console_keymap(kb)),
    )?;
    write_file(
        &air.join("etc/X11/xorg.conf.d/00-keyboard.conf"),
        &keyboard_conf(kb),
    )?;
    write_file(
        &air.join("etc/sudoers.d/10-wheel"),
        "%wheel ALL=(ALL:ALL) ALL\n",
    )?;
    if C::is_phone(cfg) {
        // growfs, Bootloader und Netzwerk richtet cmf-phone1-arch selbst ein
        return write_file(
            &air.join("etc/systemd/system")
                .join(format!("{gid}-pacman-init.service")),
            &pacman_init_unit(&g.name),
        );
    }
    let desktop = C::desktop_info(cfg);
    if let Some(dm) = desktop.display_manager {
        if img.autologin {
            for (rel, content) in autologin_files(dm, desktop.session.unwrap_or(""), &img.username)
            {
                write_file(&air.join(rel), &content)?;
            }
        }
    }
    write_file_mode(
        &air.join("usr/local/bin").join(format!("{gid}-growfs")),
        &format!(
            "#!/bin/sh\n# Vergrößert die Root-Partition beim ersten Start auf den ganzen Datenträger\nset -e\nROOT=$(findmnt -no SOURCE /)\nDISK=/dev/$(lsblk -no PKNAME \"$ROOT\")\nPART=$(cat \"/sys/class/block/$(basename \"$ROOT\")/partition\")\nsfdisk --relocate gpt-bak-std \"$DISK\" 2>/dev/null || true\necho ', +' | sfdisk --force --no-reread -N \"$PART\" \"$DISK\" || true\npartx -u \"$DISK\" || true\nresize2fs \"$ROOT\"\nmkdir -p /var/lib/{gid} && touch /var/lib/{gid}/growfs.done\n"
        ),
        0o755,
    )?;
    write_file(
        &air.join("etc/systemd/system").join(format!("{gid}-growfs.service")),
        &format!(
            "[Unit]\nDescription={}: Root-Partition vergrößern\nConditionPathExists=!/var/lib/{gid}/growfs.done\nAfter=local-fs.target\n\n[Service]\nType=oneshot\nExecStart=/usr/local/bin/{gid}-growfs\n\n[Install]\nWantedBy=multi-user.target\n",
            g.name
        ),
    )?;
    write_file(
        &air.join("etc/systemd/system")
            .join(format!("{gid}-pacman-init.service")),
        &pacman_init_unit(&g.name),
    )?;
    Ok(())
}

fn pacman_init_unit(name: &str) -> String {
    format!(
        "[Unit]\nDescription={name}: Paketschlüssel einrichten\nConditionPathExists=!/etc/pacman.d/gnupg\nBefore=archlinux-keyring-wkd-sync.service\n\n[Service]\nType=oneshot\nExecStart=/usr/bin/pacman-key --init\nExecStart=/usr/bin/pacman-key --populate archlinuxarm\n\n[Install]\nWantedBy=multi-user.target\n"
    )
}

pub fn image_setup_script(cfg: &Config) -> String {
    let (g, i, img) = (&cfg.general, &cfg.installer, &cfg.image);
    let services: Vec<String> = image_services(cfg).iter().map(|s| quote_str(s)).collect();
    let flag = |b: bool| if b { "1" } else { "0" };
    let has_dm = C::desktop_info(cfg).display_manager.is_some();
    let phone = C::is_phone(cfg);
    let user = if phone { C::PHONE_USER } else { &img.username };
    let vars = [
        format!("PLATFORM={}", quote_str(C::arch(cfg))),
        format!("KERNEL={}", quote_str(&C::kernel(cfg))),
        format!("NAME={}", quote_str(&g.name)),
        format!("GID={}", quote_str(&g.id)),
        format!("USERNAME={}", quote_str(user)),
        format!("PASSWORD={}", quote_str(&img.password)),
        format!("EXPIRE={}", flag(img.expire_password && !phone)),
        format!("AUTOLOGIN={}", flag(img.autologin && has_dm)),
        format!("FASTFETCH={}", flag(cfg.branding.fastfetch_on_terminal)),
        format!("DESKTOP={}", flag(cfg.packages.desktop != "none")),
        format!("LOCALE={}", quote_str(&i.locale)),
        format!("TIMEZONE={}", quote_str(&i.timezone)),
        format!("KPARAMS={}", quote_str(&C::kernel_params(cfg).join(" "))),
        format!("SERVICES=({})", services.join(" ")),
    ]
    .join("\n");
    include_str!("../templates/image-setup.sh")
        .replace("@@NAME@@", &g.name)
        .replace("@@VARS@@", &vars)
}

pub fn image_build_script(cfg: &Config) -> String {
    let pth = paths(cfg);
    let g = &cfg.general;
    let plat = C::arch(cfg);
    let (uid, gid) = unsafe { (libc_getuid(), libc_getgid()) };
    let label_re = Regex::new(r"[^A-Za-z0-9_]").unwrap();
    let mut label = label_re.replace_all(&g.id, "_").into_owned();
    label.truncate(16);
    let layout = if plat == "rpi" {
        "'label: dos\\n,512MiB,c,*\\n,,L\\n'"
    } else {
        "'label: gpt\\n,512MiB,U\\n,,L\\n'"
    };
    let flatpak = flatpak_preload_script(
        cfg,
        "  mkdir -p \"$MNT/var/lib/flatpak\" && cp -a \"$FLATPAK_CACHE/.\" \"$MNT/var/lib/flatpak/\" && chown -R 0:0 \"$MNT/var/lib/flatpak\"",
    );
    let (tool, compress) = if cfg.build.compression == "xz" {
        ("xz", "xz -T0 -c \"$IMG\" > \"$OUT/$IMG_NAME.img.xz\"")
    } else {
        (
            "zstd",
            "zstd -T0 -q -f -o \"$OUT/$IMG_NAME.img.zst\" \"$IMG\"",
        )
    };
    include_str!("../templates/image-build.sh")
        .replace("@@ARCH_LABEL@@", C::arch_info(cfg).label)
        .replace("@@BASE@@", &quote_str(&pth.base.to_string_lossy()))
        .replace("@@PROFILE@@", &quote_str(&pth.profile.to_string_lossy()))
        .replace("@@WORK@@", &quote_str(&pth.work.to_string_lossy()))
        .replace("@@OUT@@", &quote_str(&pth.out.to_string_lossy()))
        .replace("@@URL@@", &quote_str(C::alarm_tarball(plat)))
        .replace(
            "@@IMG_PREFIX@@",
            &quote_str(&format!("{}-{}-{plat}-", g.id, g.version)),
        )
        .replace("@@SIZE_GB@@", &cfg.image.size_gb.to_string())
        .replace("@@ALARM_KEY@@", ALARM_KEY)
        .replace("@@LAYOUT@@", layout)
        .replace("@@LABEL@@", &quote_str(&label))
        .replace("@@NOTHING@@", &nothing_image_script(cfg))
        .replace("@@FLATPAK@@", &flatpak)
        .replace("@@TOOL@@", tool)
        .replace("@@COMPRESS@@", compress)
        .replace("@@UID@@", &uid.to_string())
        .replace("@@GID@@", &gid.to_string())
}

/// Bash für image-build.sh: Quellen von nothing-de ins Image legen, setup.sh baut sie dort.
fn nothing_image_script(cfg: &Config) -> String {
    if !C::builds_nothing(cfg) {
        return String::new();
    }
    format!(
        "echo \"==> Hole die Quellen von {}\"\n{}",
        C::NOTHING_PKG,
        nothing_fetch_script(cfg, "\"$MNT/root/nothing-de-src\"")
    )
}

/// Zweite Stufe auf dem Telefon (scripts/setup-phone.sh von cmf-phone1-arch).
/// `$REPO` setzt phone-build.sh davor, `$1` ist das Halium-Image.
fn phone_stage2_script(cfg: &Config) -> String {
    let mut lines = vec![format!(
        "export SUDO_PASS={}",
        quote_str(&cfg.image.password)
    )];
    if cfg.packages.desktop != "nothing" {
        lines.push("export PHOSH=1".to_string());
    }
    let src = cfg.packages.nothing_src.trim();
    if cfg.packages.desktop == "nothing" && !src.is_empty() {
        lines.push(format!("export NOTHING_SRC={}", quote_str(src)));
    }
    lines.push("IMG=${1:?Aufruf: zweite-stufe.sh <halium-system.img>}".to_string());
    lines.push("\"$REPO/scripts/setup-phone.sh\" \"$IMG\"".to_string());
    if C::phone_profile(cfg) == "desktop" {
        // setup-desktop.sh baut libhybris für GNOME auf der GPU – erst nach dem Neustart
        lines.push("echo \"Warte, bis das Telefon wieder erreichbar ist …\"".to_string());
        lines.push("sleep 20".to_string());
        lines.push(
            "until \"$REPO/scripts/phone-ssh.sh\" true 2>/dev/null; do sleep 5; done".to_string(),
        );
        lines.push("\"$REPO/scripts/setup-desktop.sh\"".to_string());
    }
    lines.join("\n")
}

/// build.sh für das CMF Phone 1: cmf-phone1-arch baut Kernel, Boot-Images und Grundsystem,
/// danach kommen Branding, Pakete und Einstellungen aus Distro Builder ins Image.
pub fn phone_build_script(cfg: &Config) -> String {
    let pth = paths(cfg);
    let g = &cfg.general;
    let (uid, gid) = unsafe { (libc_getuid(), libc_getgid()) };
    let repo = cfg.build.phone_repo.trim();
    let stage2 = phone_stage2_script(cfg);
    let flatpak = flatpak_preload_script(
        cfg,
        "  mkdir -p \"$MNT/var/lib/flatpak\" && cp -a \"$FLATPAK_CACHE/.\" \"$MNT/var/lib/flatpak/\" && chown -R 0:0 \"$MNT/var/lib/flatpak\"",
    );
    include_str!("../templates/phone-build.sh")
        .replace("@@NAME@@", &g.name)
        .replace("@@BASE@@", &quote_str(&pth.base.to_string_lossy()))
        .replace("@@PROFILE@@", &quote_str(&pth.profile.to_string_lossy()))
        .replace("@@WORK@@", &quote_str(&pth.work.to_string_lossy()))
        .replace("@@OUT@@", &quote_str(&pth.out.to_string_lossy()))
        .replace("@@REPO@@", &quote_str(repo))
        .replace("@@REPO_URL@@", &quote_str(C::PHONE_REPO_URL))
        .replace("@@URL@@", &quote_str(C::alarm_tarball("aarch64")))
        .replace("@@PHONE_PROFILE@@", C::phone_profile(cfg))
        .replace("@@SIZE_GB@@", &cfg.image.size_gb.to_string())
        .replace(
            "@@IMG_PREFIX@@",
            &quote_str(&format!("{}-{}-{}-", g.id, g.version, C::PHONE)),
        )
        .replace("@@FLATPAK@@", &flatpak)
        .replace("@@STAGE2@@", &stage2)
        .replace("@@UID@@", &uid.to_string())
        .replace("@@GID@@", &gid.to_string())
}

/// Profil für ein fertiges ARM-Image: Overlay, Paketliste, Einrichtungsskript und build.sh.
pub fn generate_image(cfg: &Config, mut log: impl FnMut(&str)) -> Result<Paths, ProfileError> {
    let pth = paths(cfg);
    fs::create_dir_all(&pth.base)?;
    let profile = &pth.profile;
    log(&format!(
        "Erzeuge Image-Profil für {} in {}",
        C::arch_info(cfg).label,
        profile.display()
    ));
    remove_path(profile);
    let air = profile.join("airootfs");
    fs::create_dir_all(&air)?;
    let execs = build_overlay(cfg, &air)?;
    image_overlay(cfg, &air)?;
    for e in &execs {
        let path = air.join(e.trim_start_matches('/'));
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755))?;
    }
    let pkgs = C::image_packages(cfg);
    write_file(&profile.join("packages.txt"), &(pkgs.join("\n") + "\n"))?;
    log(&format!("{} Pakete, Kernel {}", pkgs.len(), C::kernel(cfg)));
    write_file(&profile.join("pacman.conf"), &pacman_conf(cfg))?;
    write_file_mode(&profile.join("setup.sh"), &image_setup_script(cfg), 0o600)?;
    if cfg.ai.ollama && !cfg.ai.models.is_empty() {
        log(&format!("KI-Modelle: {}", cfg.ai.models.join(", ")));
    }
    let script = if C::is_phone(cfg) {
        log(&format!(
            "CMF Phone 1: Profil {} aus cmf-phone1-arch, Oberfläche {}",
            C::phone_profile(cfg),
            C::desktop_info(cfg).label
        ));
        phone_build_script(cfg)
    } else {
        image_build_script(cfg)
    };
    write_file_mode(&pth.script, &script, 0o755)?;
    write_file(
        &pth.base.join("project.json"),
        &serde_json::to_string_pretty(cfg).unwrap(),
    )?;
    log("Profil fertig");
    Ok(pth)
}

fn copy_dir_all(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let dest_path = dst.join(entry.file_name());
        if ty.is_symlink() {
            let target = fs::read_link(entry.path())?;
            std::os::unix::fs::symlink(target, dest_path)?;
        } else if ty.is_dir() {
            copy_dir_all(&entry.path(), &dest_path)?;
        } else {
            fs::copy(entry.path(), &dest_path)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    fn releng_dir() -> PathBuf {
        env::var("DISTRO_BUILDER_RELENG")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from(RELENG))
    }

    fn make_cfg(tmp: &Path) -> Config {
        let mut cfg = C::default_config();
        cfg.general.name = "Test OS".into();
        cfg.general.id = "testos".into();
        cfg.general.hostname = "testos".into();
        cfg.build.project_dir = tmp.to_string_lossy().into_owned();
        cfg
    }

    #[test]
    fn repo_order() {
        let mut cfg = C::default_config();
        cfg.repos.multilib = true;
        cfg.repos.custom = vec![
            crate::config::CustomRepo {
                name: "vorne".into(),
                server: "https://a/$arch".into(),
                siglevel: "Optional TrustAll".into(),
                first: true,
            },
            crate::config::CustomRepo {
                name: "hinten".into(),
                server: "https://b/$arch".into(),
                siglevel: "Never".into(),
                first: false,
            },
        ];
        let text = pacman_conf(&cfg);
        let order: Vec<usize> = ["vorne", "core", "extra", "multilib", "hinten"]
            .iter()
            .map(|r| text.find(&format!("[{r}]")).unwrap())
            .collect();
        let mut sorted = order.clone();
        sorted.sort();
        assert_eq!(order, sorted);
        assert!(!text.contains("[core-testing]"));
    }

    fn check_bash(path: &Path) {
        let out = std::process::Command::new("bash")
            .arg("-n")
            .arg(path)
            .output()
            .expect("bash");
        assert!(
            out.status.success(),
            "{}: {}",
            path.display(),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    fn mirror_in_pacman_conf() {
        let mut cfg = C::default_config();
        cfg.general.id = "meinos".into();
        cfg.mirror_server.enabled = true;
        cfg.mirror_server.url = "http://192.168.1.10:8080/".into();
        cfg.mirror_server.own_repo = true;
        let text = pacman_conf(&cfg);
        let core = text.find("[core]").unwrap();
        let own = text.find("[meinos]").unwrap();
        assert!(own < core, "eigenes Repo vor den offiziellen");
        let block = &text[core..text[core..].find("\n\n").map(|i| core + i).unwrap()];
        assert_eq!(
            block,
            "[core]\nServer = http://192.168.1.10:8080/$repo/os/$arch\nInclude = /etc/pacman.d/mirrorlist"
        );
        cfg.mirror_server.fallback = false;
        assert!(!pacman_conf(&cfg).contains("Include = /etc/pacman.d/mirrorlist"));
        cfg.mirror_server.enabled = false;
        assert!(!pacman_conf(&cfg).contains("192.168.1.10"));
    }

    #[test]
    fn arm_repos() {
        let mut cfg = C::default_config();
        cfg.build.arch = "rpi".into();
        cfg.repos.multilib = true;
        cfg.repos.core_testing = true;
        let text = pacman_conf(&cfg);
        assert!(text.contains("Architecture = aarch64"));
        assert!(text.contains("[alarm]"));
        assert!(!text.contains("[multilib]"));
        assert!(!text.contains("[core-testing]"));
    }

    #[test]
    fn distrobox_ini_content() {
        let mut cfg = C::default_config();
        cfg.distrobox.enabled = true;
        cfg.distrobox.boxes = vec![crate::config::DistroboxBox {
            name: "ubuntu".into(),
            image: "docker.io/library/ubuntu:24.04".into(),
            packages: "git, curl".into(),
            export: "code".into(),
        }];
        let ini = distrobox_ini(&cfg);
        assert!(ini.contains("[ubuntu]"));
        assert!(ini.contains("additional_packages=\"git curl\""));
        assert!(ini.contains("exported_apps=\"code\""));
    }

    #[test]
    fn live_setup_template() {
        let mut cfg = C::default_config();
        cfg.live.username = "gast".into();
        cfg.live.password_hash = crate::passwd::sha512_crypt("geheim", "salz", None);
        cfg.live.sudo = "password".into();
        let script = live_setup_script(&cfg);
        assert!(!script.contains("@@"), "unersetzter Platzhalter");
        assert!(script.contains("U='gast'"));
        assert!(script.contains(&format!("HASH='{}'", cfg.live.password_hash)));
        assert!(!script.contains("geheim"), "Klartext-Passwort im Skript");
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("live-setup");
        fs::write(&path, &script).unwrap();
        check_bash(&path);
    }

    #[test]
    fn boot_param_only_on_live_entries() {
        let tmp = tempfile::tempdir().unwrap();
        let prof = tmp.path();
        write_file(
            &prof.join("efiboot/loader/entries/01-archiso-linux.conf"),
            "title x\nlinux /a\noptions archisobasedir=arch archisosearchfilename=x\n",
        )
        .unwrap();
        write_file(
            &prof.join("efiboot/loader/entries/03-memtest.conf"),
            "title memtest\nefi /memtest.efi\n",
        )
        .unwrap();
        write_file(
            &prof.join("syslinux/archiso_pxe-linux.cfg"),
            "APPEND archisobasedir=arch ip=dhcp\n",
        )
        .unwrap();
        add_boot_param(prof, "copytoram").unwrap();
        add_boot_param(prof, "copytoram").unwrap();
        let entry =
            fs::read_to_string(prof.join("efiboot/loader/entries/01-archiso-linux.conf")).unwrap();
        assert_eq!(entry.matches("copytoram").count(), 1);
        assert!(
            !fs::read_to_string(prof.join("efiboot/loader/entries/03-memtest.conf"))
                .unwrap()
                .contains("copytoram")
        );
        assert!(
            !fs::read_to_string(prof.join("syslinux/archiso_pxe-linux.cfg"))
                .unwrap()
                .contains("copytoram")
        );
    }

    /// ARM-Images brauchen keine releng-Vorlage – läuft in jedem `cargo test`.
    #[test]
    fn image_platforms() {
        for plat in ["aarch64", "rpi"] {
            let tmp = tempfile::tempdir().unwrap();
            let mut cfg = make_cfg(tmp.path());
            cfg.build.arch = plat.into();
            cfg.packages.kernel = C::kernel(&cfg);
            cfg.image.autologin = true;
            cfg.flatpak.enabled = true;
            cfg.flatpak.apps = vec!["org.mozilla.firefox".into()];
            cfg.distrobox.enabled = true;
            cfg.distrobox.boxes = vec![crate::config::DistroboxBox {
                name: "debian".into(),
                image: "debian:12".into(),
                ..Default::default()
            }];
            let pth = generate(&cfg, |_| {}, Path::new("/nonexistent"), None).unwrap();
            let prof = &pth.profile;
            let air = prof.join("airootfs");
            check_bash(&pth.script);
            check_bash(&prof.join("setup.sh"));
            let script = fs::read_to_string(&pth.script).unwrap();
            assert!(script.contains(C::alarm_tarball(plat)));
            assert!(script.contains(if plat == "rpi" {
                "label: dos"
            } else {
                "label: gpt"
            }));
            assert!(script.contains("--arch=aarch64"));
            assert!(
                !script.contains("@@"),
                "unersetzter Platzhalter in build.sh"
            );
            let setup = fs::read_to_string(prof.join("setup.sh")).unwrap();
            assert!(setup.contains("\"testos-growfs.service\""));
            assert!(setup.contains("\"testos-flatpak-setup.service\""));
            assert!(!setup.contains("@@"), "unersetzter Platzhalter in setup.sh");
            let pkgs = fs::read_to_string(prof.join("packages.txt")).unwrap();
            assert!(pkgs.split_whitespace().any(|p| p == C::kernel(&cfg)));
            for rel in [
                "etc/sddm.conf.d/autologin.conf",
                "etc/hostname",
                "etc/testos/distrobox.ini",
                "etc/systemd/user/default.target.wants/testos-distrobox.service",
            ] {
                assert!(fs::symlink_metadata(air.join(rel)).is_ok(), "{plat}: {rel}");
            }
            for exe in [
                "testos-growfs",
                "testos-flatpak-setup",
                "testos-apply-branding",
            ] {
                let path = air.join("usr/local/bin").join(exe);
                check_bash(&path);
                let mode = fs::metadata(&path).unwrap().permissions().mode();
                assert!(mode & 0o111 != 0, "{exe} nicht ausführbar");
            }
            assert!(!air.join("etc/distro-installer.json").exists());
        }
    }

    #[test]
    #[ignore = "requires archiso releng template; run with --include-ignored on Arch Linux"]
    fn live_only_iso() {
        if !releng_dir().is_dir() {
            eprintln!("skipping: no releng at {}", releng_dir().display());
            return;
        }
        let tmp = tempfile::tempdir().unwrap();
        let mut cfg = make_cfg(tmp.path());
        cfg.installer.enabled = false;
        cfg.live.username = "gast".into();
        cfg.live.password_hash = crate::passwd::hash_password("geheim");
        cfg.live.sudo = "password".into();
        cfg.live.autologin = false;
        cfg.live.copytoram = true;
        cfg.flatpak.enabled = true;
        cfg.flatpak.apps = vec!["org.mozilla.firefox".into()];
        let pth = generate(&cfg, |_| {}, &releng_dir(), None).unwrap();
        let prof = &pth.profile;
        let air = prof.join("airootfs");
        // Flatpaks laufen im reinen Live-System: Hook fürs SquashFS + aktivierter Dienst
        let hook =
            fs::read_to_string(air.join("etc/pacman.d/hooks/zz-testos-flatpak-live.hook")).unwrap();
        assert!(hook.starts_with("# remove from airootfs!"));
        assert!(fs::symlink_metadata(
            air.join("etc/systemd/system/multi-user.target.wants/testos-flatpak-setup.service")
        )
        .is_ok());
        let unit = fs::read_to_string(air.join("etc/systemd/system/testos-flatpak-setup.service"))
            .unwrap();
        assert!(!unit.contains("archisobasedir"), "{unit}");
        assert!(!air.join("etc/distro-installer.json").exists());
        assert!(!air.join("usr/local/bin/distro-installer").exists());
        assert!(!air.join("etc/sddm.conf.d/autologin.conf").exists());
        assert!(!air
            .join("etc/systemd/system/getty@tty1.service.d/autologin.conf")
            .exists());
        let setup = fs::read_to_string(air.join("usr/local/bin/live-setup")).unwrap();
        assert!(setup.contains("U='gast'") && setup.contains("SUDO='password'"));
        let efi =
            fs::read_to_string(prof.join("efiboot/loader/entries/01-archiso-linux.conf")).unwrap();
        assert!(efi.contains("copytoram"));
        let def = fs::read_to_string(prof.join("profiledef.sh")).unwrap();
        assert!(def.contains("/usr/local/bin/live-setup"));
    }

    #[test]
    #[ignore = "requires archiso releng template; run with --include-ignored on Arch Linux"]
    fn flatpak_and_distrobox_iso() {
        if !releng_dir().is_dir() {
            eprintln!("skipping: no releng at {}", releng_dir().display());
            return;
        }
        let tmp = tempfile::tempdir().unwrap();
        let mut cfg = make_cfg(tmp.path());
        cfg.flatpak.enabled = true;
        cfg.flatpak.apps = vec!["org.gimp.GIMP".into()];
        cfg.distrobox.enabled = true;
        cfg.distrobox.boxes = vec![crate::config::DistroboxBox {
            name: "fedora".into(),
            image: "registry.fedoraproject.org/fedora-toolbox:42".into(),
            ..Default::default()
        }];
        let bins = locate_installer_binaries();
        let pth = generate(&cfg, |_| {}, &releng_dir(), bins.as_ref()).unwrap();
        let air = pth.profile.join("airootfs");
        let conf: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(air.join("etc/distro-installer.json")).unwrap(),
        )
        .unwrap();
        let has = |key: &str, val: &str| {
            conf[key]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v.as_str() == Some(val))
        };
        assert!(has("services", "testos-flatpak-setup.service"));
        assert!(has("data_paths", "/var/lib/testos/flatpak.tar"));
        assert!(has("packages", "distrobox"));
        assert!(fs::read_to_string(&pth.script)
            .unwrap()
            .contains("var/lib/testos/flatpak.tar"));
        check_bash(&pth.script);
        assert!(air.join("var/lib/testos").is_dir());
        let overlay = air.join("usr/share/testos/overlay");
        for rel in [
            "etc/testos/distrobox.ini",
            "etc/systemd/system/testos-flatpak-setup.service",
            "etc/systemd/user/default.target.wants/testos-distrobox.service",
        ] {
            assert!(fs::symlink_metadata(overlay.join(rel)).is_ok(), "{rel}");
        }
    }

    #[test]
    #[ignore = "requires archiso releng template; run with --include-ignored on Arch Linux"]
    fn all_desktops() {
        if !releng_dir().is_dir() {
            eprintln!("skipping: no releng at {}", releng_dir().display());
            return;
        }
        for (key, _) in C::desktops() {
            let tmp = tempfile::tempdir().unwrap();
            let mut cfg = make_cfg(tmp.path());
            cfg.packages.desktop = key.to_string();
            let bins = locate_installer_binaries();
            let pth = generate(&cfg, |_| {}, &releng_dir(), bins.as_ref()).unwrap();
            let air = pth.profile.join("airootfs");
            assert!(air.join("usr/share/testos/os-release").is_file());
            // Live-Benutzer gibt es immer, auch ohne Desktop
            assert!(air.join("usr/local/bin/live-setup").is_file());
            let getty = fs::read_to_string(
                air.join("etc/systemd/system/getty@tty1.service.d/autologin.conf"),
            )
            .unwrap();
            assert!(getty.contains("--autologin live"), "{getty}");
            let has_installer = key != "none";
            assert_eq!(
                air.join("etc/distro-installer.json").is_file(),
                has_installer
            );
        }
    }

    #[test]
    fn phone_platform() {
        for (desktop, profile) in [
            ("nothing", "phone"),
            ("phosh", "phone"),
            ("gnome", "desktop"),
            ("none", "server"),
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let mut cfg = make_cfg(tmp.path());
            cfg.build.arch = C::PHONE.into();
            cfg.packages.kernel = C::kernel(&cfg);
            cfg.packages.desktop = desktop.into();
            cfg.packages.nothing_src = String::new();
            cfg.image.username = C::PHONE_USER.into();
            cfg.image.password = "geheim$1".into();
            cfg.image.size_gb = 10;
            let (errors, _) = C::validate(&cfg);
            assert!(errors.is_empty(), "{desktop}: {errors:?}");
            let pth = generate(&cfg, |_| {}, Path::new("/nonexistent"), None).unwrap();
            let prof = &pth.profile;
            check_bash(&pth.script);
            check_bash(&prof.join("setup.sh"));
            let script = fs::read_to_string(&pth.script).unwrap();
            assert!(
                !script.contains("@@"),
                "unersetzter Platzhalter in build.sh"
            );
            assert!(script.contains(&format!("PHONE_PROFILE={profile}\n")));
            assert!(script.contains(C::PHONE_REPO_URL));
            assert!(script.contains("scripts/build-rootfs.sh"));
            assert!(script.contains("export SUDO_PASS=\"geheim\\$1\""));
            assert_eq!(script.contains("export PHOSH=1"), desktop != "nothing");
            assert_eq!(script.contains("setup-desktop.sh"), desktop == "gnome");
            let setup = fs::read_to_string(prof.join("setup.sh")).unwrap();
            assert!(setup.contains("PLATFORM=\"cmf-phone1\""));
            assert!(setup.contains("USERNAME=\"alarm\""));
            assert!(setup.contains("EXPIRE=0"));
            assert!(!setup.contains("testos-growfs"));
            assert!(!setup.contains("@@"), "unersetzter Platzhalter in setup.sh");
            let pkgs = fs::read_to_string(prof.join("packages.txt")).unwrap();
            for p in [
                "linux-aarch64",
                "linux-firmware",
                "grub",
                C::NOTHING_PKG,
                "sddm",
            ] {
                assert!(
                    !pkgs.lines().any(|l| l == p),
                    "{desktop}: {p} im Telefon-Image"
                );
            }
            let conf = fs::read_to_string(prof.join("pacman.conf")).unwrap();
            assert!(conf.contains("DisableSandbox"));
            assert!(conf.contains("Architecture = aarch64"));
            assert!(prof
                .join("airootfs/etc/systemd/system/testos-pacman-init.service")
                .is_file());
            assert!(!prof.join("airootfs/usr/local/bin/testos-growfs").exists());
        }
    }

    #[test]
    fn phone_rejects_pc_desktop() {
        let tmp = tempfile::tempdir().unwrap();
        let mut cfg = make_cfg(tmp.path());
        cfg.build.arch = C::PHONE.into();
        cfg.packages.desktop = "kde".into();
        let (errors, _) = C::validate(&cfg);
        assert!(
            errors.iter().any(|e| e.contains("CMF Phone 1")),
            "{errors:?}"
        );
    }

    #[test]
    fn nothing_arm_image() {
        let tmp = tempfile::tempdir().unwrap();
        let mut cfg = make_cfg(tmp.path());
        cfg.build.arch = "aarch64".into();
        cfg.packages.kernel = C::kernel(&cfg);
        cfg.packages.desktop = "nothing".into();
        cfg.image.autologin = true;
        let pth = generate(&cfg, |_| {}, Path::new("/nonexistent"), None).unwrap();
        let prof = &pth.profile;
        check_bash(&pth.script);
        check_bash(&prof.join("setup.sh"));
        let script = fs::read_to_string(&pth.script).unwrap();
        assert!(script.contains(C::NOTHING_REPO_URL));
        assert!(script.contains("$MNT/root/nothing-de-src"));
        let pkgs = fs::read_to_string(prof.join("packages.txt")).unwrap();
        assert!(!pkgs.lines().any(|l| l == C::NOTHING_PKG));
        assert!(pkgs.lines().any(|l| l == "wlroots0.20"));
        let auto =
            fs::read_to_string(prof.join("airootfs/etc/sddm.conf.d/autologin.conf")).unwrap();
        assert!(auto.contains("Session=nothing"));
    }

    #[test]
    #[ignore = "requires archiso releng template; run with --include-ignored on Arch Linux"]
    fn nothing_iso() {
        if !releng_dir().is_dir() {
            eprintln!("skipping: no releng at {}", releng_dir().display());
            return;
        }
        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().join("Nothing_Wayland");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("PKGBUILD"), "pkgname=nothing-de\n").unwrap();
        let mut cfg = make_cfg(tmp.path());
        cfg.packages.desktop = "nothing".into();
        cfg.packages.nothing_src = src.to_string_lossy().into_owned();
        let bins = locate_installer_binaries();
        let pth = generate(&cfg, |_| {}, &releng_dir(), bins.as_ref()).unwrap();
        check_bash(&pth.script);
        let script = fs::read_to_string(&pth.script).unwrap();
        assert!(script.contains("makepkg -f"));
        assert!(script.contains("repo-add -q"));
        assert!(script.contains(&src.to_string_lossy().into_owned()));
        // Das lokale Repo kennt nur mkarchiso, nicht das Live-System
        let build_conf = fs::read_to_string(pth.profile.join("pacman.conf")).unwrap();
        let live_conf = fs::read_to_string(pth.profile.join("airootfs/etc/pacman.conf")).unwrap();
        assert!(build_conf.contains("[testos-local]"));
        let local = build_conf.find("[testos-local]").unwrap();
        assert!(local < build_conf.find("[core]").unwrap());
        assert!(build_conf[..local].contains("[options]"));
        assert!(!live_conf.contains("testos-local"));
        let pkgs = fs::read_to_string(pth.profile.join("packages.x86_64")).unwrap();
        assert!(pkgs.lines().any(|l| l == C::NOTHING_PKG));
        if bins.is_some() {
            let json =
                fs::read_to_string(pth.profile.join("airootfs/etc/distro-installer.json")).unwrap();
            assert!(json.contains("\"allow_online\": false"));
        }
    }
}
