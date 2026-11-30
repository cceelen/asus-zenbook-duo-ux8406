//! The end of the program of the session, before `restore` gives the policies
//! back.

use std::time::Duration;

use log::warn;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::process::{Pid, PidfdFlags, pidfd_open};
use zbus::blocking::{Connection, MessageIterator};
use zbus::message::{Flags, Message};

use crate::service;

/// How long `restore` waits for the program of the session to end.
const QUIT_PATIENCE: Duration = Duration::from_secs(5);

/// The program of the session.
pub trait Running {
    /// The process that owns the name of the service, if one does.
    fn process(&self) -> Option<u32>;

    /// Ask it to quit. Whether its name became free within the patience.
    fn quit(&self, patience: Duration) -> bool;

    /// Whether the process ended within the patience.
    fn ended(&self, process: u32, patience: Duration) -> bool;
}

impl Running for Connection {
    /// None where no program owns it: that is the normal case of `restore`,
    /// and the bus says it as an error.
    fn process(&self) -> Option<u32> {
        self.call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "GetConnectionUnixProcessID",
            &(service::NAME,),
        )
        .ok()
        .and_then(|reply| reply.body().deserialize::<u32>().ok())
    }

    fn quit(&self, patience: Duration) -> bool {
        let (done, wait) = std::sync::mpsc::channel();
        let messages = name_changes(self)
            .inspect_err(|error| {
                warn!("the end of the program is not followed on the bus: {error}");
            })
            .ok();

        // No answer is asked for: a program that hangs gives none. A call that
        // cannot be sent is seen as a name that stays.
        let _: zbus::Result<()> = Message::method_call(service::PATH, "Quit")
            .and_then(|call| call.destination(service::NAME))
            .and_then(|call| call.interface(service::NAME))
            .and_then(|call| call.with_flags(Flags::NoReplyExpected))
            .and_then(|call| call.build(&()))
            .and_then(|call| self.send(&call));

        std::thread::spawn(move || {
            // Without the messages the wait for the name is over at once.
            // A message that cannot be read is not the release of the name.
            let _ = messages.into_iter().flatten().find(|message| {
                message
                    .as_ref()
                    .ok()
                    .and_then(|message| {
                        message
                            .body()
                            .deserialize::<(String, String, String)>()
                            .ok()
                    })
                    .is_some_and(|(_, _, owner)| owner.is_empty())
            });
            // The receiver stops waiting after the patience: then nobody needs this.
            let _ = done.send(());
        });
        wait.recv_timeout(patience).is_ok()
    }

    fn ended(&self, process: u32, patience: Duration) -> bool {
        wait_ended(process, patience)
    }
}

/// Wait until the process has ended, at most `patience`. Whether it has
/// ended: a process that is gone, or one that cannot be watched, counts as
/// ended.
pub fn wait_ended(process: u32, patience: Duration) -> bool {
    i32::try_from(process)
        .ok()
        .and_then(Pid::from_raw)
        .and_then(|pid| pidfd_open(pid, PidfdFlags::empty()).ok())
        .is_none_or(|watch| {
            let mut fds = [PollFd::new(&watch, PollFlags::IN)];
            // A patience beyond the range of a time spec is a wait without
            // limit.
            let limit = Timespec::try_from(patience).ok();

            poll(&mut fds, limit.as_ref()).is_ok_and(|ready| ready > 0)
        })
}

/// The messages that say a new owner of the name of the service.
fn name_changes(bus: &Connection) -> zbus::Result<MessageIterator> {
    zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender("org.freedesktop.DBus")
        .and_then(|rule| rule.member("NameOwnerChanged"))
        .and_then(|rule| rule.add_arg(service::NAME))
        .map(zbus::match_rule::Builder::build)
        .and_then(|rule| MessageIterator::for_match_rule(rule, bus, None))
}

/// Stop the program of the session, if it runs, and wait until its name is
/// free and its process has ended, each at most [`QUIT_PATIENCE`].
pub fn quit(program: &impl Running) {
    if let Some(process) = program.process() {
        let released = program.quit(QUIT_PATIENCE);
        let ended = program.ended(process, QUIT_PATIENCE);

        if [released, ended].contains(&false) {
            warn!(
                "the program of the session did not end within {} s (name free: {released}, process gone: {ended})",
                QUIT_PATIENCE.as_secs(),
            );
        }
    }
}

/// Refer to [`quit`]. Without a session bus no program runs.
pub fn quit_running() {
    Connection::session().iter().for_each(quit);
}
