use eframe::egui;
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};

#[derive(PartialEq)]
enum Screen {
    Login,
    Desktop,
}

#[derive(PartialEq, Clone)]
enum AppType {
    Terminal,
    SystemInfo,
    Settings,
    About,
}

struct Window {
    id: usize,
    title: String,
    app_type: AppType,
    open: bool,
    cpu_history: Vec<f32>,
    mem_history: Vec<f32>,
}

struct VolterOS {
    screen: Screen,
    username: String,
    password: String,
    login_error: String,
    show_start_menu: bool,
    windows: Vec<Window>,
    next_window_id: usize,
    sys: System,
    clock: String,
    cpu_usage: f32,
    mem_percent: f64,
}

impl VolterOS {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());

        let mut sys = System::new_with_specifics(
            RefreshKind::new()
                .with_memory(MemoryRefreshKind::everything())
                .with_cpu(CpuRefreshKind::everything()),
        );
        sys.refresh_cpu();
        sys.refresh_memory();

        Self {
            screen: Screen::Login,
            username: String::new(),
            password: String::new(),
            login_error: String::new(),
            show_start_menu: false,
            windows: Vec::new(),
            next_window_id: 1,
            sys,
            clock: String::new(),
            cpu_usage: 0.0,
            mem_percent: 0.0,
        }
    }

    fn refresh_system(&mut self) {
        self.sys.refresh_cpu();
        self.sys.refresh_memory();
        self.cpu_usage = self.sys.global_cpu_info().cpu_usage();
        let total = self.sys.total_memory();
        let used = total.saturating_sub(self.sys.available_memory());
        self.mem_percent = if total > 0 {
            (used as f64 / total as f64) * 100.0
        } else {
            0.0
        };
        let now = chrono::Local::now();
        self.clock = now.format("%H:%M:%S").to_string();
    }

    fn open_app(&mut self, app_type: AppType) {
        let title = match &app_type {
            AppType::Terminal => "Volter Terminal",
            AppType::SystemInfo => "Volter System Monitor",
            AppType::Settings => "Settings",
            AppType::About => "About VolterOS",
        };
        let mut history = vec![0.0; 60];
        history.push(self.cpu_usage);
        self.windows.push(Window {
            id: self.next_window_id,
            title: title.to_string(),
            app_type,
            open: true,
            cpu_history: history,
            mem_history: vec![self.mem_percent as f32],
        });
        self.next_window_id += 1;
        self.show_start_menu = false;
    }

    fn close_window(&mut self, id: usize) {
        if let Some(w) = self.windows.iter_mut().find(|w| w.id == id) {
            w.open = false;
        }
        self.windows.retain(|w| w.open);
    }

    fn draw_login(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(egui::Color32::from_rgb(15, 15, 25)))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(80.0);

                    ui.heading(
                        egui::RichText::new("⬡")
                            .size(64.0)
                            .color(egui::Color32::from_rgb(0, 180, 255)),
                    );

                    ui.add_space(10.0);

                    ui.heading(
                        egui::RichText::new("VolterOS")
                            .size(42.0)
                            .color(egui::Color32::WHITE)
                            .strong(),
                    );

                    ui.label(
                        egui::RichText::new("v0.3.0 — Graphical Shell")
                            .size(14.0)
                            .color(egui::Color32::from_gray(120)),
                    );

                    ui.add_space(40.0);

                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("👤")
                                .size(20.0)
                                .color(egui::Color32::from_rgb(0, 180, 255)),
                        );
                        ui.add_sized(
                            [200.0, 30.0],
                            egui::TextEdit::singleline(&mut self.username)
                                .hint_text("username")
                                .desired_width(200.0),
                        );
                    });

                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("🔒")
                                .size(20.0)
                                .color(egui::Color32::from_rgb(0, 180, 255)),
                        );
                        ui.add_sized(
                            [200.0, 30.0],
                            egui::TextEdit::singleline(&mut self.password)
                                .password(true)
                                .hint_text("password")
                                .desired_width(200.0),
                        );
                    });

                    if !self.login_error.is_empty() {
                        ui.label(
                            egui::RichText::new(&self.login_error)
                                .color(egui::Color32::RED)
                                .size(12.0),
                        );
                    }

                    ui.add_space(12.0);

                    let btn = ui.add_sized(
                        [160.0, 36.0],
                        egui::Button::new(
                            egui::RichText::new("Войти")
                                .size(16.0)
                                .strong(),
                        )
                        .fill(egui::Color32::from_rgb(0, 120, 215))
                        .rounding(6.0),
                    );

                    if btn.clicked()
                        || ui.input(|i| i.key_pressed(egui::Key::Enter))
                    {
                        if !self.username.is_empty() {
                            self.screen = Screen::Desktop;
                            self.show_start_menu = false;
                        } else {
                            self.login_error = "Введите имя пользователя".to_string();
                        }
                    }

                    ui.add_space(30.0);

                    ui.label(
                        egui::RichText::new("Press Enter to login")
                            .size(11.0)
                            .color(egui::Color32::from_gray(80)),
                    );
                });
            });
    }

    fn draw_desktop(&mut self, ctx: &egui::Context) {
        self.refresh_system();

        egui::TopBottomPanel::bottom("taskbar")
            .exact_height(40.0)
            .frame(
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(20, 20, 30))
                    .inner_margin(egui::Margin::symmetric(4.0, 2.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let start_btn = ui.add_sized(
                        [80.0, 30.0],
                        egui::Button::new(
                            egui::RichText::new("⬡ Пуск")
                                .size(13.0)
                                .color(egui::Color32::WHITE),
                        )
                        .fill(if self.show_start_menu {
                            egui::Color32::from_rgb(0, 100, 180)
                        } else {
                            egui::Color32::from_rgb(0, 120, 215)
                        })
                        .rounding(4.0),
                    );

                    if start_btn.clicked() {
                        self.show_start_menu = !self.show_start_menu;
                    }

                    ui.separator();

                    let mut to_close = Vec::new();
                    for window in &self.windows {
                        let btn = ui.add_sized(
                            [120.0, 28.0],
                            egui::Button::new(
                                egui::RichText::new(&window.title)
                                    .size(11.0)
                                    .color(egui::Color32::WHITE),
                            )
                            .fill(egui::Color32::from_rgb(40, 40, 55))
                            .rounding(3.0),
                        );
                        if btn.clicked() {
                            to_close.push(window.id);
                        }
                    }
                    for id in to_close {
                        self.close_window(id);
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(&self.clock)
                                .size(12.0)
                                .color(egui::Color32::from_gray(200)),
                        );
                        ui.label(
                            egui::RichText::new(format!("CPU: {:.0}% | RAM: {:.0}%", self.cpu_usage, self.mem_percent))
                                .size(11.0)
                                .color(egui::Color32::from_gray(150)),
                        );
                    });
                });
            });

        if self.show_start_menu {
            self.draw_start_menu(ctx);
        }

        self.draw_windows(ctx);
    }

    fn draw_start_menu(&mut self, ctx: &egui::Context) {
        egui::Area::new("start_menu".into())
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(4.0, ctx.available_rect().height() - 44.0 - 280.0))
            .show(ctx, |ui| {
                egui::Frame::window(&ui.style()).show(ui, |ui| {
                    ui.set_min_width(240.0);

                    ui.heading(
                        egui::RichText::new("⬡ VolterOS")
                            .size(18.0)
                            .color(egui::Color32::from_rgb(0, 180, 255)),
                    );
                    ui.separator();

                    ui.add_space(4.0);

                    let apps = [
                        ("📊", "System Monitor", AppType::SystemInfo),
                        ("💻", "Terminal", AppType::Terminal),
                        ("⚙️", "Settings", AppType::Settings),
                        ("ℹ️", "About VolterOS", AppType::About),
                    ];

                    for (icon, name, app_type) in &apps {
                        let btn = ui.add_sized(
                            [220.0, 32.0],
                            egui::Button::new(
                                egui::RichText::new(format!("{}  {}", icon, name))
                                    .size(13.0),
                            )
                            .fill(egui::Color32::TRANSPARENT)
                            .rounding(4.0),
                        );
                        if btn.clicked() {
                            self.open_app(app_type.clone());
                        }
                    }

                    ui.separator();

                    let logout_btn = ui.add_sized(
                        [220.0, 30.0],
                        egui::Button::new(
                            egui::RichText::new("🚪 Выйти")
                                .size(12.0)
                                .color(egui::Color32::RED),
                        )
                        .fill(egui::Color32::TRANSPARENT),
                    );

                    if logout_btn.clicked() {
                        self.screen = Screen::Login;
                        self.username.clear();
                        self.password.clear();
                        self.windows.clear();
                        self.show_start_menu = false;
                    }
                });
            });
    }

    fn draw_windows(&mut self, ctx: &egui::Context) {
        let open_windows: Vec<(usize, String, AppType)> = self
            .windows
            .iter()
            .filter(|w| w.open)
            .map(|w| (w.id, w.title.clone(), w.app_type.clone()))
            .collect();

        for (id, title, app_type) in open_windows {
            let mut open = true;
            let default_size = match &app_type {
                AppType::SystemInfo => egui::vec2(500.0, 400.0),
                AppType::Terminal => egui::vec2(600.0, 350.0),
                AppType::Settings => egui::vec2(400.0, 300.0),
                AppType::About => egui::vec2(350.0, 250.0),
            };

            egui::Window::new(&title)
                .open(&mut open)
                .default_size(default_size)
                .resizable(true)
                .collapsible(true)
                .show(ctx, |ui| {
                    match &app_type {
                        AppType::SystemInfo => self.draw_system_info(ui),
                        AppType::Terminal => self.draw_terminal(ui),
                        AppType::Settings => self.draw_settings(ui),
                        AppType::About => self.draw_about(ui),
                    }
                });

            if !open {
                self.close_window(id);
            }
        }
    }

    fn draw_system_info(&mut self, ui: &mut egui::Ui) {
        if let Some(win) = self.windows.iter_mut().find(|w| w.app_type == AppType::SystemInfo) {
            win.cpu_history.push(self.cpu_usage);
            if win.cpu_history.len() > 60 {
                win.cpu_history.remove(0);
            }
            win.mem_history.push(self.mem_percent as f32);
            if win.mem_history.len() > 60 {
                win.mem_history.remove(0);
            }
        }

        ui.heading("System Monitor");
        ui.separator();

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new(format!("CPU: {:.1}%", self.cpu_usage))
                        .size(14.0),
                );
                let cpu_data = self.windows
                    .iter()
                    .find(|w| w.app_type == AppType::SystemInfo)
                    .map(|w| &w.cpu_history)
                    .cloned()
                    .unwrap_or_default();
                self.draw_mini_graph(ui, &cpu_data, egui::Color32::from_rgb(0, 180, 255));
            });
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new(format!("RAM: {:.1}%", self.mem_percent))
                        .size(14.0),
                );
                let mem_data = self.windows
                    .iter()
                    .find(|w| w.app_type == AppType::SystemInfo)
                    .map(|w| &w.mem_history)
                    .cloned()
                    .unwrap_or_default();
                self.draw_mini_graph(ui, &mem_data, egui::Color32::from_rgb(0, 215, 100));
            });
        });

        ui.add_space(8.0);

        let total = self.sys.total_memory();
        let used = total.saturating_sub(self.sys.available_memory());
        ui.label(format!("Memory: {} / {}", format_bytes(used), format_bytes(total)));
        ui.label(format!("Processes: {}", self.sys.processes().len()));
        ui.label(format!("CPUs: {}", self.sys.cpus().len()));

        if let Some(cpu) = self.sys.cpus().first() {
            ui.label(format!("CPU: {} @ {:.2} GHz", cpu.brand(), cpu.frequency() as f64 / 1000.0));
        }
    }

    fn draw_mini_graph(&self, ui: &mut egui::Ui, data: &[f32], color: egui::Color32) {
        if data.is_empty() {
            return;
        }
        let (rect, _response) = ui.allocate_at_least(egui::vec2(200.0, 40.0), egui::Sense::hover());
        let painter = ui.painter_at(rect);
        let max_val = data.iter().cloned().fold(0.0f32, f32::max).max(1.0);
        let step = rect.width() / (data.len() as f32 - 1.0).max(1.0);

        for i in 0..data.len().saturating_sub(1) {
            let x1 = rect.left() + step * i as f32;
            let x2 = rect.left() + step * (i + 1) as f32;
            let y1 = rect.bottom() - (data[i] / max_val) * rect.height();
            let y2 = rect.bottom() - (data[i + 1] / max_val) * rect.height();
            painter.line_segment([egui::pos2(x1, y1), egui::pos2(x2, y2)], (1.5, color));
        }
    }

    fn draw_terminal(&self, ui: &mut egui::Ui) {
        ui.heading("Volter Terminal");
        ui.separator();

        egui::Frame::none()
            .fill(egui::Color32::BLACK)
            .inner_margin(8.0)
            .show(ui, |ui| {
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("VolterOS Terminal v0.3.0")
                        .color(egui::Color32::GREEN)
                        .family(egui::FontFamily::Monospace),
                );
                ui.label(
                    egui::RichText::new("Type 'help' for available commands")
                        .color(egui::Color32::from_gray(150))
                        .family(egui::FontFamily::Monospace),
                );
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(format!("{}@volteros:~$ ", self.username))
                        .color(egui::Color32::from_rgb(0, 180, 255))
                        .family(egui::FontFamily::Monospace),
                );
                ui.add_space(20.0);
            });
    }

    fn draw_settings(&self, ui: &mut egui::Ui) {
        ui.heading("Settings");
        ui.separator();
        ui.label("Display");
        ui.label("Network");
        ui.label("Users");
        ui.label("About");
        ui.add_space(8.0);
        ui.label(egui::RichText::new("Coming soon...").color(egui::Color32::from_gray(120)));
    }

    fn draw_about(&self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.heading(
                egui::RichText::new("⬡")
                    .size(48.0)
                    .color(egui::Color32::from_rgb(0, 180, 255)),
            );
            ui.heading("VolterOS");
            ui.label("Version 0.3.0");
            ui.add_space(8.0);
            ui.label("Graphical Shell");
            ui.label("Built with Rust + egui");
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("© 2026 VolterOS Project")
                    .color(egui::Color32::from_gray(120)),
            );
        });
    }
}

fn format_bytes(bytes: u64) -> String {
    if bytes == 0 {
        return "0 B".to_string();
    }
    let units = ["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut idx = 0;
    while size >= 1024.0 && idx < units.len() - 1 {
        size /= 1024.0;
        idx += 1;
    }
    format!("{:.1} {}", size, units[idx])
}

impl eframe::App for VolterOS {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        match self.screen {
            Screen::Login => self.draw_login(ctx),
            Screen::Desktop => self.draw_desktop(ctx),
        }
        ctx.request_repaint_after(std::time::Duration::from_secs(1));
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1024.0, 700.0])
            .with_title("VolterOS"),
        ..Default::default()
    };
    eframe::run_native(
        "VolterOS",
        options,
        Box::new(|cc| Box::new(VolterOS::new(cc))),
    )
}
