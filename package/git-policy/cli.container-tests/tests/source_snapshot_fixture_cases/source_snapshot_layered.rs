//! What:
//!  Replays the captured layered build lines and dependency stand-in cases.
//! Why:
//!  The dependency layer must write exact stand-ins,
//!  keep manifest bytes and modes,
//!  reject targets outside the crate and refuse malformed Cargo metadata.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import './native-layered-build.unit.test.ts';
//! ```

use git_policy_cli_container_tests::source_snapshot_layered::{
    IMAGE_PACKAGE_ROOT,
    IMAGE_ROOT_DIRECTORY,
    builder_prelude_lines,
    touched_cargo_run,
    write_dependency_stubs_with_program,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use serde_json::Value;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::time::{
    Duration,
    SystemTime,
};

use crate::source_snapshot_support::{
    array,
    assert_outcome,
    field,
    invocation_of,
    mkdir_mode,
    object,
    path_text,
    read_fixture,
    scratch_dir,
    string,
    string_array,
    strings,
    tree_manifest,
    write_fake_cargo,
    write_mode,
};

fn named_case<'a>(
    fixture: &'a Value,
    name: &str,
) -> &'a Value {
    for case in array(field(fixture, "cases")) {
        if string(field(case, "name")) == name {
            return case;
        }
    }
    panic!("fixture case {name} exists");
}

fn materialize_layered_crate(root: &Path) {
    let real: PathBuf = root.join("package/fixture/crate");
    for directory in ["src", "tests", "examples", "benches"] {
        mkdir_mode(&real.join(directory), 0o755);
    }
    write_mode(
        &real.join("Cargo.toml"),
        "[package]\nname = \"layered-fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        0o640,
    );
    write_mode(&real.join("Cargo.lock"), "# fixture lock\n", 0o600);
    write_mode(&real.join("src/root.rs"), "pub fn real_item() {}\n", 0o644);
    write_mode(
        &real.join("src/entry.rs"),
        "fn main() { real_item(); }\n",
        0o644,
    );
    write_mode(&real.join("src/second.rs"), "pub fn second() {}\n", 0o644);
    write_mode(
        &real.join("tests/probe.rs"),
        "#[test]\nfn probe() {}\n",
        0o644,
    );
    write_mode(&real.join("examples/demo.rs"), "fn main() {}\n", 0o644);
    write_mode(&real.join("benches/bench.rs"), "fn main() {}\n", 0o644);
    write_mode(&real.join("build.rs"), "fn main() {}\n", 0o644);
}

#[test]
fn layered_build_lines_match_captured_vectors() {
    let fixture: Value = read_fixture("layered.json");
    assert_eq!(
        IMAGE_ROOT_DIRECTORY,
        string(field(&fixture, "imageRootDirectory"))
    );
    assert_eq!(
        IMAGE_PACKAGE_ROOT,
        string(field(&fixture, "imagePackageRoot"))
    );
    for test_case in array(field(&fixture, "builderPreludeLines")) {
        let input: &Value = field(test_case, "input");
        let actual: Vec<String> = builder_prelude_lines(
            field(input, "environment")
                .as_str()
                .expect("environment is text"),
        );
        assert_eq!(actual, strings(field(test_case, "output")));
    }
    for test_case in array(field(&fixture, "touchedCargoRun")) {
        let input: &Value = field(test_case, "input");
        let paths: Vec<String> = strings(field(input, "touchedPaths"));
        let arguments: Vec<String> = strings(field(input, "cargoArguments"));
        let actual: String = touched_cargo_run(paths.as_slice(), arguments.as_slice());
        assert_eq!(actual, string(field(test_case, "output")));
    }
}

#[test]
fn dependency_stub_cases_match_captured_trees_and_refusals() {
    let fixture: Value = read_fixture("layered.json");
    let case_names: Vec<String> = array(field(&fixture, "cases"))
        .iter()
        .map(|case| return string(field(case, "name")))
        .collect();
    for name in case_names {
        let case: &Value = named_case(&fixture, name.as_str());
        let scratch = scratch_dir("source-snapshot-layered-");
        let root: PathBuf = scratch.path().to_path_buf();
        materialize_layered_crate(&root);
        let real: PathBuf = root.join("package/fixture/crate");
        let metadata_text: String = match name.as_str() {
            "dependency-stubs-success" => {
                let document: Value = object(vec![(
                    "packages",
                    Value::Array(vec![object(vec![(
                        "targets",
                        Value::Array(vec![
                            metadata_target_for("lib", real.join("src/root.rs").as_path()),
                            metadata_target_for("bin", real.join("src/entry.rs").as_path()),
                            metadata_target_for("test", real.join("tests/probe.rs").as_path()),
                            metadata_target_for("custom-build", real.join("build.rs").as_path()),
                            metadata_target_for("example", real.join("examples/demo.rs").as_path()),
                            metadata_target_for_kinds(
                                &["rlib", "lib"],
                                real.join("src/second.rs").as_path(),
                            ),
                        ]),
                    )])]),
                )]);
                serde_json::to_string(&document).expect("metadata serializes")
            }
            "target-outside-crate-refusal" => {
                let document: Value = object(vec![(
                    "packages",
                    Value::Array(vec![object(vec![(
                        "targets",
                        Value::Array(vec![metadata_target_for(
                            "lib",
                            root.join("outside/root.rs").as_path(),
                        )]),
                    )])]),
                )]);
                serde_json::to_string(&document).expect("metadata serializes")
            }
            "unsupported-target-kind-refusal" => {
                let document: Value = object(vec![(
                    "packages",
                    Value::Array(vec![object(vec![(
                        "targets",
                        Value::Array(vec![metadata_target_for(
                            "bench",
                            real.join("benches/probe.rs").as_path(),
                        )]),
                    )])]),
                )]);
                serde_json::to_string(&document).expect("metadata serializes")
            }
            "metadata-null-refusal" => String::from("null"),
            "metadata-array-without-packages-refusal" => String::from("[]"),
            "metadata-missing-packages-refusal" => String::from("{}"),
            "metadata-package-not-object-refusal" => String::from("{\"packages\":[1]}"),
            "metadata-package-without-targets-refusal" => String::from("{\"packages\":[{}]}"),
            "metadata-target-without-kind-and-source-refusal" => {
                String::from("{\"packages\":[{\"targets\":[{\"kind\":[\"lib\"]}]}]}")
            }
            "metadata-target-kind-not-string-list-refusal" => String::from(
                "{\"packages\":[{\"targets\":[{\"kind\":\"lib\",\"src_path\":\"x\"}]}]}",
            ),
            _ => String::new(),
        };
        let (stdout, stderr, status, start_failure): (String, &str, u8, bool) = match name.as_str()
        {
            "cargo-metadata-nonzero-refusal" => {
                (String::new(), "error: no package found\n", 1, false)
            }
            "cargo-metadata-start-refusal" => (String::new(), "", 0, true),
            _ => (metadata_text, "", 0, false),
        };
        let program_dir: PathBuf = root.join("program");
        let program: PathBuf = if start_failure {
            root.join("missing-cargo")
        } else {
            write_fake_cargo(&program_dir, stdout.as_str(), stderr, status)
        };
        let result = write_dependency_stubs_with_program(
            root.as_path(),
            &[String::from("fixture/crate")],
            root.as_path(),
            program.as_path(),
        );
        assert_outcome(field(case, "outcome"), result, root.as_path());
        assert_eq!(
            invocation_of(&program_dir, root.as_path()),
            *field(case, "invocation"),
            "{name} invocation"
        );
        let stub: PathBuf = root.join("image-root/package/fixture/crate");
        assert_eq!(
            tree_manifest(&stub),
            *field(case, "stubTree"),
            "{name} stub tree"
        );
    }
}

fn metadata_target_for(
    kind: &str,
    source_path: &std::path::Path,
) -> Value {
    return metadata_target_for_kinds(&[kind], source_path);
}

fn metadata_target_for_kinds(
    kinds: &[&str],
    source_path: &std::path::Path,
) -> Value {
    let words: Vec<String> = kinds.iter().map(|word| return word.to_string()).collect();
    return object(vec![
        ("kind", string_array(words.as_slice())),
        ("src_path", Value::String(path_text(source_path))),
    ]);
}

/// What:
///  Writes a small crate with a real lockfile,
///  builds its stand-in tree with the real `cargo metadata`,
///  and runs `cargo check` over the stand-ins alone.
/// Why:
///  The captured tree bytes must also be a crate Cargo resolves and checks,
///  not only match a manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeDependencyStubs({ treeRoot: root.path, crates: ['fixture/crate'] });
/// await runCommand({ command: 'cargo', args: ['check', '--offline', '--locked', '--lib', '--bins', '--manifest-path', join(stub, 'Cargo.toml')] });
/// ```
#[test]
fn dependency_stubs_alone_let_cargo_check_the_crate() {
    let scratch = scratch_dir("source-snapshot-layered-cargo-check-");
    let root: PathBuf = scratch.path().to_path_buf();
    let real: PathBuf = root.join("package/fixture/crate");
    mkdir_mode(&real.join("src"), 0o755);
    mkdir_mode(&real.join("tests"), 0o755);
    // What: The manifest declares lib, bin, test and build targets inside an empty workspace.
    // Why:  They are the target kinds a stand-in is written for, and the workspace stops Cargo finding an outer one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(join(real, 'Cargo.toml'), '[package] ... [workspace]');
    // ```
    write_mode(
        &real.join("Cargo.toml"),
        "[package]\nname = \"layered-fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[lib]\npath = \"src/root.rs\"\n[[bin]]\nname = \"entry\"\npath = \"src/entry.rs\"\n[[test]]\nname = \"probe\"\npath = \"tests/probe.rs\"\n[workspace]\n",
        0o644,
    );
    write_mode(&real.join("src/root.rs"), "pub fn real_item() {}\n", 0o644);
    write_mode(
        &real.join("src/entry.rs"),
        "fn main() { layered_fixture::real_item(); }\n",
        0o644,
    );
    write_mode(
        &real.join("tests/probe.rs"),
        "#[test]\nfn uses_real() { layered_fixture::real_item(); }\n",
        0o644,
    );
    write_mode(&real.join("build.rs"), "fn main() {}\n", 0o644);
    // What: `generate-lockfile --offline` writes the lock the locked metadata and check calls need.
    // Why:  Cargo's own lockfile is the only one `--locked` accepts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runCommand({ command: 'cargo', args: ['generate-lockfile', '--offline', '--manifest-path', join(real, 'Cargo.toml')] });
    // ```
    let mut generate: Command = Command::new("cargo");
    generate
        .arg("generate-lockfile")
        .arg("--offline")
        .arg("--manifest-path")
        .arg(real.join("Cargo.toml"));
    generate.env_remove("CARGO_TARGET_DIR");
    generate.stdin(std::process::Stdio::null());
    let generated = output_of_within_bound(&mut generate, Duration::from_secs(60))
        .expect("cargo generate-lockfile starts");
    assert!(
        generated.status.success(),
        "cargo generate-lockfile exits zero: {}",
        String::from_utf8_lossy(generated.stderr.as_slice())
    );
    let result = write_dependency_stubs_with_program(
        root.as_path(),
        &[String::from("fixture/crate")],
        root.as_path(),
        Path::new("cargo"),
    );
    assert!(
        result.is_ok(),
        "stand-ins are written from real cargo metadata: {:?}",
        result.err()
    );
    let stub: PathBuf = root.join("image-root/package/fixture/crate");
    assert_eq!(
        std::fs::read_to_string(stub.join("src/root.rs")).expect("stub lib reads"),
        ""
    );
    assert_eq!(
        std::fs::read_to_string(stub.join("src/entry.rs")).expect("stub bin reads"),
        "fn main() {}\n"
    );
    // What: `cargo check` over the stand-in tree alone.
    // Why:  Missing or malformed stand-ins would fail here even when the captured tree bytes match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runCommand({ command: 'cargo', args: ['check', '--offline', '--locked', '--lib', '--bins', '--manifest-path', join(stub, 'Cargo.toml')] });
    // ```
    let mut check: Command = Command::new("cargo");
    check
        .arg("check")
        .arg("--offline")
        .arg("--locked")
        .arg("--lib")
        .arg("--bins")
        .arg("--manifest-path")
        .arg(stub.join("Cargo.toml"));
    check.env_remove("CARGO_TARGET_DIR");
    // What: Cargo builds in a folder of this test's own scratch.
    // Why:  Cargo locks its build folder, and the one the caller of the tests names is shared with other builds:
    //       the check would wait there until those end. It also leaves nothing in the account's build cache.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const env = { ...process.env, CARGO_BUILD_BUILD_DIR: join(root.path, 'build-folder-of-the-check') };
    // ```
    check.env(
        "CARGO_BUILD_BUILD_DIR",
        root.join("build-folder-of-the-check"),
    );
    check.current_dir(root.as_path());
    check.stdin(std::process::Stdio::null());
    let checked =
        output_of_within_bound(&mut check, Duration::from_secs(60)).expect("cargo check starts");
    assert!(
        checked.status.success(),
        "the stand-ins alone let cargo check the crate: {}",
        String::from_utf8_lossy(checked.stderr.as_slice())
    );
}

#[test]
fn touched_cargo_run_touches_sources_and_passes_arguments_unchanged() {
    let scratch = scratch_dir("source-snapshot-touched-run-");
    let root: PathBuf = scratch.path().to_path_buf();
    let sources: PathBuf = root.join("it's sources");
    mkdir_mode(&sources, 0o755);
    let source_file: PathBuf = sources.join("lib.rs");
    write_mode(&source_file, "", 0o644);
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(&source_file)
        .expect("source file opens for timestamp");
    file.set_modified(SystemTime::UNIX_EPOCH)
        .expect("old modification time is set");
    let program_dir: PathBuf = root.join("program");
    let _program: PathBuf = write_fake_cargo(&program_dir, "", "", 0);
    std::fs::copy(program_dir.join("outcome.json"), root.join("outcome.json"))
        .expect("probe outcome is copied to the working directory");
    let cargo_arguments: Vec<String> = vec![
        String::from("nextest"),
        String::from("two words"),
        String::from("it's"),
        String::from("$(not-run)"),
    ];
    let instruction: String = touched_cargo_run(&[path_text(&sources)], cargo_arguments.as_slice());
    assert!(instruction.starts_with("RUN "));
    let program_arguments: Vec<String> = serde_json::from_str(&instruction["RUN ".len()..])
        .expect("RUN carries a JSON argument array");
    let mut command: Command = Command::new(&program_arguments[0]);
    command.args(&program_arguments[1..]);
    command.current_dir(root.as_path());
    command.env("PATH", format!("{}:/usr/bin:/bin", path_text(&program_dir)));
    let done = output_of_within_bound(&mut command, Duration::from_secs(60))
        .expect("the generated RUN step starts");
    assert!(done.status.success(), "RUN step exited {:?}", done.status);
    let invocation: Value = invocation_of(root.as_path(), root.as_path());
    assert_eq!(
        strings(field(&invocation, "args")),
        cargo_arguments,
        "Cargo receives the arguments unchanged"
    );
    let modified = std::fs::metadata(&source_file)
        .expect("source metadata is readable")
        .modified()
        .expect("source modification time is readable");
    assert!(
        modified > SystemTime::UNIX_EPOCH,
        "the source file was touched"
    );
}
