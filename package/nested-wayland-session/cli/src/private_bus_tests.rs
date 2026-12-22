//! Unit tests for the private bus configuration.

/// What:
///      `use super::PRIVATE_BUS_CONFIG;`.
///  The configuration text under test.
/// Why:
///       The test compares it with the host's stock session bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PRIVATE_BUS_CONFIG } from "./private_bus";
/// ```
use super::PRIVATE_BUS_CONFIG;

/// Every limit the stock session bus sets is set to the same value on the private buses,
/// because a limit left out falls back to a much lower built-in default.
#[test]
fn private_bus_keeps_every_stock_session_limit() {
    let stock = std::fs::read_to_string("/usr/share/dbus-1/session.conf")
        .expect("the stock session bus configuration is readable");
    // What:     `.lines().map(str::trim).filter(..)` walks the file and keeps its limit lines.
    // Why:      A commented-out example must not count, and indentation differs.
    let limits: Vec<&str> = stock
        .lines()
        .map(str::trim)
        .filter(|line| return line.starts_with("<limit name="))
        .collect();
    assert!(!limits.is_empty(), "no limit found in the stock configuration");
    for limit in limits {
        assert!(PRIVATE_BUS_CONFIG.contains(limit), "missing {limit}");
    }
}
