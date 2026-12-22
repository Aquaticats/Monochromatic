//! What:
//!  Resolves the CachyOS base image for this host's CPU level.
//! Why:
//!  `native-fuzz-base-image.ts` calls the shared TypeScript resolver and
//!  `native-test-base-the-base-image.ts` asks it through the `cachyos-image` command.
//!  No Rust copy of that resolver exists yet,
//!  so this module exposes an injectable resolver and reads the glibc loader report directly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { resolveBaseImage, detectCachyosLevel, readLoaderOutput } from '@monochromatic-dev/test-harness-core-matrix/ts/cachyos-image.ts';
//! ```

/// Import the base image error type.
///
/// What:
///     `BaseImageCommandError` keeps the resolver's class names and sentences;
///     its sibling a plain string loses the loader versus Alpine distinction.
/// Why:
///     the resolver falls back to the plain image only for a missing loader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LoaderUnavailableError, NoAlpineVariantError } from './cachyos-image.ts';
/// ```
use crate::base_image_command_error::BaseImageCommandError;
/// Import the one-shot command runner for the loader query.
///
/// What:
///     `CommandRequest` and `run_command` run the glibc loader with captured output;
///     their sibling `Command::output` bypasses the shared process library.
/// Why:
///     even the loader query runs under the group's process control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommand } from './native-verification-process.ts';
/// ```
use crate::base_image_command_process::{
    CommandRequest,
    run_command,
};
/// Import the shared CachyOS image constants.
///
/// What:
///     the four references and the plain image name come from the captured constants module;
///     its siblings the raw literals would duplicate spellings.
/// Why:
///     resolver output and naming checks read one table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CACHYOS_IMAGE_BY_LEVEL, ALPINE_IMAGE } from '@monochromatic-dev/test-harness-core-matrix/ts/cachyos-image.ts';
/// ```
use crate::container_image_base_image_constants::{
    CACHYOS_IMAGE_PLAIN,
    CACHYOS_IMAGE_V3,
    CACHYOS_IMAGE_V4,
};
/// Import ECMAScript whitespace trimming for the loader report lines.
///
/// What:
///     `trim_javascript_whitespace` removes the whitespace `String.prototype.trim` removes;
///     its sibling `str::trim` differs on U+0085 and U+FEFF.
/// Why:
///     the captured detector trims each loader line with JavaScript rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line.trim()
/// ```
use crate::rented_options_javascript_text::trim_javascript_whitespace;
/// Import the duration type for the loader query bound.
///
/// What:
///     `Duration` is a time span;
///     its sibling `u64` would not say milliseconds versus seconds.
/// Why:
///     the captured loader query has a ten-second bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// timeout: 10_000
/// ```
use std::time::Duration;

/// What:
///  The Alpine image the shared resolver returns for an Alpine variant on another architecture.
/// Why:
///  The resolver's public surface names this fallback even though this group asks for no Alpine variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALPINE_IMAGE = 'docker.io/library/alpine:latest';
/// ```
pub const ALPINE_IMAGE: &str = "docker.io/library/alpine:latest";
/// What:
///  The loader paths the resolver tries in order.
/// Why:
///  `/lib64` is Fedora,
///  Ubuntu,
///  Debian and Arch,
///  while `/lib` is the CachyOS installer script's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOADER_PATHS = ['/lib64/ld-linux-x86-64.so.2', '/lib/ld-linux-x86-64.so.2'];
/// ```
const LOADER_PATHS: [&str; 2] = [
    "/lib64/ld-linux-x86-64.so.2",
    "/lib/ld-linux-x86-64.so.2",
];
/// What:
///  The suffix a loader line carries when that x86-64 level is supported and searched.
/// Why:
///  The detector matches the CachyOS installer's supported-level rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUPPORTED_SUFFIX = ' (supported, searched)';
/// ```
const SUPPORTED_SUFFIX: &str = " (supported, searched)";
/// What:
///  The prefix of every x86-64 level line in the loader report.
/// Why:
///  Lines outside this prefix are ignored by the detector.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEVEL_LINE_PREFIX = 'x86-64-v';
/// ```
const LEVEL_LINE_PREFIX: &str = "x86-64-v";
/// What:
///  The ten-second bound on one loader query.
/// Why:
///  `--help` returns at once and a stuck query must still end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOADER_TIMEOUT_MS = 10_000;
/// ```
const LOADER_TIMEOUT_MILLISECONDS: u64 = 10_000;
/// What:
///  The x86-64 level the loader report supports.
/// Why:
///  The chosen level decides the image reference and its reason sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CachyosLevel = 'v4' | 'v3' | 'plain';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CachyosLevel {
    /// Level v4 is supported and searched.
    V4,
    /// Level v3 is supported and searched and v4 is not.
    V3,
    /// The baseline CachyOS image.
    Plain,
}

/// What:
///  The image family a resolution chose.
/// Why:
///  A caller may report the family beside the image and reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BaseImageKind = 'cachyos-v4' | 'cachyos-v3' | 'cachyos' | 'alpine';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaseImageKind {
    /// The x86-64-v4 CachyOS image.
    CachyosV4,
    /// The x86-64-v3 CachyOS image.
    CachyosV3,
    /// The baseline x86-64 CachyOS image.
    Cachyos,
    /// The Alpine fallback for a variant that has one.
    Alpine,
}

/// What:
///  `BaseImageKind` returns the TypeScript word for its kind.
/// Why:
///  Tests and callers compare the captured kind word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolution.kind
/// ```
impl BaseImageKind {
    /// What:
    ///  Returns the literal word of this kind.
    /// Why:
    ///  The resolver result keeps the TypeScript spelling.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.kind;
    /// ```
    pub fn word(self) -> &'static str {
        // What: `match` maps each variant to its literal word.
        // Why:  Callers compare strings without deriving them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (this) { ... }
        // ```
        return match self {
            BaseImageKind::CachyosV4 => "cachyos-v4",
            BaseImageKind::CachyosV3 => "cachyos-v3",
            BaseImageKind::Cachyos => "cachyos",
            BaseImageKind::Alpine => "alpine",
        };
    }
}

/// What:
///  `BaseImageResolution` is the chosen image reference,
///  its family and why it was chosen.
///  Its sibling a bare image string would lose the reason printed beside it.
/// Why:
///  `fuzzBaseImage` prints the reason with the base image line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BaseImageResolution = { image: string; kind: BaseImageKind; reason: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseImageResolution {
    /// Fully qualified unpinned image reference.
    pub image: String,
    /// Image family of the reference.
    pub kind: BaseImageKind,
    /// Why this image was chosen.
    pub reason: String,
}

/// What:
///  `LevelDetection` is a detected CPU level and the reason sentence.
/// Why:
///  Detection and resolution both report the same reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LevelDetection = { level: CachyosLevel; reason: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelDetection {
    /// Highest supported CachyOS level.
    pub level: CachyosLevel,
    /// Why that level was chosen.
    pub reason: String,
}

/// What:
///  Picks the highest CachyOS level a loader report supports.
/// Why:
///  v4 wins over v3 and a report with neither level line picks plain with a distinct reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function detectCachyosLevel(loaderOutput: string): LevelDetection
/// ```
pub fn detect_cachyos_level(loader_output: &str) -> LevelDetection {
    // What: `level_lines` owns the trimmed lines that start with the level prefix.
    // Why:  Only those lines take part in the supported-level check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const levelLines = loaderOutput.split('\n').map(l => l.trim()).filter(l => l.startsWith('x86-64-v'));
    // ```
    let mut level_lines: Vec<&str> = Vec::new();
    // What: `for` visits each line of the loader text.
    // Why:  Each line is trimmed with JavaScript whitespace rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of loaderOutput.split('\n')) { ... }
    // ```
    for line in loader_output.split('\n') {
        // What: `trimmed` borrows the line without ECMAScript surrounding whitespace.
        // Why:  The prefix test uses the trimmed text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trimmed = line.trim();
        // ```
        let trimmed: &str = trim_javascript_whitespace(line);
        // What: `if` keeps only level lines.
        // Why:  Other loader lines say nothing about supported levels.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (trimmed.startsWith(LEVEL_LINE_PREFIX)) levelLines.push(trimmed);
        // ```
        if trimmed.starts_with(LEVEL_LINE_PREFIX) {
            // What: `.push` stores the borrowed trimmed line.
            // Why:  The lines are read again below for the supported suffix.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // levelLines.push(trimmed);
            // ```
            level_lines.push(trimmed);
        }
    }
    // What: `supports_v4` records whether the v4 line ends in the supported suffix.
    // Why:  v4 is the first choice when supported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const supportsV4 = levelLines.some(l => l.endsWith(SUPPORTED_SUFFIX) && l.slice(0, -SUPPORTED_SUFFIX.length) === 'x86-64-v4');
    // ```
    let mut supports_v4: bool = false;
    // What: `supports_v3` records whether the v3 line ends in the supported suffix.
    // Why:  v3 is the second choice when v4 is absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const supportsV3 = ...;
    // ```
    let mut supports_v3: bool = false;
    // What: `for` checks every level line for the two supported names.
    // Why:  The detector ignores unsupported lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of levelLines) { ... }
    // ```
    for line in &level_lines {
        // What: `name` is the line without the supported suffix,
        //  or empty when the suffix is absent.
        // Why:  Only a supported line names a level in the supported set.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = line.endsWith(SUPPORTED_SUFFIX) ? line.slice(0, -SUPPORTED_SUFFIX.length) : '';
        // ```
        let name: &str = line
            .strip_suffix(SUPPORTED_SUFFIX)
            .unwrap_or_default();
        // What: `if` records a supported v4 line.
        // Why:  v4 chooses the v4 image.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (name === 'x86-64-v4') supportsV4 = true;
        // ```
        if name == "x86-64-v4" {
            // What: marks v4 supported.
            // Why:  The first check below chooses it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // supportsV4 = true;
            // ```
            supports_v4 = true;
        }
        // What: `if` records a supported v3 line.
        // Why:  v3 chooses the v3 image when v4 is absent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (name === 'x86-64-v3') supportsV3 = true;
        // ```
        if name == "x86-64-v3" {
            // What: marks v3 supported.
            // Why:  The second check below chooses it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // supportsV3 = true;
            // ```
            supports_v3 = true;
        }
    }
    // What: returns the v4 detection when v4 is supported.
    // Why:  v4 outranks v3.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (supportsV4) return { level: 'v4', reason: 'the loader reports x86-64-v4 (supported, searched)' };
    // ```
    if supports_v4 {
        // What: returns the v4 level with its captured reason.
        // Why:  The reason is user-visible and fixture-compared.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { level: 'v4', reason: 'the loader reports x86-64-v4 (supported, searched)' };
        // ```
        return LevelDetection {
            level: CachyosLevel::V4,
            reason: String::from(
                "the loader reports x86-64-v4 (supported, searched)",
            ),
        };
    }
    // What: returns the v3 detection when v3 is supported.
    // Why:  v3 is the next choice after v4.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (supportsV3) return { level: 'v3', reason: 'the loader reports x86-64-v3 (supported, searched) and not x86-64-v4' };
    // ```
    if supports_v3 {
        // What: returns the v3 level with its captured reason.
        // Why:  The reason names the missing v4 level too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { level: 'v3', reason: 'the loader reports x86-64-v3 (supported, searched) and not x86-64-v4' };
        // ```
        return LevelDetection {
            level: CachyosLevel::V3,
            reason: String::from(
                "the loader reports x86-64-v3 (supported, searched) and not x86-64-v4",
            ),
        };
    }
    // What: `reason` distinguishes a report with level lines from one with none.
    // Why:  The plain choice says which of the two shapes the loader printed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reason = levelLines.length > 0 ? 'the loader lists x86-64 levels but reports neither v4 nor v3 as supported and searched' : 'the loader printed no x86-64 level lines';
    // ```
    let reason: &str = match level_lines.is_empty() {
        false => {
            "the loader lists x86-64 levels but reports neither v4 nor v3 as supported and searched"
        }
        true => "the loader printed no x86-64 level lines",
    };
    // What: returns the plain level with its reason.
    // Why:  Plain is the fallback for every report without supported v4 or v3.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { level: 'plain', reason };
    // ```
    return LevelDetection {
        level: CachyosLevel::Plain,
        // What: `to_owned` copies the borrowed reason into the owned record.
        // Why:  The caller keeps the reason after this function returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // reason
        // ```
        reason: reason.to_owned(),
    };
}

/// What:
///  Reads the glibc loader's level report or reports both paths' failures.
/// Why:
///  The resolver falls back to the plain image only when no loader answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readLoaderOutput(): Promise<string>
/// ```
pub fn read_loader_output() -> Result<String, BaseImageCommandError> {
    // What: `failures` owns one text per loader path that did not answer.
    // Why:  The error message lists what was tried and why each failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failures: string[] = [];
    // ```
    let mut failures: Vec<String> = Vec::new();
    // What: `for` tries each loader path in order.
    // Why:  The first path that answers supplies the report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const loaderPath of LOADER_PATHS) { ... }
    // ```
    for loader_path in LOADER_PATHS {
        // What: `args` owns the one `--help` word the loader reads.
        // Why:  The command request borrows an owned argument slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const args = ['--help'];
        // ```
        let args: Vec<String> = vec![String::from("--help")];
        // What: `request` describes one captured loader query under its bound.
        // Why:  The one-shot command runner handles start,
        //  capture and the deadline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const request = { command: loaderPath, args, capture: true, deadlineMilliseconds: 10_000 };
        // ```
        let request = CommandRequest {
            program: loader_path,
            args: args.as_slice(),
            capture: true,
            allow_failure: false,
            environment: None,
            deadline: Some(Duration::from_millis(LOADER_TIMEOUT_MILLISECONDS)),
        };
        // What: `match` returns the first report or records this path's failure.
        // Why:  Only after both paths fail does the error leave this function.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { return await runCommand(request).stdout; } catch (error) { failures.push(`${loaderPath}: ${String(error)}`); }
        // ```
        match run_command(&request) {
            Ok(outcome) => {
                // What: returns the loader's captured standard output.
                // Why:  The detector parses exactly those lines.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return run.stdout;
                // ```
                return Ok(outcome.stdout);
            }
            Err(error) => {
                // What: records one path's failure sentence.
                // Why:  The shared error explains why no report exists.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // failures.push(`${loaderPath}: ${String(error)}`);
                // ```
                failures.push(format!("{loader_path}: {}", error.message()));
            }
        }
    }
    // What: returns a LoaderUnavailableError with the joined failures.
    // Why:  The resolver catches this one class and falls back to plain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new LoaderUnavailableError(failures.join('; '));
    // ```
    return Err(BaseImageCommandError::loader_unavailable(format!(
        "No glibc loader produced an x86-64 level report: {}",
        failures.join("; ")
    )));
}

/// What:
///  Maps the Rust architecture word to the Node `process.arch` spelling.
/// Why:
///  The resolver compares `x64` and names any other architecture in its refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.arch
/// ```
pub fn host_architecture_word() -> &'static str {
    // What: `match` maps the two common architectures Node spells differently.
    // Why:  The refusal message and the x64 test use the Node word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return process.arch;
    // ```
    return match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    };
}

/// What:
///  Resolves the base image with injectable architecture and loader reader.
/// Why:
///  Tests cover every CPU level,
///  the missing loader fallback and the non-x86-64 refusal without touching the host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function resolveBaseImage({ imageName, alpineVariant, arch, readLoader }): Promise<BaseImageResolution>
/// ```
pub fn resolve_base_image_with(
    image_name: &str,
    alpine_variant: bool,
    arch: &str,
    read_loader: &mut dyn FnMut() -> Result<String, BaseImageCommandError>
) -> Result<BaseImageResolution, BaseImageCommandError> {
    // What: `if arch != "x64"` handles every non-x86-64 host.
    // Why:  CachyOS images exist for x86-64 only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (arch !== 'x64') { ... }
    // ```
    if arch != "x64" {
        // What: `if !alpine_variant` refuses an image with no Alpine fallback.
        // Why:  A silent fallback to a wrong image is worse than the refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!alpineVariant) throw new NoAlpineVariantError({ imageName, arch });
        // ```
        if !alpine_variant {
            // What: returns the captured NoAlpineVariantError sentence.
            // Why:  The sentence names the image and architecture.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NoAlpineVariantError({ imageName, arch });
            // ```
            return Err(BaseImageCommandError::no_alpine_variant(format!(
                "Cannot build \"{image_name}\" on a \"{arch}\" host: CachyOS publishes images for x86-64 only, and \"{image_name}\" has no Alpine variant to fall back to. Build it on an x86-64 host, or write an Alpine variant of \"{image_name}\" and resolve its base image with alpineVariant set to true."
            )));
        }
        // What: returns the Alpine fallback with its captured reason.
        // Why:  A caller that has an Alpine variant gets that image.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { image: ALPINE_IMAGE, kind: 'alpine', reason: `arch "${arch}" is not x64 and CachyOS publishes x86-64 images only` };
        // ```
        return Ok(BaseImageResolution {
            image: ALPINE_IMAGE.to_owned(),
            kind: BaseImageKind::Alpine,
            reason: format!(
                "arch \"{arch}\" is not x64 and CachyOS publishes x86-64 images only"
            ),
        });
    }
    // What: `report` is the loader output or the reason none exists.
    // Why:  A missing loader falls back to plain while any other failure propagates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let report;
    // try { report = { output: await readLoader(), missing: '' }; }
    // catch (error) { if (!(error instanceof LoaderUnavailableError)) throw error; report = { output: '', missing: error.message }; }
    // ```
    let report: Result<String, BaseImageCommandError> = read_loader();
    // What: `output` holds the loader report when one arrived.
    // Why:  Detection reads this text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = report.output;
    // ```
    let output: String = match report {
        Ok(text) => text,
        Err(error) => {
            // What: `if` propagates any failure other than a missing loader.
            // Why:  Only LoaderUnavailableError is turned into the plain fallback.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!(error instanceof LoaderUnavailableError)) throw error;
            // ```
            if error.name() != "LoaderUnavailableError" {
                // What: returns the non-loader failure unchanged.
                // Why:  A bug in the loader reader must not look like a missing loader.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw error;
                // ```
                return Err(error);
            }
            // What: `missing` borrows the missing-loader sentence.
            // Why:  The plain reason includes it after the unknown-level prefix.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const missing = error.message;
            // ```
            let missing: &str = error.message();
            // What: `reason` builds the plain fallback reason with the missing detail.
            // Why:  The printed reason says why the CPU level is unknown.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const reason = `no glibc loader ran, so the CPU level is unknown (${missing})`;
            // ```
            let reason: String = format!(
                "no glibc loader ran, so the CPU level is unknown ({missing})"
            );
            // What: returns the plain image with the missing-loader reason.
            // Why:  A non-glibc host still builds with the baseline image.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { image: CACHYOS_IMAGE_BY_LEVEL.plain, kind: 'cachyos', reason };
            // ```
            return Ok(BaseImageResolution {
                image: CACHYOS_IMAGE_PLAIN.to_owned(),
                kind: BaseImageKind::Cachyos,
                reason,
            });
        }
    };
    // What: `detection` is the level and reason read from the loader report.
    // Why:  The chosen image follows the detected level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const detection = detectCachyosLevel(output);
    // ```
    let detection: LevelDetection = detect_cachyos_level(output.as_str());
    // What: `match` maps each level to its image reference and kind.
    // Why:  The image table lives in the shared constants module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const image = CACHYOS_IMAGE_BY_LEVEL[detection.level];
    // ```
    let (image, kind): (&str, BaseImageKind) = match detection.level {
        CachyosLevel::V4 => (CACHYOS_IMAGE_V4, BaseImageKind::CachyosV4),
        CachyosLevel::V3 => (CACHYOS_IMAGE_V3, BaseImageKind::CachyosV3),
        CachyosLevel::Plain => (CACHYOS_IMAGE_PLAIN, BaseImageKind::Cachyos),
    };
    // What: returns the resolved image with the detection reason.
    // Why:  Callers print the reason beside the image.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { image, kind: KIND_BY_LEVEL[detection.level], reason: detection.reason };
    // ```
    return Ok(BaseImageResolution {
        image: image.to_owned(),
        kind,
        reason: detection.reason,
    });
}

/// What:
///  Resolves the base image for this host.
/// Why:
///  Production callers get the host architecture and the real loader report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await resolveBaseImage({ imageName, alpineVariant });
/// ```
pub fn resolve_base_image(
    image_name: &str,
    alpine_variant: bool
) -> Result<BaseImageResolution, BaseImageCommandError> {
    // What: `arch` borrows the Node spelling of this host's architecture.
    // Why:  The resolver compares against `x64`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arch = process.arch;
    // ```
    let arch: &str = host_architecture_word();
    // What: `reader` closes over the real loader probe.
    // Why:  The injectable resolver takes one reader function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readLoader = () => readLoaderOutput();
    // ```
    let mut reader = || return read_loader_output();
    // What: returns the resolver result for this host.
    // Why:  This is the production entry point.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await resolveBaseImageWith(imageName, alpineVariant, arch, readLoader);
    // ```
    return resolve_base_image_with(
        image_name,
        alpine_variant,
        arch,
        &mut reader,
    );
}
