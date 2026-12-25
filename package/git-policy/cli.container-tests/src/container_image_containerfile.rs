//! What:
//!  Generated Containerfile text and layered-build instruction lines for the gate test image.
//! Why:
//!  The test image orders its layers from least to most changing input,
//!  and the text is pure from its base,
//!  compile jobs,
//!  settings file name and the wrapper's crates.
//!  Captured from `package/git-policy/cli/bin/native-test-containerfile.ts`,
//!  `native-layered-build.ts` and `native-wrapper-snapshot.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { testContainerfile, runArguments } from './native-test-containerfile.ts';
//! ```

/// Directory below a stage's tree root that mirrors the image's `/work`.
pub const IMAGE_ROOT_DIRECTORY: &str = "image-root";
/// Image path of the repository-shaped tree every compile stage builds in.
pub const IMAGE_PACKAGE_ROOT: &str = "/work/package";
/// Import the folder of the crate the harnesses test.
/// What:
///  `SUBJECT_CRATE` is the wrapper's folder below `package`.
/// Why:
///  The image's working folder and last layers are that crate's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { subjectCrate } from './crates-read-from-the-manifests';
/// ```
pub use crate::crates_read_from_the_manifests::SUBJECT_CRATE;
/// Cargo arguments that run every target of the wrapper,
/// the image's default command.
pub const RUN_ARGUMENTS: [&str; 10] = [
    "cargo",
    "nextest",
    "run",
    "--offline",
    "--locked",
    "--features",
    "test-only-switches",
    "--all-targets",
    "--no-fail-fast",
    "--success-output=final",
];
/// Options that shape a run's reporting and mean nothing to a compile step.
const RUN_REPORTING_OPTIONS: [&str; 2] = ["--no-fail-fast", "--success-output=final"];

/// Serialize a list of strings as a compact JSON array,
/// matching `JSON.stringify(array)`.
fn json_array(words: &[&str]) -> String {
    return serde_json::to_string(words).expect("a list of strings always serializes as JSON");
}

/// What:
///  The folders below `package` to copy before the wrapper's own:
///  the top folder of each path crate,
///  once each,
///  in crate order.
///  A crate that shares the wrapper's top folder is named whole,
///  so copying it does not copy the wrapper early.
///  `&[String]` borrows a list of texts.
/// Why:
///  The wrapper changes most,
///  so its layer comes last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathCrateRoots(pathCrates: readonly string[]): string[]
/// ```
pub fn path_crate_roots(path_crates: &[String]) -> Vec<String> {
    // What: `split` cuts at each `/`; `next` takes the first piece or nothing, and `unwrap_or` falls back to the text.
    // Why:  `git-policy` is the wrapper's top folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const subjectTop = subjectCrate.split('/')[0];
    // ```
    let subject_top: &str = SUBJECT_CRATE.split('/').next().unwrap_or(SUBJECT_CRATE);
    let mut roots: Vec<String> = Vec::new();
    for crate_directory in path_crates {
        let top_directory: &str = crate_directory.split('/').next().unwrap_or(crate_directory);
        // What: An `if` with `else` is a value here, the whole folder or the top one.
        // Why:  See the function's comment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = top === subjectTop ? crateDirectory : top;
        // ```
        let root: &str = if top_directory == subject_top {
            crate_directory
        } else {
            top_directory
        };
        // What: `to_owned` copies the borrowed text into an owned `String`;
        //       `contains` asks whether the list already holds it.
        // Why:  Each folder is copied once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!roots.includes(root)) roots.push(root);
        // ```
        let owned_root: String = root.to_owned();
        if !roots.contains(&owned_root) {
            roots.push(owned_root);
        }
    }
    return roots;
}

/// Cargo arguments that compile every target without running any.
fn compile_arguments() -> Vec<String> {
    let mut arguments: Vec<String> = Vec::new();
    for (index, argument) in RUN_ARGUMENTS.iter().enumerate() {
        if index == 0 {
            continue;
        }
        let mut is_reporting: bool = false;
        for reporting_option in RUN_REPORTING_OPTIONS {
            if reporting_option == *argument {
                is_reporting = true;
                break;
            }
        }
        if !is_reporting {
            arguments.push(argument.to_string());
        }
    }
    arguments.push("--no-run".to_string());
    return arguments;
}

/// Containerfile lines that create the unprivileged builder's home and switch to that user.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function builderPreludeLines({ environment }: { environment: string }): string[]
/// ```
pub fn builder_prelude_lines(environment: &str) -> Vec<String> {
    let create_home: String = String::from(
        "mkdir --parents /opt/tester-home/.cargo && chown --recursive 1000:1000 /opt/tester-home",
    );
    return vec![
        format!("RUN {}", json_array(&["sh", "-c", create_home.as_str()])),
        format!("ENV {environment}"),
        String::from("USER 1000:1000"),
    ];
}

/// Quote one word as a single shell word,
/// closing and reopening around each embedded quote.
fn shell_word(word: &str) -> String {
    let escaped: String = word.replace('\'', r"'\''");
    return format!("'{escaped}'");
}

/// A `RUN` step that touches the copied sources and then runs Cargo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function touchedCargoRun({ touchedPaths, cargoArguments }): string
/// ```
pub fn touched_cargo_run(
    touched_paths: &[String],
    cargo_arguments: &[String],
) -> String {
    let mut command: String = String::from("find");
    for path in touched_paths {
        command.push(' ');
        command.push_str(&shell_word(path));
    }
    command.push_str(" -type f -exec touch {} + && cargo");
    for argument in cargo_arguments {
        command.push(' ');
        command.push_str(&shell_word(argument));
    }
    return format!("RUN {}", json_array(&["sh", "-c", command.as_str()]));
}

/// Inputs for the generated test Containerfile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestContainerfileInput = { base: string; jobs: number; settingsFile: string; pathCrates: readonly string[] };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct TestContainerfileInput<'input> {
    /// Content-addressed base image ID shared by every stage.
    pub base: &'input str,
    /// Parallel compile jobs the build container's CPUs allow.
    pub jobs: u64,
    /// Name of the repository settings file copied beside `clippy.toml`.
    pub settings_file: &'input str,
    /// Folders below `package` of the path crates the wrapper needs,
    /// without the wrapper itself.
    pub path_crates: &'input [String],
}

/// Containerfile of the gate test image,
/// ending in a newline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function testContainerfile(input: TestContainerfileInput): string
/// ```
pub fn test_containerfile(input: &TestContainerfileInput<'_>) -> String {
    let environment: String = format!(
        "HOME=/opt/tester-home CARGO_HOME=/opt/tester-home/.cargo CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS={} CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED=1 CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED=1 CLI_GIT_PID_NAMESPACE_CONTROLS_RAN_ELSEWHERE=1 CLI_GIT_REQUIRE_REAL_GIT_LFS=1",
        input.jobs
    );
    let compile_words: Vec<String> = compile_arguments();
    let mut compile_command_words: Vec<&str> = Vec::new();
    compile_command_words.push("cargo");
    for argument in &compile_words {
        compile_command_words.push(argument.as_str());
    }
    let mut lines: Vec<String> = vec![format!("FROM {}", input.base)];
    lines.extend(builder_prelude_lines(&environment));
    lines.push(format!(
        "COPY --chown=1000:1000 {IMAGE_ROOT_DIRECTORY} /work"
    ));
    lines.push(format!("WORKDIR {IMAGE_PACKAGE_ROOT}/{SUBJECT_CRATE}"));
    lines.push(format!("CMD {}", json_array(&RUN_ARGUMENTS)));
    lines.push(format!("RUN {}", json_array(&compile_command_words)));
    lines.push(format!("COPY clippy.toml {} /work/", input.settings_file));
    for root in path_crate_roots(input.path_crates) {
        lines.push(format!(
            "COPY --chown=1000:1000 package/{root} {IMAGE_PACKAGE_ROOT}/{root}"
        ));
    }
    let mut path_touched: Vec<String> = Vec::new();
    for crate_directory in input.path_crates {
        path_touched.push(format!("{IMAGE_PACKAGE_ROOT}/{crate_directory}"));
    }
    lines.push(touched_cargo_run(&path_touched, &compile_words));
    lines.push(format!(
        "COPY --chown=1000:1000 package/{SUBJECT_CRATE} {IMAGE_PACKAGE_ROOT}/{SUBJECT_CRATE}"
    ));
    let subject_touched: Vec<String> = vec![
        format!("{IMAGE_PACKAGE_ROOT}/{SUBJECT_CRATE}/src"),
        format!("{IMAGE_PACKAGE_ROOT}/{SUBJECT_CRATE}/README.md"),
    ];
    lines.push(touched_cargo_run(&subject_touched, &compile_words));
    lines.push(String::new());
    return lines.join("\n");
}

/// Sidecar tests for the generated Containerfile text.
#[cfg(test)]
#[path = "container_image_containerfile_tests.rs"]
mod tests;
