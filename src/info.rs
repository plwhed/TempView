use sysinfo::System;

pub struct SystemInfo {
    system: System,
    pub cpu_name: String,
    pub cpu_usage: f32,
    pub logical_processors: usize,
}

impl SystemInfo {
    pub fn new() -> Self {
        let mut system = System::new_all().expect("Failed to initialize system information");
        system.refresh_cpu_all();

        let cpu_name = system
            .cpus()
            .first()
            .map(|cpu| cpu.brand().to_string())
            .unwrap_or_else(|| "Unknown CPU".to_string());

        let logical_processors = std::thread::available_parallelism()
            .map(|count| count.get())
            .unwrap_or_else(|_| system.cpus().len())
            .max(system.cpus().len());

        Self {
            system,
            cpu_name,
            cpu_usage: 0.0,
            logical_processors,
        }
    }

    pub fn refresh(&mut self) {
        self.system.refresh_cpu_usage();
        self.cpu_usage = self.system.global_cpu_usage();
    }
}
