//! What comes in for the event loop.

use asus_ux8406_kde_keys::service::{Command, announce};

#[test]
fn a_new_device_is_a_command() {
    let (sender, commands) = calloop::channel::channel();

    announce(sender)();
    assert_eq!(commands.try_recv(), Ok(Command::Devices));
}

#[test]
fn a_new_device_at_the_end_of_the_program_is_dropped() {
    let (sender, commands) = calloop::channel::channel();

    drop(commands);
    announce(sender)();
}
