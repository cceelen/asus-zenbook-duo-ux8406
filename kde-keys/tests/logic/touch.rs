//! Each touchscreen and pen gets its panel.

use asus_ux8406_kde_common::output::Event;
use asus_ux8406_kde_keys::input::Device;
use asus_ux8406_kde_keys::keys::Keys;
use asus_ux8406_kde_keys::service::Command;
use mockall::predicate::eq;

use crate::{LOWER, MockDevices, MockKwin, UPPER, both, controllers, journal, monitor, state};

fn touch(sys_name: &str, product: u32) -> Device {
    Device {
        sys_name: sys_name.to_owned(),
        vendor: 0x04f3,
        product,
        touch: true,
        output_name: String::new(),
    }
}

/// KWin's input devices, of which these take these outputs, one time each.
fn devices(list: Vec<Device>, outputs: &[(&'static str, &'static str)]) -> MockDevices {
    let mut devices = MockDevices::new();

    journal::start();
    devices.expect_list().returning(move || Ok(list.clone()));
    for (sys_name, connector) in outputs {
        devices
            .expect_set_output()
            .with(eq(*sys_name), eq(*connector))
            .once()
            .returning(|_, _| Ok(()));
    }
    devices
}

fn pair() -> Vec<Device> {
    vec![touch("event10", 0x4447), touch("event12", 0x4448)]
}

#[test]
fn each_device_gets_its_panel() {
    let devices = devices(pair(), &[("event10", UPPER), ("event12", LOWER)]);

    Keys::new(devices, controllers()).assign(&state(&[UPPER, LOWER], both()));
    assert_eq!(
        journal::take(),
        [
            "input device event10: on eDP-1",
            "input device event12: on eDP-2"
        ]
    );
}

#[test]
fn a_change_of_the_outputs_and_a_new_device_are_looked_at() {
    for command in [None, Some(Command::Devices)] {
        let devices = devices(pair(), &[("event10", UPPER), ("event12", LOWER)]);
        let mut keys = Keys::new(devices, controllers());
        let mut kwin = MockKwin::new();

        kwin.expect_state()
            .return_const(state(&[UPPER, LOWER], both()));
        kwin.expect_panel().return_const(None);
        match command {
            Some(command) => keys.on_command(&mut kwin, command),
            None => keys.on_outputs(&mut kwin, vec![Event::Changed]),
        }
    }
}

#[test]
fn the_lower_touchscreen_waits_for_its_panel() {
    let devices = devices(pair(), &[("event10", UPPER)]);

    Keys::new(devices, controllers()).assign(&state(&[UPPER], vec![monitor(UPPER, 0)]));
}

#[test]
fn without_the_list_of_controllers_the_devices_are_left() {
    Keys::new(devices(pair(), &[]), Vec::new()).assign(&state(&[UPPER, LOWER], both()));
}

#[test]
fn a_device_that_fails_does_not_stop_the_next_one() {
    let mut devices = devices(pair(), &[]);

    devices
        .expect_set_output()
        .with(eq("event10"), eq(UPPER))
        .once()
        .returning(|_, _| Err(zbus::Error::Unsupported));
    devices
        .expect_set_output()
        .with(eq("event12"), eq(LOWER))
        .once()
        .returning(|_, _| Ok(()));
    Keys::new(devices, controllers()).assign(&state(&[UPPER, LOWER], both()));
    assert_eq!(
        journal::take(),
        [
            format!("input device event10: {}", zbus::Error::Unsupported),
            "input device event12: on eDP-2".to_owned()
        ]
    );
}

#[test]
fn without_the_list_of_devices_nothing_is_set() {
    let mut devices = MockDevices::new();

    journal::start();
    devices
        .expect_list()
        .once()
        .returning(|| Err(zbus::Error::Unsupported));
    Keys::new(devices, controllers()).assign(&state(&[UPPER, LOWER], both()));
    assert_eq!(
        journal::take(),
        [format!(
            "KWin's input devices: {}",
            zbus::Error::Unsupported
        )]
    );
}
