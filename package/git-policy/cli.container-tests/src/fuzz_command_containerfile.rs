//! What:
//!  The generated Containerfiles,
//!  JSON command array and vendored Cargo source configuration of the fuzz campaign.
//! Why:
//!  The build and run images take their base only from the resolver argument,
//!  the run image creates one artifact directory per registered target,
//!  and the vendored configuration must point at `/work/vendor` inside the build image.
//!  Captured from `package/git-policy/cli.fuzz/bin/fuzz-build.ts` and `container.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // baseImageInstructions(); refusePinnedContainerfile({ containerfile, text }); JSON.stringify(array);
//! ```

/// Import the existing base image instruction lines and pinned-Containerfile guard.
use crate::container_image_base_image_names::{
    base_image_instructions,
    refuse_pinned_containerfile,
};
/// Import the typed refusal.
use crate::fuzz_command_error::FuzzCommandError;
/// Import the nextest install lines.
use crate::fuzz_command_nextest::nextest_copy_lines;
/// Import the registered target table.
use crate::fuzz_options_targets::TARGETS;
/// Import the shared default container limits and parallel job count.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    default_container_limits,
    parallel_jobs,
};
/// Import path type for the vendored folder.
use std::path::Path;

/// What:
///  Render a string array as compact JSON matching `JSON.stringify(array)`.
/// Why:
///  The run Containerfile writes its artifact-directory command as one JSON array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(['mkdir', '--parents', ...targets.map((target) => `/fuzz/artifacts/${target.name}`)]);
/// ```
pub fn command_json(arguments: &[String]) -> String {
    return serde_json::to_string(arguments)
        .expect("a string array always serializes to compact JSON");
}

/// What:
///  Refuse a Containerfile whose base instructions pin an image.
/// Why:
///  Both generated Containerfiles must pass the captured base rule before podman reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refusePinnedContainerfile({ containerfile, text });
/// ```
pub fn refuse_containerfile(
    containerfile: &str,
    text: &str,
) -> Result<(), FuzzCommandError> {
    refuse_pinned_containerfile(containerfile, text)?;
    return Ok(());
}

/// What:
///  Generate the build image Containerfile text.
/// Why:
///  The build image receives the wrapper snapshot,
///  vendored sources,
///  toolchain mounting rules and the cargo-fuzz and cargo-nextest executables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = [...baseImageInstructions(), ..., `ENV CARGO_BUILD_JOBS=${parallelJobs(defaultContainerLimits)} ...`, ''].join('\n');
/// ```
pub fn build_image_containerfile_text() -> String {
    let jobs: u64 = parallel_jobs(&default_container_limits());
    let mut lines: Vec<String> = Vec::<String>::new();
    lines.push(String::from(
        "# The base is the CachyOS image the resolver names on its latest tag; the compiler is a separate read-only input.",
    ));
    lines.extend(base_image_instructions());
    lines.push(String::from(
        "# libfuzzer-sys compiles its bundled C++ with the cc crate and links libstdc++ (its build.rs: build.cpp(true) and",
    ));
    lines.push(String::from(
        "# build.std(\"c++17\")), and rustc links through cc; the CachyOS image already carries gcc, g++, make and ld, so",
    ));
    lines.push(String::from(
        "# nothing is installed here and the whole build stays offline.",
    ));
    lines.push(String::from(
        "# The mounted nightly toolchain comes first on PATH, and this check needs that PATH too: the copied cargo-fuzz",
    ));
    lines.push(String::from(
        "# lives in /usr/local/cargo/bin, which no base image keeps on its own PATH.",
    ));
    lines.push(String::from(
        "ENV PATH=\"/toolchain/bin:/usr/local/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin\"",
    ));
    lines.push(String::from(
        "ENV RUSTC=\"/toolchain/bin/rustc\" RUSTDOC=\"/toolchain/bin/rustdoc\"",
    ));
    lines.push(String::from("COPY package /work/package"));
    lines.push(String::from("COPY vendor /work/vendor"));
    lines.push(String::from("COPY .cargo /work/.cargo"));
    lines.push(String::from(
        "COPY cargo-fuzz /usr/local/cargo/bin/cargo-fuzz",
    ));
    lines.push(String::from("RUN [\"cargo-fuzz\", \"--version\"]"));
    lines.extend(nextest_copy_lines());
    lines.push(String::from("WORKDIR /work/package/git-policy/cli.fuzz"));
    lines.push(format!(
        "ENV CARGO_BUILD_JOBS={jobs} CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0"
    ));
    lines.push(String::new());
    return lines.join("\n");
}

/// What:
///  Generate the run image Containerfile text.
/// Why:
///  The run image holds only the instrumented binaries,
///  seed corpus,
///  dictionaries and empty artifact directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = ['# Fuzz execution has no compiler, registry, repository, home, or credential mounts.', ...baseImageInstructions(), 'COPY bin /fuzz/bin', 'COPY corpus /fuzz/corpus', 'COPY dictionary /fuzz/dictionary', `RUN ${JSON.stringify(['mkdir', '--parents', ...targets.map((target) => `/fuzz/artifacts/${target.name}`)])}`, 'WORKDIR /fuzz', ''].join('\n');
/// ```
pub fn run_image_containerfile_text() -> String {
    let mut directory_command: Vec<String> = vec![
        String::from("mkdir"),
        String::from("--parents"),
    ];
    for target in TARGETS {
        directory_command.push(format!("/fuzz/artifacts/{}", target.name));
    }
    let mut lines: Vec<String> = Vec::<String>::new();
    lines.push(String::from(
        "# Fuzz execution has no compiler, registry, repository, home, or credential mounts.",
    ));
    lines.extend(base_image_instructions());
    lines.push(String::from("COPY bin /fuzz/bin"));
    lines.push(String::from("COPY corpus /fuzz/corpus"));
    lines.push(String::from("COPY dictionary /fuzz/dictionary"));
    lines.push(format!("RUN {}", command_json(directory_command.as_slice())));
    lines.push(String::from("WORKDIR /fuzz"));
    lines.push(String::new());
    return lines.join("\n");
}

/// What:
///  Rewrite a `cargo vendor` configuration to point at the build image's `/work/vendor`.
/// Why:
///  The host context path printed by Cargo must become the container path before writing `.cargo/config.toml`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const config = vendor.stdout.replaceAll(JSON.stringify(join(context, 'vendor')), '"/work/vendor"');
/// if (!config.includes('directory = "/work/vendor"')) throw new NativeVerificationError('Cargo vendor did not emit the expected source directory mapping.');
/// ```
pub fn vendored_config(
    context: &Path,
    cargo_output: &str,
) -> Result<String, FuzzCommandError> {
    let vendor_path = context.join("vendor");
    let path_text: String = vendor_path.to_string_lossy().into_owned();
    let needle: String = serde_json::to_string(path_text.as_str())
        .expect("a path string always serializes to JSON");
    let config: String = cargo_output.replace(needle.as_str(), "\"/work/vendor\"");
    if !config.contains("directory = \"/work/vendor\"") {
        return Err(FuzzCommandError::native(String::from(
            "Cargo vendor did not emit the expected source directory mapping.",
        )));
    }
    return Ok(config);
}
