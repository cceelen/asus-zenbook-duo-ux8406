//! The program's way to KWin, to the bus and to the services on it, against
//! the fakes. Each call waits for its answer, and each thread for its end:
//! nothing here waits for a time.

mod kwin;
mod process;
mod sensor;
mod service;
mod shortcut;

use zbus::blocking::Connection;

/// The end of a connection after all that the bus has for it: the answer to a
/// call comes after the signals before it.
fn close(connection: &Connection, sender: &Connection) {
    for side in [sender, connection] {
        side.call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "GetId",
            &(),
        )
        .expect("an answer");
    }
    connection.clone().close().expect("the end");
}
