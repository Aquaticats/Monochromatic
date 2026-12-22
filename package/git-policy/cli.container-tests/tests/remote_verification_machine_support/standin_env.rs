//! Points the native stand-in executable at one case's answer files.

use crate::case_paths::CasePaths;

/// Point the native stand-in executable at this case's answer files.
pub fn activate_standins(paths: &CasePaths) {
    let text: String = paths.root.path().to_string_lossy().into_owned();
    // SAFETY: this process replays one case at a time and no other thread reads
    // the environment while the stand-in is started.
    unsafe {
        std::env::set_var("GUEST_EXECUTION_STANDIN_DIR", text);
    }
}
