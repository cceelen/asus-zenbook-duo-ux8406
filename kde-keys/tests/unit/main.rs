//! The parts of the program that need no session: which devices get which
//! panel, and what the program reads from sysfs. The program as a whole is
//! in `tests/daemon/`.

mod input;
mod machine;
mod service;
