#[cfg_attr(unix, path = "a_unix.rs")]
pub mod a;
#[cfg_attr(unix, path = "both_unix.rs")]
pub mod both;
pub mod outer { pub mod inner; }
#[doc = "["]
pub mod bracket;
#[cfg(test)]
#[path = "sibling_tests.rs"]
mod sibling_tests;
