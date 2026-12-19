<<<<<<< HEAD
# TempView
<center><img width="822" height="371" alt="image" src="https://github.com/user-attachments/assets/7033ea38-81d5-41c6-87c2-468d6718d23e" /></center>

TempView is a small desktop hardware monitor built with Rust and egui. It shows
CPU usage and, on supported Windows systems, CPU package and per-processor
temperature readings.

## Features

- CPU model name and logical processor count
- Live CPU usage with a progress bar
- CPU package temperature
- Available per-processor temperature readings
- Automatic refresh, with a manual refresh button
- A compact window that sizes itself to the displayed readings

## Platform and sensor support

CPU information and usage are provided by
[`sysinfo`](https://crates.io/crates/sysinfo). Temperature support currently
uses Intel-specific thermal MSRs through the Windows MSR driver integration.

Temperature readings are therefore **not available on every computer**:

- Temperature monitoring is implemented for Windows only.
- The current temperature registers are Intel-specific; AMD CPUs are not
  supported by this reader.
- Some Intel CPUs, virtual machines, or driver/security configurations may not
  expose the required registers or valid readings.
- When a processor does not report a valid sensor reading, TempView omits that
  reading and displays the sensor status. CPU usage can still work.
- Logical processors may share a physical core temperature sensor, so readings
  can be duplicated on CPUs with Hyper-Threading.

## Run from source

Install a current stable Rust toolchain, then run these commands from the
repository directory:

```sh
cargo run --release
```

To build without immediately launching the app:

```sh
cargo build --release
```

The Windows executable is written to `target/release/tempview.exe`.

## Windows driver setup

On Windows, TempView first checks whether it can access the MSR driver. If setup
is needed, Windows displays a User Account Control (UAC) prompt. Approving it
allows the elevated helper to install/configure the driver support; TempView
then starts normally. This setup is needed for temperature readings and may
require administrator credentials.

UAC approval cannot be bypassed. If you cancel the prompt or Windows blocks the
driver, CPU usage remains available, but temperature readings will not be.
Unsupported hardware can also result in unavailable temperature readings even
when the driver is installed.

## Troubleshooting

### Temperatures show as unavailable

Check the temperature status shown in the app. Make sure the UAC prompt was
approved, and confirm that the CPU is a supported Intel model running directly
on Windows rather than in a virtual machine. Some hardware does not expose
package or per-processor sensor values to this reader.

### The driver cannot be installed or opened

Driver setup requires Windows administrator approval and may be restricted by
device policy or security software. Review the error shown by TempView. Do not
disable Windows security features to force installation.

## Project layout

```text
src/
  app.rs          egui application and layout
  driver.rs       Windows driver setup and elevation flow
  info.rs         CPU identification, processor count, and usage
  main.rs         application entry point
  temperature.rs  package and per-processor temperature readings
```

## Dependencies and licensing

TempView does not yet include a project `LICENSE` file. The
[`msr-driver-rs`](https://crates.io/crates/msr-driver-rs) dependency is licensed
under GPL-3.0. Choose and add a project license, and review dependency license
requirements before distributing builds.
=======
TempView is a "CoreTemp" copy, I did create this project because I want to learn rust. This is the first version, I'll add more things later;)


<img width="804" height="371" alt="image" src="https://github.com/user-attachments/assets/c3dd2b0c-8122-4b1c-9eb3-53f739b21218" />
>>>>>>> c870bee2620cf9afd77d302e65396236cc5d8d5d
