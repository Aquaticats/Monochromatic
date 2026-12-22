//! What:
//!  The guard that decides whether each required input reaches the image build.
//! Why:
//!  The compiled suite no longer loads TypeScript through mounted folders:
//!  its build and runtime resources are files in the image build context or
//!  installed image paths.
//!  The guard classifies a required path as present,
//!  missing,
//!  outside the copied context,
//!  or present in the checkout yet not copied.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // findUnavailableImageInputs({ contextRoot, checkoutRoot, inputs })
//! ```

/// Import filesystem metadata and directory-entry readers.
///
/// What:
///     `fs` reads a file's metadata and rustc dep-info text;
///     its sibling `std::process` would start programs the guard never needs.
/// Why:
///     The guard only reads the copied tree,
///     checkout tree and compiler dependency files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, statSync } from 'node:fs';
/// ```
use std::fs;

/// Import path components and owned/borrowed path types.
///
/// What:
///     `Component` walks path parts for lexical normalization,
///     `Path` borrows a path and `PathBuf` owns one;
///     their sibling `String` would lose platform path component rules.
/// Why:
///     Required paths can climb with `..`,
///     and containment is checked by components.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { normalize, relative, resolve } from 'node:path';
/// ```
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// One file that a compiled executable needs from the copied image source.
///
/// What:
///  `required_by` names the binary or image phase that requires the file;
///  `path` is the repository-relative path or an absolute path outside the copy.
/// Why:
///  A finding must name both the needing program and the path so a reader can
///  connect it to the compiler or Containerfile that asked for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RequiredImageInput = { requiredBy: string; path: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RequiredImageInput {
    /// Name of the executable,
    /// dep-info file or image phase that requires this path.
    pub required_by: String,
    /// Repository-relative path under the copied or checkout root,
    /// or an absolute outside path.
    pub path: PathBuf,
}

/// The three ways a required input is unavailable to the image build.
///
/// What:
///  `Missing` names a path in neither the copy nor the checkout;
///  `Outside` names a path that escapes the copied context or resolves through a symlink outside it;
///  `Undeclared` names a path present in the checkout that the image build did not copy.
/// Why:
///  The three old TypeScript import shapes map to these compiled build input failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ImageInputFindingKind = 'missing' | 'outside' | 'undeclared';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImageInputFindingKind {
    /// No file stands at the required path in the copied context or checkout.
    Missing,
    /// The required path resolves outside the copied image context.
    Outside,
    /// The required file stands in the checkout but was not copied into the image context.
    Undeclared,
}

/// A required input the image build cannot load.
///
/// What:
///  keeps the classified kind,
///  the needing program,
///  the required path text and
///  a sentence naming all three;
///  its sibling a bare string would lose the machine-checkable kind.
/// Why:
///  Tests assert both the finding kind and the diagnostic naming the input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ImageInputFinding = { kind: Kind; requiredBy: string; path: string; sentence: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImageInputFinding {
    /// Which of the three failure shapes this finding is.
    pub kind: ImageInputFindingKind,
    /// Executable or image phase that requires the missing input.
    pub required_by: String,
    /// Path as the requirement wrote it.
    pub path: String,
    /// Plain sentence naming the kind,
    /// the input and the requirement.
    pub sentence: String,
}

/// Methods that name a finding kind and render its sentence.
impl ImageInputFindingKind {
    /// Return the stable lowercase word of this finding kind.
    ///
    /// What:
    ///  maps each enum variant to `missing`,
    ///  `outside` or `undeclared`;
    ///  its sibling `Debug` output would include Rust enum spelling.
    /// Why:
    ///  Fixture cases record the expected kind by that plain word.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// kind;
    /// ```
    pub fn word(self) -> &'static str {
        return match self {
            Self::Missing => "missing",
            Self::Outside => "outside",
            Self::Undeclared => "undeclared",
        };
    }
}

/// Build the sentence one finding reports.
///
/// What:
///  names the needing program,
///  the required path and the classified failure;
///  its sibling the enum alone would not tell a reader which file failed.
/// Why:
///  A failing control prints the whole finding so the path and requirement are visible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${requiredBy} requires ${path}, which ...`;
/// ```
fn finding_sentence(
    kind: ImageInputFindingKind,
    required_by: &str,
    path: &str,
) -> String {
    // What: `kind` is matched to the one sentence describing that failure shape.
    // Why:  Each finding names the exact way the image build cannot load the input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (kind) { ... }
    // ```
    return match kind {
        ImageInputFindingKind::Missing => format!(
            "{required_by} requires {path}, and no file stands where that names in the image copy or the checkout"
        ),
        ImageInputFindingKind::Outside => format!(
            "{required_by} requires {path}, which resolves outside the copied image context"
        ),
        ImageInputFindingKind::Undeclared => format!(
            "{required_by} requires {path}, which stands in the checkout but which the image build did not copy"
        ),
    };
}

/// Lexically normalize a path without reading the filesystem.
///
/// What:
///  removes `.` components and folds `..` against an ordinary preceding component,
///  keeping a leading `..` when no ordinary component is above it;
///  its sibling `fs::canonicalize` needs the path to exist and follows links.
/// Why:
///  A missing required path must still be classified as outside before existence is checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lexicalNormalize(path: string): string { ... }
/// ```
fn lexically_normalized(path: &Path) -> PathBuf {
    // What: `parts` holds the normalized components in order.
    // Why:  A stack of path components is enough to fold parent segments linearly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts: string[] = [];
    // ```
    let mut parts: Vec<Component<'_>> = Vec::new();
    // What: `component` is the next path piece in order.
    // Why:  Every component is classified once as a whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const component of path.split('/')) { ... }
    // ```
    for component in path.components() {
        // What: `match` handles current-directory, parent and ordinary components.
        // Why:  `.` vanishes, `..` pops an ordinary predecessor and other parts stay.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (component) { case '.': ...; case '..': ...; default: ... }
        // ```
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                // What: `pops` is whether an ordinary component stands last.
                // Why:  Only an ordinary segment can be cancelled by a parent segment.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const pops = parts.length > 0 && parts.at(-1) !== '/';
                // ```
                let pops: bool = matches!(parts.last(), Some(Component::Normal(_)));
                if pops {
                    parts.pop();
                } else if !matches!(parts.last(), Some(Component::RootDir)) {
                    parts.push(component);
                }
            }
            other => parts.push(other),
        }
    }
    // What: `normalized` receives the kept components in order.
    // Why:  `PathBuf` owns the rebuilt path while `parts` still borrows the input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let normalized = '';
    // ```
    let mut normalized: PathBuf = PathBuf::new();
    // What: `part` is the next kept component.
    // Why:  Rebuilding through `as_os_str` preserves platform separators and roots.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const part of parts) normalized = join(normalized, part);
    // ```
    for part in parts {
        normalized.push(part.as_os_str());
    }
    return normalized;
}

/// Tell whether a regular file stands at one path without following a missing error.
///
/// What:
///  reads metadata for `path` and answers true only for a file;
///  its sibling `Path::exists` is true for directories too.
/// Why:
///  Required inputs are files,
///  so a directory does not satisfy a requirement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return statSync(path).isFile(); } catch { return false; }
/// ```
fn is_file_at(path: &Path) -> bool {
    // What: `metadata` is the filesystem answer or the read error.
    // Why:  A missing path is an ordinary false answer for this check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let metadata;
    // ```
    return match fs::metadata(path) {
        Ok(metadata) => metadata.is_file(),
        Err(_error) => false,
    };
}

/// Classify every required input the image build cannot load from its copy.
///
/// What:
///  resolves every required path against `context_root`,
///  checks lexical and
///  symlink containment,
///  and distinguishes an absent checkout file as missing
///  from an existing uncopied checkout file as undeclared;
///  its sibling returning only a bool would hide which shape and which path failed.
/// Why:
///  The real test passes the production copied context and checkout,
///  and fixture controls pass disposable trees containing one example of each shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findUnavailableImageInputs({ contextRoot, checkoutRoot, inputs }) {
///   const findings = [];
///   for (const input of inputs) { ... }
///   return findings;
/// }
/// ```
pub fn find_unavailable_image_inputs(
    context_root: &Path,
    checkout_root: &Path,
    inputs: &[RequiredImageInput],
) -> Vec<ImageInputFinding> {
    // What: `context_base` is the normalized root of the copied image context.
    // Why:  Containment compares normalized components, not raw path text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const contextBase = normalize(contextRoot);
    // ```
    let context_base: PathBuf = lexically_normalized(context_root);
    // What: `checkout_base` is the normalized root of the checkout tree.
    // Why:  An absent context file is undeclared only when it stands inside this tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const checkoutBase = normalize(checkoutRoot);
    // ```
    let checkout_base: PathBuf = lexically_normalized(checkout_root);
    // What: `findings` collects each unavailable required input in input order.
    // Why:  The caller asserts both the kinds and the complete sentence list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const findings: Finding[] = [];
    // ```
    let mut findings: Vec<ImageInputFinding> = Vec::new();
    // What: `required` is the next input requirement.
    // Why:  Every requirement is checked independently against the two trees.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const required of inputs) { ... }
    // ```
    for required in inputs {
        // What: `path_text` is the requirement's path in diagnostic text.
        // Why:  Findings name the path as it was required, before normalization.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pathText = required.path;
        // ```
        let path_text: String = required.path.to_string_lossy().into_owned();
        // What: `context_candidate` is the required path resolved under the copied context.
        // Why:  The image build reads only files under that context layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const contextCandidate = normalize(join(contextRoot, required.path));
        // ```
        let context_candidate: PathBuf =
            lexically_normalized(context_root.join(required.path.as_path()).as_path());
        if !context_candidate.starts_with(context_base.as_path()) {
            // What: `finding` records an input that escapes the copied context.
            // Why:  No image build copy can satisfy a path outside its context root.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // findings.push(outsideFinding(required));
            // ```
            findings.push(ImageInputFinding {
                kind: ImageInputFindingKind::Outside,
                required_by: required.required_by.clone(),
                path: path_text.clone(),
                sentence: finding_sentence(
                    ImageInputFindingKind::Outside,
                    required.required_by.as_str(),
                    path_text.as_str(),
                ),
            });
            continue;
        }
        if is_file_at(context_candidate.as_path()) {
            // What: `real_context` is the canonical copied context root when readable.
            // Why:  A symlink inside the copy must not point outside the copied tree.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const realContext = realpathSync(contextRoot);
            // ```
            let real_context: Option<PathBuf> = fs::canonicalize(context_root).ok();
            // What: `real_candidate` is the canonical required file path when readable.
            // Why:  Comparing canonical paths catches a symlink that leaves the copy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const realCandidate = realpathSync(contextCandidate);
            // ```
            let real_candidate: Option<PathBuf> =
                fs::canonicalize(context_candidate.as_path()).ok();
            // What: `escapes` is true when both real paths exist and the candidate is outside.
            // Why:  Only a candidate resolved outside the real context root is an outside finding.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const escapes = realContext && realCandidate && !realCandidate.startsWith(realContext);
            // ```
            let escapes: bool = match (real_context.as_ref(), real_candidate.as_ref()) {
                (Some(real_context_path), Some(real_candidate_path)) => {
                    !real_candidate_path.starts_with(real_context_path)
                }
                _ => false,
            };
            if escapes {
                // What: `finding` records a copied symlink that resolves outside the context.
                // Why:  The container cannot load a target the image context does not hold.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // findings.push(outsideFinding(required));
                // ```
                findings.push(ImageInputFinding {
                    kind: ImageInputFindingKind::Outside,
                    required_by: required.required_by.clone(),
                    path: path_text.clone(),
                    sentence: finding_sentence(
                        ImageInputFindingKind::Outside,
                        required.required_by.as_str(),
                        path_text.as_str(),
                    ),
                });
            }
            continue;
        }
        // What: `checkout_candidate` is the required path resolved under the checkout root.
        // Why:
        //  A file existing only there names an input the image build forgot to copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const checkoutCandidate = normalize(join(checkoutRoot, required.path));
        // ```
        let checkout_candidate: PathBuf =
            lexically_normalized(checkout_root.join(required.path.as_path()).as_path());
        // What: `in_checkout` is whether the candidate is contained and is a file.
        // Why:
        //  Escaped checkout paths are not an undeclared file; they stay missing unless context was outside.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const inCheckout = checkoutCandidate.startsWith(checkoutBase) && isFile(checkoutCandidate);
        // ```
        let in_checkout: bool = checkout_candidate.starts_with(checkout_base.as_path())
            && is_file_at(checkout_candidate.as_path());
        // What: `kind` is undeclared when the checkout holds the file, otherwise missing.
        // Why:  The finding distinguishes both control shapes the old closed-inert-path check named.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kind = inCheckout ? 'undeclared' : 'missing';
        // ```
        let kind: ImageInputFindingKind = match in_checkout {
            true => ImageInputFindingKind::Undeclared,
            false => ImageInputFindingKind::Missing,
        };
        // What: `finding` records the unavailable required input.
        // Why:  The caller receives one sentence naming the requirement, path and shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // findings.push({ kind, requiredBy, path, sentence: ... });
        // ```
        findings.push(ImageInputFinding {
            kind,
            required_by: required.required_by.clone(),
            path: path_text.clone(),
            sentence: finding_sentence(kind, required.required_by.as_str(), path_text.as_str()),
        });
    }
    return findings;
}
