//! What:
//!  The environment record and Node-compatible host facts the fuzz command reads.
//! Why:
//!  Every child inherits one ordered environment map,
//!  and tests inject a map without changing the test process's own environment.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const environment = { ...process.env };
//! process.arch;
//! ```

/// Import `BTreeMap` for the ordered environment record.
use std::collections::BTreeMap;

/// What:
///  `FuzzEnvironment` holds one complete child environment.
/// Why:
///  Commands are started with `env_clear` and exactly these entries,
///  so tests never inherit the workstation's variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Environment = Readonly<Record<string, string>>;
/// ```
pub type FuzzEnvironment = BTreeMap<String, String>;

/// What:
///  Read this process's environment into one owned map.
/// Why:
///  Production passes the inherited environment to every child as TypeScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ...process.env };
/// ```
pub fn process_environment() -> FuzzEnvironment {
    let mut environment: FuzzEnvironment = FuzzEnvironment::new();
    for (name, value) in std::env::vars() {
        environment.insert(name, value);
    }
    return environment;
}

/// What:
///  Read one variable from an injected environment.
/// Why:
///  `GIT_POLICY_NATIVE_IMAGE_TAG` and `PATH` are read without touching process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// environment[name];
/// ```
pub fn environment_value<'environment>(
    environment: &'environment FuzzEnvironment,
    name: &str,
) -> Option<&'environment str> {
    return environment.get(name).map(String::as_str);
}

/// What:
///  Name the host architecture with Node's `process.arch` spelling.
/// Why:
///  The base image refusal and resolver compare against `x64`,
///  while Rust names the same architecture `x86_64`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.arch;
/// ```
pub fn node_process_arch() -> String {
    return match std::env::consts::ARCH {
        "x86_64" => String::from("x64"),
        "aarch64" => String::from("arm64"),
        "arm" => String::from("arm"),
        "x86" => String::from("ia32"),
        "powerpc64" => String::from("ppc64"),
        "s390x" => String::from("s390x"),
        other => String::from(other),
    };
}
