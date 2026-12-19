mod app;
mod info;
mod temperature;

#[cfg(target_os = "windows")]
mod driver;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "windows")]
    if driver::run_helper_if_requested()? {
        return Ok(());
    }

    #[cfg(target_os = "windows")]
    let startup_temperature_status = driver::ensure_temperature_driver().err();
    #[cfg(not(target_os = "windows"))]
    let startup_temperature_status = None;

    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "TempView",
        options,
        Box::new(move |_creation_context| {
            Ok(Box::new(app::TempView::new(startup_temperature_status)))
        }),
    )?;
    Ok(())
}
