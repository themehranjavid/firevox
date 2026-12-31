#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const APP_NAME: &str = "FirefoxVPNBridge";

struct BridgeApp {
    config_path: Option<PathBuf>,
    tunnel_name: String,
    status: String,
    log: String,
    wireguard_path: String,
    full_tunnel_valid: bool,
}

impl Default for BridgeApp {
    fn default() -> Self {
        Self {
            config_path: None,
            tunnel_name: "FirefoxBridge".to_string(),
            status: "Not configured".to_string(),
            log: "Import a WireGuard .conf file to begin.".to_string(),
            wireguard_path: r"C:\Program Files\WireGuard\wireguard.exe".to_string(),
            full_tunnel_valid: false,
        }
    }
}

impl BridgeApp {
    fn add_log(&mut self, s: impl AsRef<str>) {
        self.log = format!("{}\n{}", self.log, s.as_ref());
    }

    fn import_config(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("WireGuard configuration", &["conf"])
            .pick_file()
        {
            match fs::read_to_string(&path) {
                Ok(contents) => {
                    let validation = validate_full_tunnel(&contents);
                    self.full_tunnel_valid = validation.is_ok();
                    self.config_path = Some(path.clone());
                    self.status = if self.full_tunnel_valid {
                        "Configuration imported".into()
                    } else {
                        "Configuration needs full-tunnel routes".into()
                    };
                    self.add_log(format!("Imported: {}", path.display()));
                    if let Err(e) = validation {
                        self.add_log(e);
                    } else {
                        self.add_log("Full-tunnel AllowedIPs detected.");
                    }
                }
                Err(e) => self.add_log(format!("Could not read config: {e}")),
            }
        }
    }

    fn connect(&mut self) {
        if !is_admin() {
            self.add_log("Administrator privileges are required. Close the app and use Run as administrator.");
            return;
        }
        let Some(source) = self.config_path.clone() else {
            self.add_log("Import a .conf file first.");
            return;
        };
        if !self.full_tunnel_valid {
            self.add_log("Refusing to connect: AllowedIPs must include 0.0.0.0/0 or ::/0.");
            return;
        }
        if !Path::new(&self.wireguard_path).exists() {
            self.add_log("WireGuard for Windows was not found at the configured path.");
            return;
        }
        let safe_name = sanitize_name(&self.tunnel_name);
        if safe_name.is_empty() {
            self.add_log("Tunnel name is invalid.");
            return;
        }

        let target_dir = match secure_config_dir() {
            Ok(p) => p,
            Err(e) => {
                self.add_log(format!("Could not prepare protected config folder: {e}"));
                return;
            }
        };
        let target = target_dir.join(format!("{safe_name}.conf"));
        if let Err(e) = fs::copy(&source, &target) {
            self.add_log(format!("Could not copy config: {e}"));
            return;
        }

        match Command::new(&self.wireguard_path)
            .arg("/installtunnelservice")
            .arg(&target)
            .output()
        {
            Ok(out) if out.status.success() => {
                self.status = "Connecting / tunnel service installed".into();
                self.add_log("WireGuard tunnel service installation requested.");
                self.add_log("Check handshake and external IP before relying on the tunnel.");
            }
            Ok(out) => self.add_log(format!(
                "WireGuard returned an error: {}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            )),
            Err(e) => self.add_log(format!("Failed to launch WireGuard: {e}")),
        }
    }

    fn disconnect(&mut self) {
        if !is_admin() {
            self.add_log("Administrator privileges are required. Close the app and use Run as administrator.");
            return;
        }
        let safe_name = sanitize_name(&self.tunnel_name);
        match Command::new(&self.wireguard_path)
            .arg("/uninstalltunnelservice")
            .arg(&safe_name)
            .output()
        {
            Ok(out) if out.status.success() => {
                self.status = "Disconnected".into();
                self.add_log("WireGuard tunnel service removal requested.");
            }
            Ok(out) => self.add_log(format!(
                "Disconnect returned an error: {}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            )),
            Err(e) => self.add_log(format!("Failed to launch WireGuard: {e}")),
        }
    }

    fn check_status(&mut self) {
        let service = format!("WireGuardTunnel${}", sanitize_name(&self.tunnel_name));
        match Command::new("sc.exe").args(["query", &service]).output() {
            Ok(out) => {
                let s = String::from_utf8_lossy(&out.stdout).to_string();
                if s.contains("RUNNING") {
                    self.status = "Connected service (verify handshake)".into();
                } else if s.contains("STOPPED") || s.contains("1060") {
                    self.status = "Disconnected".into();
                } else {
                    self.status = "Service status unknown".into();
                }
                self.add_log(s);
            }
            Err(e) => self.add_log(format!("Status check failed: {e}")),
        }
    }
}

impl eframe::App for BridgeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Firefox VPN Bridge");
            ui.label("WireGuard full-tunnel manager | Windows 10/11 | v1.0.0");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Status:");
                ui.strong(&self.status);
            });

            ui.horizontal(|ui| {
                ui.label("Tunnel name");
                ui.text_edit_singleline(&mut self.tunnel_name);
            });
            ui.horizontal(|ui| {
                ui.label("WireGuard executable");
                ui.text_edit_singleline(&mut self.wireguard_path);
            });

            ui.horizontal(|ui| {
                if ui.button("Import .conf").clicked() {
                    self.import_config();
                }
                if ui.button("Connect").clicked() {
                    self.connect();
                }
                if ui.button("Disconnect").clicked() {
                    self.disconnect();
                }
                if ui.button("Refresh status").clicked() {
                    self.check_status();
                }
            });

            if let Some(p) = &self.config_path {
                ui.label(format!("Config: {}", p.display()));
            } else {
                ui.label("No configuration imported.");
            }

            if self.full_tunnel_valid {
                ui.colored_label(egui::Color32::LIGHT_GREEN, "Full-tunnel routes detected");
            } else {
                ui.colored_label(egui::Color32::YELLOW, "Full-tunnel configuration not verified");
            }

            ui.separator();
            ui.label("Activity log");
            egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                ui.monospace(&self.log);
            });

            ui.separator();
            ui.small("Security: use a trusted WireGuard provider. Never share your .conf/private key.");
            ui.small("Full-tunnel routing is provided by WireGuard for Windows. This app does not extract Firefox VPN and does not independently implement a firewall kill switch.");
        });
    }
}

fn validate_full_tunnel(conf: &str) -> Result<(), String> {
    if !conf.lines().any(|l| l.trim().eq_ignore_ascii_case("[Interface]")) {
        return Err("Missing [Interface] section.".into());
    }
    if !conf.lines().any(|l| l.trim().eq_ignore_ascii_case("[Peer]")) {
        return Err("Missing [Peer] section.".into());
    }
    let allowed: Vec<String> = conf.lines()
        .filter_map(|line| {
            let line = line.trim();
            let (k, v) = line.split_once('=')?;
            if k.trim().eq_ignore_ascii_case("AllowedIPs") {
                Some(v.trim().to_string())
            } else {
                None
            }
        })
        .collect();
    let joined = allowed.join(",");
    if joined.split(',').map(str::trim).any(|v| v == "0.0.0.0/0" || v == "::/0") {
        Ok(())
    } else {
        Err("For full-system IPv4/IPv6 routing, the peer AllowedIPs must include 0.0.0.0/0 and/or ::/0. Ask your VPN provider for a full-tunnel config.".into())
    }
}

fn sanitize_name(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').take(32).collect()
}

fn is_admin() -> bool {
    #[cfg(windows)]
    {
        Command::new("net").arg("session").output().map(|o| o.status.success()).unwrap_or(false)
    }
    #[cfg(not(windows))]
    { false }
}

fn secure_config_dir() -> std::io::Result<PathBuf> {
    let base = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into());
    let dir = PathBuf::from(base).join(APP_NAME).join("Tunnels");
    fs::create_dir_all(&dir)?;
    // Tighten inherited ACLs: only SYSTEM and local Administrators retain full access.
    let _ = Command::new("icacls.exe")
        .arg(&dir)
        .args(["/inheritance:r", "/grant:r", "*S-1-5-18:(OI)(CI)F", "*S-1-5-32-544:(OI)(CI)F"])
        .output();
    Ok(dir)
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([720.0, 520.0])
            .with_min_inner_size([620.0, 440.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Firefox VPN Bridge",
        options,
        Box::new(|_cc| Ok(Box::new(BridgeApp::default()))),
    )
}
