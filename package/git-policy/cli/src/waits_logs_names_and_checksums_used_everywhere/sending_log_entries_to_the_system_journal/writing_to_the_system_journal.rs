/// The `SYSLOG_IDENTIFIER` of an entry the wrapper itself sends,
/// as the command a person ran,
/// beside the service's own.
pub const CLIENT_IDENTIFIER: &str = "monochromatic-git-policy-cli";

/// The datagram,
/// the detection,
/// the fallback.
#[cfg(test)]
#[path = "writing_to_the_system_journal_tests.rs"]
mod tests;
