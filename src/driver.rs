use msr_driver_rs::MsrDriver;
use std::mem::size_of;
use windows_sys::Win32::{
    Foundation::{CloseHandle, ERROR_CANCELLED, GetLastError},
    System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject},
    UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW},
};

pub fn run_helper_if_requested() -> Result<bool, Box<dyn std::error::Error>> {
    if msr_driver_rs::run_boot_service_if_requested() {
        return Ok(true);
    }

    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--install-msr-driver")
    {
        MsrDriver::install()?;
        return Ok(true);
    }

    Ok(false)
}

pub fn ensure_temperature_driver() -> Result<(), String> {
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
