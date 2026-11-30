//! The configuration file.

use asus_ux8406_kde_rotation::config::{Config, load, save};
use tempfile::TempDir;

#[test]
fn a_configuration_without_the_switch_leaves_the_rotation_on() {
    let dir = TempDir::new().expect("directory");
    let file = dir.path().join("config.toml");

    std::fs::write(&file, "[policies]\n").expect("configuration");
    assert_eq!(load(&file).expect("configuration"), Config::default());
}

#[test]
fn what_is_kept_is_read_again_from_a_directory_that_was_not_there() {
    let dir = TempDir::new().expect("directory");
    let file = dir.path().join("new").join("config.toml");
    let config = Config {
        enabled: false,
        policies: [("eDP-1".to_owned(), "always".to_owned())].into(),
    };

    assert_eq!(load(&file).expect("the defaults"), Config::default());
    save(&file, &config).expect("kept");
    assert_eq!(load(&file).expect("configuration"), config);
}

#[test]
fn a_file_that_cannot_be_read_is_an_error() {
    let dir = TempDir::new().expect("directory");

    assert!(load(dir.path()).is_err());
}
