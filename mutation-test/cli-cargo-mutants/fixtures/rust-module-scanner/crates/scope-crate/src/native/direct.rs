use super::target::f;
pub fn g() { f() }
#[cfg(test)]
#[path = "direct_tests.rs"]
mod tests;
