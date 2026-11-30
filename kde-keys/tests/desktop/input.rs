//! KWin's input devices on a private bus.

use asus_ux8406_kde_fakes::input::Device;
use asus_ux8406_kde_fakes::{Bus, Input};
use asus_ux8406_kde_keys::desktop::Devices;
use asus_ux8406_kde_keys::service::{Command, follow_devices};

use crate::journal;

#[test]
fn the_devices_that_can_be_read_are_listed() {
    let bus = Bus::new();
    let _input = Input::new(
        bus.address(),
        vec![
            Device::touchscreen("event10", 0x4447),
            // The name is no object path: the device has no object.
            Device::touchscreen("event-4", 0x4448),
            Device::pen("event13", 0x4448),
        ],
    );
    journal::start();

    let names: Vec<_> = bus
        .connect()
        .list()
        .expect("devices")
        .into_iter()
        .map(|device| device.sys_name)
        .collect();

    assert_eq!(names, ["event10", "event13"]);

    let lines = journal::take();

    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("input device event-4: ")),
        "{lines:?}"
    );
}

#[test]
fn without_kwin_there_is_no_list() {
    assert!(Bus::new().connect().list().is_err());
}

#[test]
fn a_device_takes_an_output_or_says_that_it_does_not() {
    let bus = Bus::new();
    let input = Input::new(
        bus.address(),
        vec![
            Device::touchscreen("event10", 0x4447),
            Device {
                locked: true,
                ..Device::touchscreen("event12", 0x4448)
            },
        ],
    );
    let connection = bus.connect();

    assert!(connection.set_output("event10", "eDP-1").is_ok());
    assert!(connection.set_output("event12", "eDP-2").is_err());
    assert_eq!(input.output_name("event10"), "eDP-1");
    assert_eq!(input.output_name("event12"), "");
}

/// Without the signal nobody has the sender, and the wait ends.
#[test]
fn a_new_device_is_a_command() {
    let bus = Bus::new();
    let input = Input::new(bus.address(), Vec::new());
    let (sender, commands) = calloop::channel::channel();

    follow_devices(&bus.connect(), sender).expect("signal");
    input.add(Device::pen("event20", 0x4448));
    assert_eq!(commands.recv(), Ok(Command::Devices));
}
