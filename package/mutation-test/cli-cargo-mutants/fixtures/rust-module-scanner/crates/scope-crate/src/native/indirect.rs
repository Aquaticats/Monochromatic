use super::direct::g;
pub fn h() { g() }
#[cfg(test)]
#[path = "indirect_tests.rs"]
mod tests;
