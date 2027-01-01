//! What a press of Learn more starts on this system,
//! looked at without starting it.

use super::help_page_command;

/// An address with characters a shell would read as its own.
const ADDRESS: &str = "https://example.invalid/help?a=1&b=2#part";

/// What the running system hands the address to,
/// and what stands before the address.
#[cfg(target_os = "linux")]
const OPENER: (&str, &[&str]) = ("xdg-open", &[]);
/// What the running system hands the address to,
/// and what stands before the address.
#[cfg(target_os = "macos")]
const OPENER: (&str, &[&str]) = ("open", &[]);
/// What the running system hands the address to,
/// and what stands before the address:
/// the handler of addresses,
/// without a shell.
#[cfg(windows)]
const OPENER: (&str, &[&str]) = ("rundll32", &["url.dll,FileProtocolHandler"]);

#[test]
fn learn_more_hands_the_address_to_the_systems_opener_as_one_argument() {
    let command = help_page_command(ADDRESS);
    let (program, before) = OPENER;
    let mut expected: Vec<&str> = before.to_vec();
    expected.push(ADDRESS);
    assert_eq!(command.get_program(), program);
    assert_eq!(command.get_args().collect::<Vec<_>>(), expected);
}
