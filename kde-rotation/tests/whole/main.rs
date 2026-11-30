//! The built program with all its parts. It is a test program of its own, and
//! the last one: what it waits for is an event, and one that does not come
//! holds it up.

use asus_ux8406_kde_fakes::{Bus, Compositor, Output, Program, Sensor, Style, program};
use tempfile::TempDir;

/// From the sensor to the logic, and from there to the sensor: the program
/// asks for a claim only after a report that the accelerometer is there.
#[test]
fn the_sensor_reaches_the_program_and_the_program_the_sensor() {
    let compositor = Compositor::new(Style::Registry, vec![Output::panel("eDP-1", 0, 0)]);
    let bus = Bus::new();
    let sensor = Sensor::new(bus.address(), "normal");
    let dir = TempDir::new().expect("directory");
    let mut command = program::command(
        env!("CARGO_BIN_EXE_plasma-builtin-screen-rotation"),
        Some(&compositor),
        Some(&bus),
    );

    sensor.refuse_claims();
    command.env("XDG_CONFIG_HOME", dir.path());
    Program::start(command).wait_log("iio-sensor-proxy: ");
}
