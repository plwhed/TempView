use eframe::egui;
#[cfg(target_os = "windows")]
use msr_driver_rs::MsrDriver;
#[cfg(target_os = "windows")]
use std::mem::size_of;
use std::time::{Duration, Instant};
use sysinfo::System;
#[cfg(target_os = "windows")]
use windows_sys::Win32::{
    Foundation::{CloseHandle, ERROR_CANCELLED, GetLastError},
    System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject},
    UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW},
};

struct TempView {
    system: System,
    #[cfg(target_os = "windows")]
    msr_driver: Option<MsrDriver>,
    temperature_status: String,
    cpu_name: String,
    cpu_usage: f32,
    package_temperature: Option<f32>,
    core_temperatures: Vec<f32>,
    logical_cores: usize,
    last_refresh: Instant,
}

// Implement the TempView struct
impl TempView {
    fn new(startup_temperature_status: Option<String>) -> Self {
        let mut system = System::new_all().expect("Failed to initialize system information");
        system.refresh_cpu_all();

        let cpu_name = system
            .cpus()
            .first()
            .map(|cpu| cpu.brand().to_string())
            .unwrap_or_else(|| "Unknown CPU".to_string());

        let logical_cores = system.cpus().len();
        #[cfg(target_os = "windows")]
        let (msr_driver, temperature_status) = match MsrDriver::new() {
            Ok(driver) => (Some(driver), "Temperature driver connected.".to_string()),
            Err(error) => (None, format!("Temperature driver unavailable: {error}")),
        };
        let temperature_status = startup_temperature_status.unwrap_or(temperature_status);
        #[cfg(not(target_os = "windows"))]
        let temperature_status =
            "CPU temperature readings are unavailable on this platform.".to_string();

        let mut view = Self {
            system,
            #[cfg(target_os = "windows")]
            msr_driver,
            temperature_status,
            cpu_name,
            cpu_usage: 0.0,
            package_temperature: None,
            core_temperatures: Vec::new(),
            logical_cores,
            last_refresh: Instant::now(),
        };
        view.refresh();
        view
    }

    // Refresh the CPU usage and temperatures and update the last refresh time
    fn refresh(&mut self) {
        self.system.refresh_cpu_usage();
        self.cpu_usage = self.system.global_cpu_usage();

        #[cfg(target_os = "windows")]
        if let Some(driver) = &self.msr_driver {
            const IA32_TEMPERATURE_TARGET: u32 = 0x1A2;
            const IA32_THERM_STATUS_MSR: u32 = 0x19C;
            const IA32_PACKAGE_THERM_STATUS: u32 = 0x1B1;
            const READING_VALID: u64 = 1 << 31;
            const DIGITAL_READOUT_MASK: u64 = 0x7f << 16;

            self.package_temperature = None;
            self.core_temperatures.clear();

            match driver.read_msr(IA32_TEMPERATURE_TARGET, 0) {
                Ok(target) => {
                    let tj_max = ((target >> 16) & 0xff) as f32;
                    let mut errors = Vec::new();

                    match driver.read_msr(IA32_PACKAGE_THERM_STATUS, 0) {
                        Ok(status) if status & READING_VALID != 0 => {
                            let delta = ((status & DIGITAL_READOUT_MASK) >> 16) as f32;
                            self.package_temperature = Some(tj_max - delta);
                        }
                        Ok(_) => errors.push("package sensor reports no valid reading".to_string()),
                        Err(error) => errors.push(format!("package sensor read failed: {error}")),
                    }

                    for cpu_index in 0..self.logical_cores as u32 {
                        match driver.read_msr(IA32_THERM_STATUS_MSR, cpu_index) {
                            Ok(status) if status & READING_VALID != 0 => {
                                let delta = ((status & DIGITAL_READOUT_MASK) >> 16) as f32;
                                self.core_temperatures.push(tj_max - delta);
                            }
                            Ok(_) => {}
                            Err(error) => errors.push(format!(
                                "core sensor read failed on processor {cpu_index}: {error}"
                            )),
                        }
                    }

                    if self.core_temperatures.is_empty() {
                        errors.push("no valid core temperature readings".to_string());
                    }

                    self.temperature_status = if errors.is_empty() {
                        "Temperature readings are valid.".to_string()
                    } else {
                        errors.join("; ")
                    };
                }
                Err(error) => {
                    self.temperature_status =
                        format!("Could not read CPU temperature target: {error}");
                }
            }
        }

        self.last_refresh = Instant::now();
    }
}

// Implement the eframe::App trait for TempView
impl eframe::App for TempView {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.last_refresh.elapsed() >= Duration::from_secs(1) {
            self.refresh();
        }

        ui.heading("TempView");
        ui.label("Hardware Monitoring Tool");
        ui.add_space(20.0);

        // cpu info
        ui.group(|ui| {
            ui.heading("Processor");
            ui.label(format!("CPU: {}", self.cpu_name));
            ui.label(format!("Logical Cores: {}", self.logical_cores));
            ui.label(format!("CPU Usage: {:.2}%", self.cpu_usage));
        });

        // progressbar cpu usage
        ui.add(
            egui::ProgressBar::new((self.cpu_usage / 100.0).clamp(0.0, 1.0))
                .text(format!("{:.1}%", self.cpu_usage)),
        );

        // temperature info
        ui.group(|ui| {
            ui.heading("Temperature:");

            match self.package_temperature {
                Some(temp) => ui.label(format!("CPU Package: {:.1} °C", temp)),
                None => ui.label("CPU Package: Not Available"),
            };

            if self.core_temperatures.is_empty() {
                ui.label("Core Temperatures: Not Available");
            } else {
                ui.label(format!(
                    "Core Temperatures: {}",
                    self.core_temperatures
                        .iter()
                        .enumerate()
                        .map(|(index, temp)| format!("Core {}: {:.1} °C", index + 1, temp))
                        .collect::<Vec<_>>()
                        .join("  |  ")
                ));
            }

            ui.label(&self.temperature_status);
        });

        if ui.button("Refresh").clicked() {
            self.refresh();
        }

        ui.ctx().request_repaint_after(Duration::from_millis(250));
    }
}

#[cfg(target_os = "windows")]
fn ensure_temperature_driver() -> Result<(), String> {
    if MsrDriver::new().is_ok() {
        return Ok(());
    }

    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    let executable = executable
        .to_str()
        .ok_or_else(|| "Executable path is not valid Unicode".to_string())?;
    let verb: Vec<u16> = "runas\0".encode_utf16().collect();
    let file: Vec<u16> = executable.encode_utf16().chain(Some(0)).collect();
    let parameters: Vec<u16> = "--install-msr-driver\0".encode_utf16().collect();

    let mut execute_info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: verb.as_ptr(),
        lpFile: file.as_ptr(),
        lpParameters: parameters.as_ptr(),
        ..Default::default()
    };

    if unsafe { ShellExecuteExW(&mut execute_info) } == 0 {
        let error = unsafe { GetLastError() };
        if error == ERROR_CANCELLED {
            return Err(
                "Administrator approval was cancelled; CPU temperatures need driver setup."
                    .to_string(),
            );
        }
        return Err(format!(
            "Could not request administrator approval (Windows error {error})."
        ));
    }

    let wait_result = unsafe { WaitForSingleObject(execute_info.hProcess, INFINITE) };
    let mut exit_code = 1u32;
    let exit_code_read = unsafe { GetExitCodeProcess(execute_info.hProcess, &mut exit_code) };
    unsafe {
        CloseHandle(execute_info.hProcess);
    }

    if wait_result != 0 || exit_code_read == 0 || exit_code != 0 {
        return Err(format!(
            "Elevated temperature-driver setup failed (exit code {exit_code})."
        ));
    }

    MsrDriver::new()
        .map(|_| ())
        .map_err(|error| format!("Driver setup completed but could not connect: {error}"))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "windows")]
    if msr_driver_rs::run_boot_service_if_requested() {
        return Ok(());
    }

    #[cfg(target_os = "windows")]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--install-msr-driver")
    {
        MsrDriver::install()?;
        return Ok(());
    }

    #[cfg(target_os = "windows")]
    let startup_temperature_status = ensure_temperature_driver().err();
    #[cfg(not(target_os = "windows"))]
    let startup_temperature_status = None;

    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "TempView",
        options,
        Box::new(move |_creation_context| Ok(Box::new(TempView::new(startup_temperature_status)))),
    )?;
    Ok(())
}
