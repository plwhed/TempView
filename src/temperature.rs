#[cfg(target_os = "windows")]
use msr_driver_rs::MsrDriver;

pub struct TemperatureMonitor {
    #[cfg(target_os = "windows")]
    driver: Option<MsrDriver>,
    pub status: String,
    pub package_temperature: Option<f32>,
    pub core_temperatures: Vec<f32>,
}

impl TemperatureMonitor {
    pub fn new(startup_status: Option<String>) -> Self {
        #[cfg(target_os = "windows")]
        let (driver, status) = match MsrDriver::new() {
            Ok(driver) => (Some(driver), "Temperature driver connected.".to_string()),
            Err(error) => (None, format!("Temperature driver unavailable: {error}")),
        };
        #[cfg(target_os = "windows")]
        let status = startup_status.unwrap_or(status);

        #[cfg(not(target_os = "windows"))]
        let status = {
            let _ = startup_status;
            "CPU temperature readings are unavailable on this platform.".to_string()
        };

        Self {
            #[cfg(target_os = "windows")]
            driver,
            status,
            package_temperature: None,
            core_temperatures: Vec::new(),
        }
    }

    pub fn refresh(&mut self, logical_processors: usize) {
        #[cfg(target_os = "windows")]
        if let Some(driver) = &self.driver {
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

                    let mut unavailable_processors = Vec::new();
                    for cpu_index in 0..logical_processors as u32 {
                        match driver.read_msr(IA32_THERM_STATUS_MSR, cpu_index) {
                            Ok(status) if status & READING_VALID != 0 => {
                                let delta = ((status & DIGITAL_READOUT_MASK) >> 16) as f32;
                                self.core_temperatures.push(tj_max - delta);
                            }
                            Ok(_) => unavailable_processors.push(cpu_index + 1),
                            Err(error) => errors.push(format!(
                                "core sensor read failed on processor {}: {error}",
                                cpu_index + 1
                            )),
                        }
                    }

                    if !unavailable_processors.is_empty() {
                        errors.push(format!(
                            "valid readings on {}/{} logical processors; no valid reading on {}",
                            self.core_temperatures.len(),
                            logical_processors,
                            unavailable_processors
                                .iter()
                                .map(u32::to_string)
                                .collect::<Vec<_>>()
                                .join(", ")
                        ));
                    }

                    if self.core_temperatures.is_empty() {
                        errors.push("no valid core temperature readings".to_string());
                    }

                    self.status = if errors.is_empty() {
                        "Temperature readings are valid.".to_string()
                    } else {
                        errors.join("; ")
                    };
                }
                Err(error) => {
                    self.status = format!("Could not read CPU temperature target: {error}");
                }
            }
        }

        #[cfg(not(target_os = "windows"))]
        let _ = logical_processors;
    }
}
