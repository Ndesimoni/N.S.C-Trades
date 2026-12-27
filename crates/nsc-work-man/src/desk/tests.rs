//! Reading his commands. A /risk that misreads is a trade sized wrongly.

use super::commands::{Asked, read};

#[test]
fn auto_on_and_off() {
    assert_eq!(read("/auto on"), Some(Asked::Auto(true)));
    assert_eq!(read("/AUTO OFF"), Some(Asked::Auto(false)));
}

#[test]
fn risk_reads_a_number_with_or_without_a_percent_sign() {
    assert_eq!(read("/risk 1.5"), Some(Asked::Risk("1.5".parse().unwrap())));
    assert_eq!(read("/risk 2%"), Some(Asked::Risk("2".parse().unwrap())));
}

#[test]
fn risk_that_is_not_a_number_is_said_so_not_guessed() {
    assert_eq!(read("/risk lots"), Some(Asked::BadRisk));
}

#[test]
fn bare_commands_show_the_settings() {
    assert_eq!(read("/trading"), Some(Asked::Trading));
    assert_eq!(read("/risk"), Some(Asked::Trading));
    assert_eq!(read("/auto"), Some(Asked::Trading));
}

#[test]
fn stop_is_the_kill_switch() {
    assert_eq!(read("/stop"), Some(Asked::Stop));
}

#[test]
fn other_messages_are_left_alone() {
    assert_eq!(read("/status"), None);
    assert_eq!(read("hello"), None);
}
