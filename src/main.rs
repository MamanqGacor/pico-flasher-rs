#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

const CREATE_NO_WINDOW: u32 = 0x08000000;

enum WorkerMsg {
    Log(String),
    DataLoaded(Vec<u8>),
    Busy(bool),
}

struct SerprogApp {
    ports: Vec<String>,
    selected_port: String,
    baudrate: String,
    chip_info: String,
    buffer: Vec<u8>,
    logs: Vec<String>,
    is_busy: bool,
    tx: Sender<WorkerMsg>,
    rx: Receiver<WorkerMsg>,
}

impl SerprogApp {
    fn new() -> Self {
        let (tx, rx) = channel();
        let ports = Self::scan_ports();
        let selected_port = ports.first().cloned().unwrap_or_else(|| "COM4".to_string());

        Self {
            ports,
            selected_port,
            baudrate: "115200".to_string(),
            chip_info: "Belum terdeteksi".to_string(),
            buffer: vec![0xFF; 256],
            logs: vec!["Siap. Pastikan flashrom.exe berada di folder yang sama.".to_string()],
            is_busy: false,
            tx,
            rx,
        }
    }

    fn scan_ports() -> Vec<String> {
        serialport::available_ports()
            .map(|p| p.into_iter().map(|info| info.port_name).collect())
            .unwrap_or_default()
    }

    fn resolve_flashrom_path() -> PathBuf {
        if let Ok(mut exe_path) = std::env::current_exe() {
            exe_path.pop();
            let candidate = exe_path.join("flashrom.exe");
            if candidate.exists() {
                return candidate;
            }
        }
        PathBuf::from("flashrom.exe")
    }

    fn run_flashrom(&mut self, args: Vec<String>, load_temp_file: Option<PathBuf>) {
        self.is_busy = true;
        let tx = self.tx.clone();
        let port = if self.selected_port.len() > 4 {
            format!(r"\\.\{}", self.selected_port)
        } else {
            self.selected_port.clone()
        };
        let baud = self.baudrate.clone();
        let flashrom_bin = Self::resolve_flashrom_path();

        thread::spawn(move || {
            let _ = tx.send(WorkerMsg::Log(format!(
                "> flashrom -p serprog:dev={}:{} {}",
                port,
                baud,
                args.join(" ")
            )));

            let mut full_args = vec![
                "-p".to_string(),
                format!("serprog:dev={}:{}", port, baud),
            ];
            full_args.extend(args);

            let result = Command::new(&flashrom_bin)
                .args(&full_args)
                .creation_flags(CREATE_NO_WINDOW)
                .output();

            match result {
                Ok(output) => {
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    for line in stdout.lines().chain(stderr.lines()) {
                        let trimmed = line.trim();
                        if !trimmed.is_empty() {
                            let _ = tx.send(WorkerMsg::Log(trimmed.to_string()));
                        }
                    }
                    if output.status.success() {
                        if let Some(path) = load_temp_file {
                            if let Ok(data) = fs::read(&path) {
                                let _ = tx.send(WorkerMsg::DataLoaded(data));
                            }
                        }
                    } else {
                        let _ = tx.send(WorkerMsg::Log(
                            "Proses selesai dengan kode error. Periksa koneksi kabel SPI.".to_string(),
                        ));
                    }
                }
                Err(e) => {
                    let _ = tx.send(WorkerMsg::Log(format!(
                        "Gagal menjalankan {:?}: {}",
                        flashrom_bin, e
                    )));
                }
            }
            let _ = tx.send(WorkerMsg::Busy(false));
        });
    }
}

impl eframe::App for SerprogApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                WorkerMsg::Log(line) => {
                    if line.contains("Found ") && line.contains("flash chip") {
                        self.chip_info = line.clone();
                    }
                    self.logs.push(line);
                }
                WorkerMsg::DataLoaded(data) => {
                    self.logs.push(format!(
                        "Buffer diperbarui: {} byte ({} KB).",
                        data.len(),
                        data.len() / 1024
                    ));
                    self.buffer = data;
                }
                WorkerMsg::Busy(state) => self.is_busy = state,
            }
        }

        if self.is_busy {
            ctx.request_repaint();
        }

        // Toolbar Atas
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("Port:");
                egui::ComboBox::from_id_salt("port_select")
                    .width(80.0)
                    .selected_text(&self.selected_port)
                    .show_ui(ui, |ui| {
                        for p in &self.ports {
                            ui.selectable_value(&mut self.selected_port, p.clone(), p);
                        }
                    });

                if ui.button("↻").on_hover_text("Refresh COM Port").clicked() {
                    self.ports = Self::scan_ports();
                    if !self.ports.contains(&self.selected_port) {
                        if let Some(first) = self.ports.first() {
                            self.selected_port = first.clone();
                        }
                    }
                }

                ui.separator();

                ui.add_enabled_ui(!self.is_busy, |ui| {
                    if ui.button("🔍 Detect").clicked() {
                        self.run_flashrom(vec![], None);
                    }
                    if ui.button("📖 Read").clicked() {
                        let temp = std::env::temp_dir().join("pico_serprog_read.bin");
                        self.run_flashrom(
                            vec!["-r".to_string(), temp.to_string_lossy().to_string()],
                            Some(temp),
                        );
                    }
                    if ui.button("✍ Write").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Firmware Binary", &["bin", "rom", "hex"])
                            .pick_file()
                        {
                            if let Ok(data) = fs::read(&path) {
                                self.buffer = data;
                            }
                            self.run_flashrom(
                                vec!["-w".to_string(), path.to_string_lossy().to_string()],
                                None,
                            );
                        }
                    }
                    if ui.button("✔ Verify").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Firmware Binary", &["bin", "rom", "hex"])
                            .pick_file()
                        {
                            self.run_flashrom(
                                vec!["-v".to_string(), path.to_string_lossy().to_string()],
                                None,
                            );
                        }
                    }
                    if ui.button("🗑 Erase").clicked() {
                        self.run_flashrom(vec!["-E".to_string()], None);
                    }

                    ui.separator();

                    if ui.button("📂 Open File").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Firmware Binary", &["bin", "rom"])
                            .pick_file()
                        {
                            if let Ok(data) = fs::read(&path) {
                                self.logs.push(format!("Membuka file: {:?}", path));
                                self.buffer = data;
                            }
                        }
                    }
                    if ui.button("💾 Save Buffer").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_file_name("backup_bios.bin")
                            .save_file()
                        {
                            if fs::write(&path, &self.buffer).is_ok() {
                                self.logs.push(format!("Buffer disimpan ke: {:?}", path));
                            }
                        }
                    }
                });

                if self.is_busy {
                    ui.spinner();
                    ui.label("Memproses...");
                }
            });
            ui.add_space(4.0);
        });

        // Panel Kiri: Info Chip & Programmer
        egui::SidePanel::left("chip_panel")
            .min_width(240.0)
            .max_width(280.0)
            .show(ctx, |ui| {
                ui.add_space(6.0);
                ui.heading("Info Perangkat");
                ui.separator();
                ui.label("Programmer : RP2040 Serprog");
                ui.label(format!("Port Aktif : {}", self.selected_port));
                ui.label(format!(
                    "Ukuran Buffer : {} Byte ({} KB)",
                    self.buffer.len(),
                    self.buffer.len() / 1024
                ));
                ui.add_space(10.0);
                ui.strong("Chip Terdeteksi:");
                ui.add_space(4.0);
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.monospace(&self.chip_info);
                });
            });

        // Panel Bawah: Log Konsol
        egui::TopBottomPanel::bottom("log_panel")
            .min_height(140.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.strong("Log Output");
                    if ui.small_button("Clear Log").clicked() {
                        self.logs.clear();
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for line in &self.logs {
                            ui.monospace(line);
                        }
                    });
            });

        // Panel Tengah: Hex Viewer
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.strong("Hex Viewer");
                ui.label("  |  Offset      00 01 02 03 04 05 06 07 08 09 0A 0B 0C 0D 0E 0F   ASCII");
            });
            ui.separator();

            let total_rows = (self.buffer.len() + 15) / 16;
            egui::ScrollArea::vertical().show_rows(ui, 18.0, total_rows, |ui, row_range| {
                for row in row_range {
                    let offset = row * 16;
                    let end = (offset + 16).min(self.buffer.len());
                    let slice = &self.buffer[offset..end];

                    let hex_part: String = slice.iter().map(|b| format!("{:02X} ", b)).collect();
                    let ascii_part: String = slice
                        .iter()
                        .map(|&b| {
                            if b.is_ascii_graphic() || b == b' ' {
                                b as char
                            } else {
                                '.'
                            }
                        })
                        .collect();

                    ui.monospace(format!("{:08X}    {:48}  {}", offset, hex_part, ascii_part));
                }
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1024.0, 680.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Pico Serprog Programmer (Rust)",
        options,
        Box::new(|_cc| Ok(Box::new(SerprogApp::new()))),
    )
}