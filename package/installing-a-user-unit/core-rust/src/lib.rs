//! What a program that installs a user unit of its own needs,
//! without ever asking the user manager to reload.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// The manager commands the install asks,
/// none of them a reload.
pub mod manager_commands;
/// What a person is told when the manager keeps the older copy of a unit.
pub mod older_words;
