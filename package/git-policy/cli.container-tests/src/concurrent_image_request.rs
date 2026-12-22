//! What:
//!  The typed request and rendered text of the concurrent end-to-end image runner.
//! Why:
//!  The actions share environment,
//!  working folder,
//!  repository layout and consumer choice as one record,
//!  and the native Containerfile text has one renderer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // nativeImage = `localhost/cli-git-concurrent-e2e-native:${...}`;
//! // [...Containerfile lines].join('\n');
//! ```

/// Import the ordered environment map.
///
/// What:
///     `BTreeMap` stores environment names in key order;
///     its sibling `HashMap` has no deterministic iteration order.
/// Why:
///     image tags and suite selection values come from an injected environment map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env
/// ```
use std::collections::BTreeMap;

/// Import borrowed path type for the working folder.
///
/// What:
///     `Path` borrows the working directory;
///     its sibling `PathBuf` would take ownership from the caller.
/// Why:
///     the request lends the working folder to each action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.cwd()
/// ```
use std::path::Path;

/// Import the clock trait.
///
/// What:
///     `ConcurrentImageClock` supplies the base action's elapsed readings;
///     its sibling `Instant` is not injectable.
/// Why:
///     the request carries the clock seam through dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now()
/// ```
use crate::concurrent_image_clock::ConcurrentImageClock;

/// Import the repository layout record.
///
/// What:
///     `TestBaseLocations` locates Containerfiles,
///     lock files and the scratch base;
///     its sibling hardcoded paths would not follow a disposable mirror.
/// Why:
///     base and image actions read the checkout or mirror through this layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // resolve(import.meta.dirname, ...)
/// ```
use crate::gate_checks_test_base_layers::TestBaseLocations;

/// Environment variable naming a concurrent worktree's image tag.
///
/// What:
///  sets the suffix of the native image reference when present.
/// Why:
///  concurrent worktrees set it so one snapshot never runs another's image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'GIT_POLICY_NATIVE_IMAGE_TAG'
/// ```
const IMAGE_TAG_VARIABLE: &str = "GIT_POLICY_NATIVE_IMAGE_TAG";
/// Image tag used when the variable is absent.
///
/// What:
///  the captured default `development`.
/// Why:
///  the local image name has one deterministic default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'development'
/// ```
const DEFAULT_IMAGE_TAG: &str = "development";
/// Repository of the native suite image.
///
/// What:
///  the local repository prefix the runner tags and runs.
/// Why:
///  the image name must match the captured local image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'localhost/cli-git-concurrent-e2e-native'
/// ```
const NATIVE_IMAGE_REPOSITORY: &str = "localhost/cli-git-concurrent-e2e-native";
/// Program the existing TypeScript consumer runs inside the image.
///
/// What:
///  names the executable that starts the TypeScript entry.
/// Why:
///  the default consumer command stays byte-compatible with the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'node'
/// ```
const CONSUMER_PROGRAM: &str = "node";
/// Script the existing TypeScript consumer runs inside the image.
///
/// What:
///  names the mounted script path inside the suite container.
/// Why:
///  the default consumer command stays byte-compatible with the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '/fixture/e2e/concurrent-e2e-consumer.ts'
/// ```
const CONSUMER_ENTRY: &str = "/fixture/e2e/concurrent-e2e-consumer.ts";

/// The command that starts the suite consumer inside the native image.
///
/// What:
///  selects the existing Node TypeScript entry by default,
///  or a follow-up Rust consumer program and arguments;
///  its sibling a hardcoded trailing word list would force a runner rewrite for that follow-up.
/// Why:
///  the coordinator can select a Rust consumer without changing the run action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Consumer = { kind: 'typescript' } | { kind: 'rust'; program: string; arguments: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConcurrentSuiteConsumer {
    /// The existing Node entry at `/fixture/e2e/concurrent-e2e-consumer.ts`.
    TypeScriptEntry,
    /// A replacement consumer program and its trailing arguments.
    RustEntry {
        /// Program executable inside the image.
        program: String,
        /// Arguments passed after the program.
        arguments: Vec<String>,
    },
}

/// Default to the existing TypeScript consumer.
impl Default for ConcurrentSuiteConsumer {
    /// Answer the existing Node entry.
    fn default() -> Self {
        return Self::TypeScriptEntry;
    }
}

/// Methods that spell the consumer command arguments.
impl ConcurrentSuiteConsumer {
    /// Return the program and arguments appended after the image name.
    ///
    /// What:
    ///  returns the captured Node pair for the TypeScript entry or the stated Rust pair;
    ///  its sibling returning only a program would drop required arguments.
    /// Why:
    ///  the podman run argument array ends with this command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ['node', '/fixture/e2e/concurrent-e2e-consumer.ts']
    /// ```
    pub fn command_arguments(&self) -> Vec<String> {
        return match self {
            Self::TypeScriptEntry => vec![
                String::from(CONSUMER_PROGRAM),
                String::from(CONSUMER_ENTRY),
            ],
            Self::RustEntry {
                program,
                arguments,
            } => {
                let mut words: Vec<String> = vec![program.clone()];
                words.extend(arguments.iter().cloned());
                words
            }
        };
    }
}

/// Typed inputs shared by every action.
///
/// What:
///  carries the injected environment,
///  working folder,
///  repository layout,
///  consumer choice and clock;
///  its sibling a long parameter list would let callers swap paths for environments.
/// Why:
///  one request record is passed through parsing and dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Request = { environment; workingDirectory; locations; consumer; clock };
/// ```
#[derive(Clone)]
pub struct ConcurrentImageRequest<'context> {
    /// Environment read for tags and forwarded suite selections.
    pub environment: &'context BTreeMap<String, String>,
    /// Working folder of child commands and relative volume resolution.
    pub working_directory: &'context Path,
    /// Repository layout locating Containerfiles and lock files.
    pub locations: &'context TestBaseLocations,
    /// Consumer command appended to the suite run.
    pub consumer: ConcurrentSuiteConsumer,
    /// Monotonic clock the base action measures with.
    pub clock: &'context dyn ConcurrentImageClock,
}

/// Build the local image reference from the environment tag.
///
/// What:
///  returns `localhost/cli-git-concurrent-e2e-native:<tag>` where an absent variable uses `development`;
///  its sibling treating an empty value as absent would differ from the TypeScript nullish fallback.
/// Why:
///  build and run name the same image tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `localhost/cli-git-concurrent-e2e-native:${process.env.GIT_POLICY_NATIVE_IMAGE_TAG ?? 'development'}`
/// ```
pub fn native_image_reference(environment: &BTreeMap<String, String>) -> String {
    let tag: String = match environment.get(IMAGE_TAG_VARIABLE) {
        Some(value) => value.clone(),
        None => String::from(DEFAULT_IMAGE_TAG),
    };
    return format!("{NATIVE_IMAGE_REPOSITORY}:{tag}");
}

/// Render the two-stage native image Containerfile.
///
/// What:
///  joins the captured compile and run stages with the job count and image IDs;
///  its sibling a line list per action would let the text drift from the capture.
/// Why:
///  the native image build reads these exact lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...template lines].join('\n')
/// ```
pub fn native_image_containerfile(
    compile_base_id: &str,
    end_to_end_base_id: &str,
    jobs: u64,
    compiled_catalog: bool,
) -> String {
    let mut lines = vec![
        format!("FROM {compile_base_id} AS compile"),
        String::from("COPY package /work/package"),
        String::from("COPY vendor /work/vendor"),
        String::from("COPY cargo-config /work/.cargo"),
        format!("ENV CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS={jobs} CARGO_INCREMENTAL=0"),
        String::from("WORKDIR /work/package/git-policy/cli"),
        String::from(
            "RUN [\"cargo\", \"build\", \"--offline\", \"--locked\", \"--release\", \"--features\", \"test-only-switches\", \"--bin\", \"monochromatic-git-policy-cli\"]",
        ),
    ];
    if compiled_catalog {
        crate::concurrent_image_programs::compile_suite(&mut lines);
    }
    lines.extend([
        String::new(),
        format!("FROM {end_to_end_base_id}"),
        String::from("RUN [\"mkdir\", \"--parents\", \"/opt/native/bin\"]"),
        String::from(
            "COPY --from=compile /work/package/git-policy/cli/target/release/monochromatic-git-policy-cli /opt/native/monochromatic-git-policy-cli",
        ),
        String::from(
            "RUN [\"ln\", \"--symbolic\", \"/opt/native/monochromatic-git-policy-cli\", \"/opt/native/bin/git\"]",
        ),
        String::from(
            "RUN [\"sh\", \"-c\", \"! ldd /opt/native/monochromatic-git-policy-cli 2>&1 | grep --quiet 'not found'\"]",
        ),
    ]);
    if compiled_catalog {
        crate::concurrent_image_programs::install_suite(&mut lines);
    }
    lines.push(String::new());
    return lines.join("\n");
}
