//! Disposable folders and native stand-in executables for one reference case.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use serde_json::Value;
use tempfile::TempDir;

/// The disposable folders of one reference case.
pub struct CasePaths {
    pub root: TempDir,
    pub bin: PathBuf,
    pub logs: PathBuf,
}

impl CasePaths {
    pub fn new(
        prefix: &str,
        input: &Value,
    ) -> Self {
        let root: TempDir = crate::scratch::scratch_dir(prefix);
        let bin: PathBuf = root.path().join("bin");
        let logs: PathBuf = root.path().join("logs");
        let home: PathBuf = root.path().join("home");
        let standins: PathBuf = root.path().join("standins");
        for directory in [&bin, &logs, &home, &standins] {
            fs::create_dir_all(directory.as_path()).expect("case folder is made");
        }
        let stand_in: &str = env!("CARGO_BIN_EXE_guest_execution_stand_in_program");
        for program in ["mvm", "node", "tar", "git"] {
            symlink(stand_in, bin.join(program)).expect("stand-in link is made");
        }
        if let Some(answers) = input["answers"].as_object() {
            for (program, answer_list) in answers {
                let path: PathBuf = standins.join(format!("{program}.json"));
                fs::write(path, format!("{}\n", answer_list)).expect("answers are written");
            }
        }
        return Self {
            root,
            bin,
            logs,
        };
    }
}
