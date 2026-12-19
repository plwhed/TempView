use crate::{info::SystemInfo, temperature::TemperatureMonitor};
use eframe::egui;
use std::time::{Duration, Instant};

pub struct TempView {
    info: SystemInfo,
    temperatures: TemperatureMonitor,
    initial_window_size_set: bool,
    last_refresh: Instant,
}

impl TempView {
    pub fn new(startup_temperature_status: Option<String>) -> Self {
        let info = SystemInfo::new();
        let mut view = Self {
            temperatures: TemperatureMonitor::new(startup_temperature_status),
            info,
            initial_window_size_set: false,
            last_refresh: Instant::now(),
        };
        view.refresh();
        view
    }

    fn refresh(&mut self) {
        self.info.refresh();
        self.temperatures.refresh(self.info.logical_processors);
        self.last_refresh = Instant::now();
    }
}

impl eframe::App for TempView {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.last_refresh.elapsed() >= Duration::from_secs(1) {
            self.refresh();
        }

        let content_top = ui.min_rect().min.y;
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.heading(egui::RichText::new("TempView").size(26.0).strong());
                ui.label(
                    egui::RichText::new("Hardware at a glance")
                        .color(ui.visuals().weak_text_color()),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Refresh").clicked() {
                    self.refresh();
                }
                ui.label(
                    egui::RichText::new("UPDATING EVERY SECOND")
                        .small()
                        .color(ui.visuals().weak_text_color()),
                );
            });
        });
        ui.add_space(12.0);
        ui.separator();
        ui.add_space(12.0);

        let style = ui.style().clone();
        ui.columns(2, |columns| {
            egui::Frame::group(&style).show(&mut columns[0], |ui| {
                ui.label(
                    egui::RichText::new("PROCESSOR")
                        .strong()
                        .color(ui.visuals().weak_text_color()),
                );
                ui.add_space(8.0);
                ui.label(egui::RichText::new(&self.info.cpu_name).size(17.0).strong());
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("{:.1}%", self.info.cpu_usage))
                            .size(25.0)
                            .strong(),
                    );
                    ui.label(
                        egui::RichText::new(format!(
                            "{} logical processors",
                            self.info.logical_processors
                        ))
                        .color(ui.visuals().weak_text_color()),
                    );
                });
                ui.add(
                    egui::ProgressBar::new((self.info.cpu_usage / 100.0).clamp(0.0, 1.0))
                        .fill(egui::Color32::from_rgb(74, 144, 226))
                        .text("CPU usage"),
                );
            });

            egui::Frame::group(&style).show(&mut columns[1], |ui| {
                ui.label(
                    egui::RichText::new("CPU TEMPERATURE")
                        .strong()
                        .color(ui.visuals().weak_text_color()),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Package").color(ui.visuals().weak_text_color()));
                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| match self.temperatures.package_temperature {
                            Some(temp) => ui.label(
                                egui::RichText::new(format!("{temp:.1} °C"))
                                    .size(24.0)
                                    .strong(),
                            ),
                            None => ui.label(
                                egui::RichText::new("Unavailable")
                                    .color(ui.visuals().weak_text_color()),
                            ),
                        },
                    );
                });
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(&self.temperatures.status)
                        .small()
                        .color(ui.visuals().weak_text_color()),
                );
            });
        });

        ui.add_space(10.0);
        let core_section = egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("CORE TEMPERATURES").strong());
                ui.label(
                    egui::RichText::new(format!(
                        "{} readings",
                        self.temperatures.core_temperatures.len()
                    ))
                    .small()
                    .color(ui.visuals().weak_text_color()),
                );
            });
            ui.add_space(8.0);

            if self.temperatures.core_temperatures.is_empty() {
                ui.label(
                    egui::RichText::new("Core temperature readings are not available.")
                        .color(ui.visuals().weak_text_color()),
                );
            } else {
                ui.horizontal_wrapped(|ui| {
                    for (index, temp) in self.temperatures.core_temperatures.iter().enumerate() {
                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            ui.set_width(72.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    egui::RichText::new(format!("CORE {}", index + 1))
                                        .small()
                                        .color(ui.visuals().weak_text_color()),
                                );
                                ui.label(
                                    egui::RichText::new(format!("{temp:.1} °C"))
                                        .strong()
                                        .size(16.0),
                                );
                            });
                        });
                    }
                });
            }
        });

        if !self.initial_window_size_set {
            let content_height = core_section.response.rect.bottom() - content_top + 20.0;
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                    820.0,
                    content_height,
                )));
            self.initial_window_size_set = true;
        }

        ui.ctx().request_repaint_after(Duration::from_millis(250));
    }
}
