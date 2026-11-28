use crate::ime::{InputMode, TextEncoding, TypingMethod};
use crate::system::{working_set_bytes, Config};
use eframe::egui;

const ACCENT: egui::Color32 = egui::Color32::from_rgb(233, 77, 84);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Basic,
    Hotkeys,
    VoiceAi,
    TextTools,
    System,
}

impl Page {
    const ALL: [Self; 5] = [
        Self::Basic,
        Self::Hotkeys,
        Self::VoiceAi,
        Self::TextTools,
        Self::System,
    ];

    fn title(self) -> &'static str {
        match self {
            Self::Basic => "Cơ bản",
            Self::Hotkeys => "Phím tắt",
            Self::VoiceAi => "Giọng nói & AI",
            Self::TextTools => "Công cụ văn bản",
            Self::System => "Hệ thống",
        }
    }

    fn subtitle(self) -> &'static str {
        match self {
            Self::Basic => "Thiết lập cách VietKey AI xử lý văn bản.",
            Self::Hotkeys => "Tùy chỉnh phím tắt và quy tắc gõ tắt.",
            Self::VoiceAi => "Cấu hình các tính năng giọng nói và trợ lý AI.",
            Self::TextTools => "Thử nhanh các thao tác văn bản cục bộ.",
            Self::System => "Cấu hình ứng dụng và thông tin tiến trình.",
        }
    }
}

struct VietKeyApp {
    config: Config,
    page: Page,
    notice: Option<(String, bool)>,
    text_input: String,
    text_output: String,
}

impl VietKeyApp {
    fn new(context: &egui::Context, config: Config, notice: Option<(String, bool)>) -> Self {
        context.set_visuals(egui::Visuals::dark());
        let mut style = (*context.style()).clone();
        style.spacing.item_spacing = egui::vec2(12.0, 10.0);
        style.spacing.button_padding = egui::vec2(12.0, 8.0);
        context.set_style(style);

        Self {
            config,
            page: Page::Basic,
            notice,
            text_input: String::new(),
            text_output: String::new(),
        }
    }

    fn save_config(&mut self) {
        match self.config.save_default() {
            Ok(()) => self.notice = Some(("Đã lưu cài đặt.".to_owned(), true)),
            Err(error) => self.notice = Some((format!("Không thể lưu cấu hình: {error}"), false)),
        }
    }

    fn render_basic(&mut self, ui: &mut egui::Ui) {
        card(ui, "Chế độ nhập", |ui| {
            ui.horizontal(|ui| {
                mode_button(
                    ui,
                    &mut self.config.input_mode,
                    InputMode::Vietnamese,
                    "V  Tiếng Việt",
                );
                mode_button(
                    ui,
                    &mut self.config.input_mode,
                    InputMode::English,
                    "E  English",
                );
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label("Kiểu gõ");
                egui::ComboBox::from_id_salt("typing-method")
                    .selected_text(typing_method_label(self.config.typing_method))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.config.typing_method,
                            TypingMethod::Telex,
                            "Telex",
                        );
                        ui.selectable_value(
                            &mut self.config.typing_method,
                            TypingMethod::Vni,
                            "VNI",
                        );
                    });
            });
            ui.horizontal(|ui| {
                ui.label("Bảng mã");
                egui::ComboBox::from_id_salt("text-encoding")
                    .selected_text(encoding_label(self.config.encoding))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.config.encoding,
                            TextEncoding::Unicode,
                            "Unicode dựng sẵn",
                        );
                        ui.selectable_value(
                            &mut self.config.encoding,
                            TextEncoding::Tcvn3,
                            "TCVN3 (ABC)",
                        );
                        ui.selectable_value(
                            &mut self.config.encoding,
                            TextEncoding::VniWindows,
                            "VNI Windows",
                        );
                    });
            });
        });

        card(ui, "Tùy chọn nhập", |ui| {
            ui.checkbox(
                &mut self.config.click_to_type,
                "Alt + click trái để gõ w / ư",
            );
            ui.add_enabled_ui(self.config.click_to_type, |ui| {
                ui.checkbox(&mut self.config.click_requires_alt, "Yêu cầu giữ phím Alt");
            });
            ui.checkbox(
                &mut self.config.smart_app_switching,
                "Tự động đổi chế độ theo ứng dụng",
            );
            ui.add_enabled_ui(self.config.smart_app_switching, |ui| {
                ui.checkbox(
                    &mut self.config.remember_mode_by_app,
                    "Nhớ chế độ riêng cho từng ứng dụng",
                );
            });
            ui.label(
                egui::RichText::new(
                    "Lưu ý: hook bàn phím và chuyển chế độ theo ứng dụng chưa được kết nối.",
                )
                .small()
                .color(egui::Color32::LIGHT_GRAY),
            );
        });
    }

    fn render_hotkeys(&mut self, ui: &mut egui::Ui) {
        card(ui, "Phím tắt toàn cục", |ui| {
            labeled_text(ui, "Chuyển V / E", &mut self.config.hotkeys.toggle_mode);
            labeled_text(
                ui,
                "Gõ bằng giọng nói",
                &mut self.config.hotkeys.speech_to_text,
            );
            ui.label(
                egui::RichText::new(
                    "Các phím tắt này hiện mới được lưu cấu hình, chưa đăng ký với Windows.",
                )
                .small()
                .color(egui::Color32::LIGHT_GRAY),
            );
        });
        card(ui, "Gõ tắt", |ui| {
            ui.label("Bảng gõ tắt tùy chỉnh sẽ có trong bản tiếp theo.");
            ui.add_enabled(false, egui::Button::new("Thêm mục gõ tắt"));
        });
    }

    fn render_voice_ai(&mut self, ui: &mut egui::Ui) {
        card(ui, "Trợ lý giọng nói", |ui| {
            ui.label("Thu âm, nhận diện giọng nói và khẩu lệnh Hi AI chưa được triển khai.");
            ui.label("Nhận diện khẩu lệnh Hi AI: chưa khả dụng");
            ui.label("Chọn microphone: chưa khả dụng");
        });
        card(ui, "Dịch vụ AI", |ui| {
            ui.label("Chưa có yêu cầu mạng hoặc API key nào được lưu.");
            ui.label(
                egui::RichText::new(
                    "Khi triển khai, khóa API cần được lưu trong Windows Credential Manager.",
                )
                .small()
                .color(egui::Color32::LIGHT_GRAY),
            );
        });
    }

    fn render_text_tools(&mut self, ui: &mut egui::Ui) {
        card(ui, "Thử thao tác văn bản", |ui| {
            ui.label("Nhập văn bản để chuyển đổi cục bộ:");
            ui.add(
                egui::TextEdit::multiline(&mut self.text_input)
                    .desired_rows(5)
                    .hint_text("Nhập tiếng Việt có dấu..."),
            );
            ui.horizontal_wrapped(|ui| {
                if ui.button("Bỏ dấu").clicked() {
                    self.text_output = crate::ime::remove_vietnamese_diacritics(&self.text_input);
                }
                if ui.button("CHỮ HOA").clicked() {
                    self.text_output = self.text_input.to_uppercase();
                }
                if ui.button("chữ thường").clicked() {
                    self.text_output = self.text_input.to_lowercase();
                }
                if ui.button("Viết Hoa").clicked() {
                    self.text_output = sentence_case(&self.text_input);
                }
            });
            ui.add(
                egui::TextEdit::multiline(&mut self.text_output)
                    .desired_rows(5)
                    .hint_text("Kết quả"),
            );
        });
        card(ui, "Tiện ích khác", |ui| {
            ui.label("Sửa chính tả bằng AI và dịch nhanh chưa được triển khai.");
        });
    }

    fn render_system(&mut self, ui: &mut egui::Ui) {
        card(ui, "Khởi động và cửa sổ", |ui| {
            ui.checkbox(
                &mut self.config.minimize_to_tray,
                "Thu nhỏ vào khay hệ thống",
            );
            if ui
                .checkbox(
                    &mut self.config.start_with_windows,
                    "Khởi động cùng Windows",
                )
                .changed()
            {
                match crate::system::set_startup_enabled(self.config.start_with_windows) {
                    Ok(()) => {
                        self.notice = Some(("Đã cập nhật khởi động cùng Windows.".to_owned(), true))
                    }
                    Err(error) => {
                        self.config.start_with_windows = !self.config.start_with_windows;
                        self.notice = Some((format!("Không thể cập nhật: {error}"), false));
                    }
                }
            }
        });
        card(ui, "Bộ nhớ tiến trình", |ui| match working_set_bytes() {
            Ok(bytes) => {
                ui.heading(format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0)));
                ui.label("Working set hiện tại");
            }
            Err(error) => {
                ui.label(format!("Không đọc được mức RAM: {error}"));
            }
        });
        card(ui, "Thông tin", |ui| {
            ui.label(format!("VietKey AI {}", env!("CARGO_PKG_VERSION")));
            ui.label("Windows x64 • Rust • egui");
        });
    }
}

impl eframe::App for VietKeyApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("header")
            .frame(
                egui::Frame::default()
                    .fill(egui::Color32::from_rgb(26, 28, 33))
                    .inner_margin(16.0),
            )
            .show(context, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("V").size(30.0).strong().color(ACCENT));
                    ui.vertical(|ui| {
                        ui.heading("VietKey AI");
                        ui.label("Bộ gõ tiếng Việt gọn nhẹ");
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Lưu cài đặt").clicked() {
                            self.save_config();
                        }
                        let (mode, color) = match self.config.input_mode {
                            InputMode::Vietnamese => ("V", ACCENT),
                            InputMode::English => ("E", egui::Color32::from_rgb(72, 164, 112)),
                        };
                        ui.label(egui::RichText::new(mode).strong().size(18.0).color(color));
                    });
                });
            });

        egui::SidePanel::left("navigation")
            .resizable(false)
            .exact_width(164.0)
            .frame(
                egui::Frame::default()
                    .fill(egui::Color32::from_rgb(26, 28, 33))
                    .inner_margin(12.0),
            )
            .show(context, |ui| {
                ui.add_space(8.0);
                for page in Page::ALL {
                    let selected = self.page == page;
                    let button =
                        egui::Button::new(egui::RichText::new(page.title()).color(if selected {
                            egui::Color32::WHITE
                        } else {
                            egui::Color32::LIGHT_GRAY
                        }))
                        .selected(selected)
                        .min_size(egui::vec2(136.0, 38.0));
                    if ui.add(button).clicked() {
                        self.page = page;
                    }
                }
            });

        egui::CentralPanel::default().show(context, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(8.0);
                ui.heading(self.page.title());
                ui.label(
                    egui::RichText::new(self.page.subtitle()).color(egui::Color32::LIGHT_GRAY),
                );
                ui.add_space(18.0);
                match self.page {
                    Page::Basic => self.render_basic(ui),
                    Page::Hotkeys => self.render_hotkeys(ui),
                    Page::VoiceAi => self.render_voice_ai(ui),
                    Page::TextTools => self.render_text_tools(ui),
                    Page::System => self.render_system(ui),
                }
                if let Some((message, success)) = &self.notice {
                    ui.add_space(6.0);
                    ui.colored_label(
                        if *success {
                            egui::Color32::LIGHT_GREEN
                        } else {
                            egui::Color32::LIGHT_RED
                        },
                        message,
                    );
                }
            });
        });
    }
}

pub fn run() -> eframe::Result<()> {
    let (config, notice) = match Config::load_default() {
        Ok(config) => (config, None),
        Err(error) => (
            Config::default(),
            Some((format!("Không thể đọc cấu hình: {error}"), false)),
        ),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([820.0, 600.0])
            .with_min_inner_size([680.0, 480.0])
            .with_title("VietKey AI"),
        ..Default::default()
    };
    eframe::run_native(
        "VietKey AI",
        options,
        Box::new(move |context| Ok(Box::new(VietKeyApp::new(&context.egui_ctx, config, notice)))),
    )
}

fn card(ui: &mut egui::Ui, title: &str, content: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::group(ui.style())
        .inner_margin(egui::Margin::same(16.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new(title).strong().size(16.0));
            ui.add_space(10.0);
            content(ui);
        });
    ui.add_space(12.0);
}

fn mode_button(ui: &mut egui::Ui, mode: &mut InputMode, value: InputMode, label: &str) {
    let (color, selected) = match value {
        InputMode::Vietnamese => (ACCENT, *mode == value),
        InputMode::English => (egui::Color32::from_rgb(72, 164, 112), *mode == value),
    };
    let button = egui::Button::new(egui::RichText::new(label).strong().color(color))
        .selected(selected)
        .min_size(egui::vec2(150.0, 42.0));
    if ui.add(button).clicked() {
        *mode = value;
    }
}

fn labeled_text(ui: &mut egui::Ui, label: &str, value: &mut String) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.add(egui::TextEdit::singleline(value).desired_width(180.0));
    });
}

fn typing_method_label(method: TypingMethod) -> &'static str {
    match method {
        TypingMethod::Telex => "Telex",
        TypingMethod::Vni => "VNI",
        TypingMethod::Custom => "Tự định nghĩa",
    }
}

fn encoding_label(encoding: TextEncoding) -> &'static str {
    match encoding {
        TextEncoding::Unicode => "Unicode dựng sẵn",
        TextEncoding::Tcvn3 => "TCVN3 (ABC)",
        TextEncoding::VniWindows => "VNI Windows",
    }
}

fn sentence_case(text: &str) -> String {
    let mut capitalize = true;
    text.chars()
        .map(|character| {
            if character.is_alphabetic() {
                let result = if capitalize {
                    character.to_uppercase().collect::<String>()
                } else {
                    character.to_lowercase().collect::<String>()
                };
                capitalize = false;
                result
            } else {
                if matches!(character, '.' | '!' | '?' | '\n') {
                    capitalize = true;
                }
                character.to_string()
            }
        })
        .collect()
}
