//! What:
//! The check that the package cargo would publish carries every file its packaged library and its packaged binaries
//! read at compile time.
//! Why:
//! `cargo package` packs the paths `Cargo.toml`'s `include` list names,
//! unpacks the tarball and compiles its library and its binaries;
//! it compiles no test (`package/chromapm/cli/src/shadow_identity_tests.rs:2247` to `:2249`).
//! The library reads `rustup_target_tuple_parts.txt` through `include_str!` at
//! `package/chromapm/cli/src/toolchain/manager_installs/what_a_rustup_name_names.rs:55`,
//! and `package/chromapm/cli/Cargo.toml`'s list names `src/**/*.rs` and no `.txt` under `src`,
//! so the packed tree held no such file,
//! the verification could not compile the library,
//! and the crate's own task `//package/chromapm/cli:package` failed;
//! cargo printed `error: failed to verify package tarball`,
//! and `No such file or directory (os error 2)` for that path.
//! A release that fails after its push leaves the bump on `main` without a publish
//! (`doc/decision/releases-run-in-ci.md`),
//! and crates.io accepts a version once,
//! so this file is the noticing that keeps a future version from burning.
//! It reads cargo's own answer rather than a matcher of this file's own,
//! because a reading of the `include` patterns is not the package cargo would build,
//! which is the reason `package/git-policy/cli/src/native/source_guard/packaged_uses_links_tests.rs:40` to `:43`
//! gives for the same choice.
//!
//! How a file the packaged library compiles is told from one only the crate's tests compile:
//! the crate declares each test module under `#[cfg(test)]`,
//! for example `src/toolchain/mod.rs:411` to `:412`,
//! so a test's file is compiled into the test binary alone,
//! and `cargo package`'s verification builds no test.
//! The rule applied here is the cheapest one that needs no parser:
//! a path whose file name ends `_tests.rs` is a test module's file,
//! and every other `.rs` file the listing holds is release code the package compiles.
//! What that rule cannot see,
//! and that this crate holds none of today:
//! an include written inside a `#[cfg(test)]` block of a release file would still be read here as a release read,
//! so such a block would have to name files the package carries.
//! Two further limits:
//! a block comment is not stripped,
//! so an `include_str!` or `include_bytes!` written inside one reads as a read,
//! and an include whose path text stands on the line after the call is not read at all.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const listing: string[] = cargoPackageList();
//! const reads: string[] = releaseFiles(listing).flatMap((file) => includePathsOf(readFileSync(file, 'utf8')).map((p) => resolve(dirname(file), p)));
//! expect(listing).toContain('src/lib.rs');          // positive arm: cargo answered
//! expect(reads.filter((p) => !listing.includes(p))).toEqual([]);
//! expect(namesTheMissing(['Cargo.toml', 'src/lib.rs'], ['src/x.txt'])).toEqual(['src/x.txt']); // planted arm
//! ```

use monochromatic_empty_home as _;

/// Imports the file-system module that reads a shipped source's text.
use std::fs;
/// Imports the borrowed and owned path types.
/// `Path` is the borrowed view and `PathBuf` the owned one.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the type that starts `cargo` and the type that holds what it printed.
/// `Command` builds the call and `Output` carries the bytes of its two streams and its exit status.
use std::process::{
    Command,
    Output,
};

/// What:
/// `const A_FILE_THE_PACKAGE_SURELY_SHIPS: &str = "src/lib.rs";` is one path every package of this crate holds.
/// Why:
/// A listing that came back empty,
/// or that named another package,
/// would find nothing to report and pass;
/// naming this file makes that failure the control's own finding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_FILE_THE_PACKAGE_SURELY_SHIPS = 'src/lib.rs'
/// ```
const A_FILE_THE_PACKAGE_SURELY_SHIPS: &str = "src/lib.rs";

/// What:
/// `const THE_SUFFIX_OF_A_TEST_MODULE_FILE: &str = "_tests.rs";` is how this crate names the file of a test module.
/// Why:
/// A test module's file is compiled into the test binary alone (`#[cfg(test)]`),
/// and `cargo package` compiles no test,
/// so a file this suffix names is not one the package has to carry a read of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SUFFIX_OF_A_TEST_MODULE_FILE = '_tests.rs'
/// ```
const THE_SUFFIX_OF_A_TEST_MODULE_FILE: &str = "_tests.rs";

/// What:
/// `const THE_CALLS_THAT_READ_A_FILE_AT_COMPILE_TIME: [&str; 2]` holds the two macros that paste a file's bytes into
/// the program while it is compiled,
/// each with its opening quote,
/// so the text after it is the path the compiler reads.
/// Why:
/// These two are the whole of what a compiled file read is in Rust;
/// `include!` pastes Rust source and not a data file,
/// and a path read at run time is not the state this control is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CALLS_THAT_READ_A_FILE_AT_COMPILE_TIME = ['include_str!("', 'include_bytes!("']
/// ```
const THE_CALLS_THAT_READ_A_FILE_AT_COMPILE_TIME: [&str; 2] =
    ["include_str!(\"", "include_bytes!(\""];

/// What:
/// `struct TheReadsOfTheReleaseCode` holds what one walk of the shipped sources found:
/// the paths the release code reads at compile time,
/// and the sources it read to find them.
/// Why:
/// The second list is what tells a walk that read nothing from a crate that reads nothing,
/// and it is what a finding counts,
/// so the two travel together.
struct TheReadsOfTheReleaseCode {
    /// The paths the release code reads,
    /// written relative to the crate's folder.
    reads: Vec<String>,
    /// The listed paths the walk read as release code.
    sources: Vec<String>,
}

/// What:
/// `fn this_crate() -> PathBuf` answers this crate's own folder.
/// Why:
/// The listing's paths are relative to that folder,
/// and cargo writes it into the test binary at build time,
/// so no run-time lookup can answer another folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisCrate(): string { return process.env.CARGO_MANIFEST_DIR! }
/// ```
fn this_crate() -> PathBuf {
    // What: `env!("CARGO_MANIFEST_DIR")` is a macro that reads one environment variable while this file is compiled
    // and pastes its value in as a string literal, so nothing is read from the environment at run time.
    // Why: The crate's folder is known when the test is built; asking at run time could get another folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder: string = process.env.CARGO_MANIFEST_DIR ?? ''
    // ```
    let folder: &str = env!("CARGO_MANIFEST_DIR");
    // What: `PathBuf::from(...)` builds the owning path type out of that text; its borrowed sibling is `Path`.
    // Why: The listing's paths are joined onto this folder, which is what the owning form offers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return folder
    // ```
    return PathBuf::from(folder);
}

/// What:
/// `fn package_listing() -> Vec<String>` asks cargo which paths the package holds,
/// which is the list `cargo publish` would upload.
/// Why:
/// Cargo's answer is the package cargo would build;
/// a matcher written here would be a reading of the `include` patterns,
/// and the two part company exactly where this control has to be right.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageListing(): string[] { return execFileSync('cargo', ['package', '--list', '--offline', '--locked', '--allow-dirty', '--manifest-path', manifest]).toString().split('\n').filter(Boolean) }
/// ```
fn package_listing() -> Vec<String> {
    // What: `this_crate().join("Cargo.toml")` builds the manifest's path out of the folder and the file name.
    // Why: The call names the manifest outright, so it answers for this crate whatever folder the test runs in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manifest = join(thisCrate(), 'Cargo.toml')
    // ```
    let manifest: PathBuf = this_crate().join("Cargo.toml");
    // What: `Command::new("cargo")` prepares a call to the program named `cargo` that stands first on `PATH`.
    // `.args([...])` gives it its arguments one per list entry and `.arg(...)` gives the manifest.
    // `.output()` runs it, waits for it, and answers an `Output` holding both streams and the exit status.
    // `.expect(...)` takes that `Output` out and ends the test with the message when cargo could not be started.
    // Why: Nothing but cargo can say which paths the package holds, and a cargo that cannot start is a control that
    // proves nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = spawnSync('cargo', ['package', '--list', '--offline', '--locked', '--allow-dirty', '--manifest-path', manifest])
    // if (output.error) throw new Error('cargo runs: the package list is the answer this control judges')
    // ```
    let output: Output = Command::new("cargo")
        .args([
            "package",
            "--list",
            "--offline",
            "--locked",
            "--allow-dirty",
            "--manifest-path",
        ])
        .arg(&manifest)
        .output()
        .expect("cargo runs: the package list is the answer this control judges");
    // What: `output.status.success()` asks whether cargo ended with a zero exit status.
    // Why: A cargo that refused prints nothing usable on standard output, and its own words on standard error are
    // what a reader needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(output.status === 0, String(output.stderr))
    // ```
    assert!(
        output.status.success(),
        "cargo package --list failed for {}: {}",
        manifest.display(),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    // What: `String::from_utf8(...)` turns the printed bytes into text and answers a `Result`; `.expect(...)` takes
    // the text out and ends the test when the bytes are no text at all.
    // `.lines()` cuts that text at every line break, `.map(String::from)` copies each line into an owning string, and
    // `.collect()` gathers them into the list.
    // Why: One path per line is what cargo prints, and a caller comparing paths wants the lines held whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return output.stdout.toString('utf8').split('\n').filter((line) => line !== '')
    // ```
    return String::from_utf8(output.stdout)
        .expect("cargo prints UTF-8 paths")
        .lines()
        .map(String::from)
        .collect();
}

/// What:
/// `fn without_its_comment(line: &str) -> &str` answers one line of a source with any comment removed.
/// Why:
/// This crate explains its own rules in comments,
/// and a comment that shows what an include looks like is not an include;
/// the same removal is what `tests/no_shipped_line_spells_a_path_without_the_rule.rs` does with the same reason.
/// Gotcha:
/// Only a whole-line comment and a comment that follows code after one space are removed,
/// which is how this crate writes them;
/// a comment written another way reads as code and turns the control red,
/// which is the safe direction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutItsComment(line: string): string {
///   if (line.trimStart().startsWith('//')) return ''
///   const at = line.indexOf(' // ')
///   return at === -1 ? line : line.slice(0, at)
/// }
/// ```
fn without_its_comment(line: &str) -> &str {
    // What: `.trim_start()` answers the line without its leading spaces, as a borrowed view of the same text.
    // Why: This crate writes a whole-line comment starting with `//` after its indentation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = line.trimStart()
    // ```
    let trimmed: &str = line.trim_start();
    if trimmed.starts_with("//") {
        return "";
    }
    // What: `.find(" // ")` answers where a comment that follows code begins, or `None` when there is none.
    // Why: The code before that place is what this control reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if let Some(at) = line.find(' // ') { return line.slice(0, at) }
    // ```
    if let Some(at) = line.find(" // ") {
        // What: `&line[..at]` is a borrowed view of the line's first `at` bytes, which is the code alone.
        // Why: A path written after the comment marker is no path the compiler reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return line.slice(0, at)
        // ```
        return &line[..at];
    }
    return line;
}

/// What:
/// `fn the_paths_one_source_reads(source: &str) -> Vec<String>` answers every path one source file reads at compile
/// time,
/// written as the include spells it.
/// Why:
/// A source may read more than one file,
/// and a control that stopped at the first would leave the rest unjudged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePathsOneSourceReads(source: string): string[] {
///   return source.split('\n').filter((line, index) => source.split('\n').slice(0, index).every(() => true)).flatMap((line) => THE_CALLS.flatMap((call) => [...withoutItsComment(line).matchAll(new RegExp(escape(call) + '([^"]*)"', 'g'))].map((m) => m[1])))
/// }
/// ```
fn the_paths_one_source_reads(source: &str) -> Vec<String> {
    // What: `Vec::new()` makes an empty growable list; its siblings are `&[String]` and `[String; N]`.
    // Why: The sources are read one after another, so the list grows as paths are found.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named: string[] = []
    // ```
    let mut named: Vec<String> = Vec::new();
    // What: `.lines()` walks the file one line at a time.
    // Why: A finding names a line a reader opens, and the include calls of this crate each stand on one line.
    for line in source.lines() {
        // What: `without_its_comment(line)` answers the line's code alone, so a comment that shows a call is not
        // taken for one.
        // Why: This crate documents itself in comments, and the rule is about code.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const code = withoutItsComment(line)
        // ```
        let code: &str = without_its_comment(line);
        for call in THE_CALLS_THAT_READ_A_FILE_AT_COMPILE_TIME {
            // What: `rest` is the part of the line this control has not read yet; `&str` is a borrowed view of the
            // line's bytes, so no copy is made.
            // Why: A line may hold the same call twice, and each of them names a file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let rest = code
            // ```
            let mut rest: &str = code;
            // What: `.find(call)` answers the position the call begins at, or `None` when the line holds no more of
            // it; `while let` repeats the body for each position it answers.
            // Why: Every call on the line has to be read, and the loop ends when the line holds no more.
            while let Some(at) = rest.find(call) {
                // What: `&rest[at + call.len()..]` is a borrowed view of the line from the character after the call's
                // opening quote; `at` and `call.len()` count bytes, and both are plain English text.
                // Why: The path stands between that quote and the next one.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const afterCall = rest.slice(at + call.length)
                // ```
                let after_call: &str = &rest[at + call.len()..];
                // What: `.find('"')` answers where the path's closing quote stands; the `match` takes the position out
                // of the `Option` it answers, and the `None` arm ends the test when a call opens a quote and never
                // closes it.
                // Why: A path this control cannot read is a source it cannot judge, and silently skipping it would
                // pass a file the package may not carry.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const end = afterCall.indexOf('"')
                // if (end === -1) throw new Error(`unclosed include on: ${line}`)
                // ```
                let end: usize = match after_call.find('"') {
                    Some(end) => end,
                    None => panic!(
                        "a line of a shipped source opens `{call}` and never closes its path: {line}"
                    ),
                };
                // What: `&after_call[..end]` is the borrowed view of the path's characters, and `String::from(...)`
                // copies them into an owning string.
                // Why: The list outlives the line it was read from.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // named.push(afterCall.slice(0, end))
                // ```
                named.push(String::from(&after_call[..end]));
                // What: `rest = after_call` moves the unread part of the line past this call.
                // Why: Without it the same call would be found again for ever.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // rest = afterCall
                // ```
                rest = after_call;
            }
        }
    }
    // What: `named` is the list of paths as the includes spelled them; a tail expression would be this file's one
    // implicit return, and this crate writes returns out.
    // Why: Hand the caller every path this source reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return named
    // ```
    return named;
}

/// What:
/// `fn with_its_dots_resolved(a_path: &str) -> String` turns a path such as `src/a/../b.txt` into `src/b.txt`.
/// Why:
/// An include may name a file through `..`,
/// and cargo's listing names the same file by its real path,
/// so the two texts are one file only after the dots are resolved.
/// Gotcha:
/// An absolute path is answered unchanged,
/// because it names no file of the package either way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withItsDotsResolved(path: string): string {
///   const segments: string[] = []
///   for (const segment of path.split('/')) {
///     if (segment === '.') continue
///     if (segment === '..') { segments.pop(); continue }
///     segments.push(segment)
///   }
///   return segments.join('/')
/// }
/// ```
fn with_its_dots_resolved(a_path: &str) -> String {
    // What: `Vec<&str>` is a growable list of borrowed text, one entry per path segment.
    // Why: Resolving a `..` means dropping the segment before it, which only a list can do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const segments: string[] = []
    // ```
    let mut segments: Vec<&str> = Vec::new();
    // What: `.split('/')` cuts the path at every slash, which is the one separator a cargo listing uses.
    // Why: Resolution is about segments and not about characters.
    for segment in a_path.split('/') {
        if segment == "." {
            continue;
        }
        if segment == ".." {
            segments.pop();
            continue;
        }
        // What: `.push(segment)` appends the borrowed segment to the list.
        // Why: A segment that is neither `.` nor `..` is part of the answer.
        segments.push(segment);
    }
    // What: `.join("/")` puts the segments back together with a slash between each pair.
    // Why: The listing is one path per line, so the answer has to be one path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return segments.join('/')
    // ```
    return segments.join("/");
}

/// What:
/// `fn a_shipped_source_holds_release_code(listed: &str) -> bool` answers whether a listed path is a Rust source the
/// package's own build compiles.
/// Why:
/// Only those sources can read a file the package has to carry;
/// the crate declares its test modules under `#[cfg(test)]` (`src/toolchain/mod.rs:411` to `:412`),
/// and `cargo package` compiles no test,
/// so a file whose name ends `_tests.rs` is out of this rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aShippedSourceHoldsReleaseCode(listed: string): boolean { return listed.endsWith('.rs') && !listed.endsWith('_tests.rs') }
/// ```
fn a_shipped_source_holds_release_code(listed: &str) -> bool {
    // What: `.ends_with(".rs")` asks whether the path is a Rust source, and `!...ends_with("_tests.rs")` drops the
    // files of the crate's test modules.
    // Why: The two halves are the whole rule, and both are needed: a `.txt` file compiles nothing, and a `_tests.rs`
    // file is compiled into the test binary alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return listed.endsWith('.rs') && !listed.endsWith(THE_SUFFIX_OF_A_TEST_MODULE_FILE)
    // ```
    return listed.ends_with(".rs") && !listed.ends_with(THE_SUFFIX_OF_A_TEST_MODULE_FILE);
}

/// What:
/// `fn the_reads_of_the_release_code(listing: &[String], crate_root: &Path) -> TheReadsOfTheReleaseCode` reads every
/// source the listing holds as release code and answers the paths those sources read at compile time.
/// Why:
/// The listing decides which files are scanned,
/// so a file the package does not carry is never read here and never turns the control red,
/// and the reads are written relative to the crate's folder,
/// which is how the listing spells its own paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theReadsOfTheReleaseCode(listing: string[], crateRoot: string) {
///   const reads: string[] = []; const sources: string[] = []
///   for (const listed of listing) {
///     if (!aShippedSourceHoldsReleaseCode(listed)) continue
///     sources.push(listed)
///     for (const named of thePathsOneSourceReads(readFileSync(join(crateRoot, listed), 'utf8'))) reads.push(withItsDotsResolved(join(dirname(listed), named)))
///   }
///   return { reads, sources }
/// }
/// ```
fn the_reads_of_the_release_code(
    listing: &[String],
    crate_root: &Path,
) -> TheReadsOfTheReleaseCode {
    // What: `Vec::new()` starts the list of paths the release code reads.
    // Why: One walk reports every read at once instead of stopping at the first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reads: string[] = []
    // ```
    let mut reads: Vec<String> = Vec::new();
    // What: `Vec::new()` starts the list of listed paths this walk read.
    // Why: A finding counts them, and a walk that read none has to be told from a crate that reads nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sources: string[] = []
    // ```
    let mut sources: Vec<String> = Vec::new();
    for listed in listing {
        if !a_shipped_source_holds_release_code(listed) {
            continue;
        }
        // What: `crate_root.join(listed)` builds the file's path on disk out of the crate's folder and the listing's
        // relative path.
        // Why: `fs::read_to_string` takes a whole path, and the listing's paths start at the crate's folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sourcePath = join(crateRoot, listed)
        // ```
        let source_path: PathBuf = crate_root.join(listed);
        // What: `fs::read_to_string(...)` reads a file's bytes as text and answers a `Result`;
        // `.unwrap_or_else(...)` takes the text out and ends the test with the file's name when it cannot be read.
        // Why: A listed source that cannot be read is a finding in itself, not a file to skip.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const source = readFileSync(sourcePath, 'utf8')
        // ```
        let source: String = fs::read_to_string(&source_path).unwrap_or_else(|error| {
            panic!("read the shipped source {}: {error}", source_path.display())
        });
        // What: `.push(String::from(listed.as_str()))` copies the listed path into the list of sources read.
        // Why: The two lists are answered together, and the caller cannot see this loop's own work otherwise.
        sources.push(String::from(listed.as_str()));
        // What: `.parent()` answers the folder the listed path stands in as a borrowed `Path`, and the `match` takes
        // it out of the `Option`; a path with no folder answers the empty path.
        // Why: An include's path is relative to the folder of the file that writes it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = dirname(listed)
        // ```
        let folder: &Path = match Path::new(listed).parent() {
            Some(parent) => parent,
            None => Path::new(""),
        };
        for named in the_paths_one_source_reads(&source) {
            // What: `folder.join(&named)` puts the folder and the include's own path together into one path.
            // Why: The path as written names a file only beside the source that writes it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const joined = join(folder, named)
            // ```
            let joined: PathBuf = folder.join(&named);
            // What: `.to_string_lossy()` writes the joined path as text, and `with_its_dots_resolved(...)` resolves
            // any `..` in it.
            // Why: The listing spells its paths the short way, so the two are the same file only in that form.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // reads.push(withItsDotsResolved(joined))
            // ```
            reads.push(with_its_dots_resolved(&joined.to_string_lossy()));
        }
    }
    // What: `TheReadsOfTheReleaseCode { reads, sources }` builds the record of the walk out of the two lists.
    // Why: The caller needs both, and the walk has already finished with each of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { reads, sources }
    // ```
    return TheReadsOfTheReleaseCode {
        reads,
        sources,
    };
}

/// What:
/// `fn the_reads_the_listing_lacks(listing: &[String], reads: &[String]) -> Vec<String>` answers every path the
/// release code reads that the package does not carry.
/// Why:
/// This is the finding the control exists for:
/// a read of a file the package leaves out is a verification that cannot compile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theReadsTheListingLacks(listing: string[], reads: string[]): string[] { return reads.filter((read) => !listing.includes(read)) }
/// ```
fn the_reads_the_listing_lacks(
    listing: &[String],
    reads: &[String],
) -> Vec<String> {
    // What: `Vec::new()` starts the list of reads the package leaves out.
    // Why: Every missing path is reported in one run, so a round sees its whole work at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const missing: string[] = []
    // ```
    let mut missing: Vec<String> = Vec::new();
    for read in reads {
        // What: `.any(...)` answers whether some listed path is this read, compared as whole text.
        // Why: A path that is only part of a listed path is another file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const carried = listing.some((path) => path === read)
        // ```
        let carried: bool = listing.iter().any(|path| return path == read);
        if carried {
            continue;
        }
        // What: `.push(String::from(read.as_str()))` copies the missing path into the answer.
        // Why: The answer outlives the borrowed list it was found in.
        missing.push(String::from(read.as_str()));
    }
    // What: `missing` is the list of paths the package would leave out.
    // Why: The caller's assertion is about this one list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return missing
    // ```
    return missing;
}

/// The package carries every file the packaged library and the packaged binaries read at compile time,
/// and the listing it was read from holds a file the crate surely ships.
#[test]
fn the_package_carries_every_file_the_packaged_code_reads() {
    let listing: Vec<String> = package_listing();
    // What: `.any(...)` answers whether the listing holds the path named above.
    // Why: An empty or wrong listing would otherwise pass both this control and the one below it.
    assert!(
        listing
            .iter()
            .any(|path| return path == A_FILE_THE_PACKAGE_SURELY_SHIPS),
        "positive control: the listing holds `{A_FILE_THE_PACKAGE_SURELY_SHIPS}`, and it holds {} paths",
        listing.len()
    );
    let crate_root: PathBuf = this_crate();
    let scan: TheReadsOfTheReleaseCode = the_reads_of_the_release_code(&listing, &crate_root);
    assert!(
        !scan.sources.is_empty(),
        "the walk read no shipped source, so it can say nothing about what the packaged code reads"
    );
    let missing: Vec<String> = the_reads_the_listing_lacks(&listing, &scan.reads);
    assert!(
        missing.is_empty(),
        "the package would leave out {} file(s) that the packaged library or a packaged binary reads at compile \
         time, so `cargo package`'s verification cannot build it ({} shipped sources read): {}; name each one in \
         Cargo.toml's include list",
        missing.len(),
        scan.sources.len(),
        missing.join(", ")
    );
}

/// A read the listing does not hold is reported,
/// and the same read inside a listing that holds it is not,
/// so the control above is able to fail and to pass.
///
/// The listing planted here is made up:
/// it stands in for what cargo would print,
/// and no claim about this crate rests on it.
#[test]
fn a_read_the_planted_listing_lacks_is_found() {
    let planted_listing: Vec<String> = vec![String::from("Cargo.toml"), String::from("src/lib.rs")];
    let planted_read: String = String::from("src/a_file_the_package_does_not_ship.txt");
    let planted_reads: Vec<String> = vec![String::from(planted_read.as_str())];
    assert_eq!(
        the_reads_the_listing_lacks(&planted_listing, &planted_reads),
        planted_reads,
        "a read the listing does not hold has to come back, or the control above cannot fail"
    );
    // What: `planted_listing` is moved into `carrying_listing`, a list that also holds the read.
    // Why: The other arm needs a listing where the read is carried, and the first arm has finished with this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const carrying = [...planted_listing, planted_read]
    // ```
    let mut carrying_listing: Vec<String> = planted_listing;
    // What: `.push(String::from(planted_read.as_str()))` appends the path the code reads to the listing.
    // Why: This is the listing that carries it, which is the state the control above has to reach.
    carrying_listing.push(String::from(planted_read.as_str()));
    assert!(
        the_reads_the_listing_lacks(&carrying_listing, &planted_reads).is_empty(),
        "a read the listing holds has to pass, or the control above cannot pass"
    );
}

/// A test module's file is not a source the package compiles,
/// and a release source and a file that is no Rust source are told apart from it.
#[test]
fn a_test_modules_file_is_not_a_source_the_package_compiles() {
    assert!(
        a_shipped_source_holds_release_code(
            "src/toolchain/manager_installs/what_a_rustup_name_names.rs"
        ),
        "a release source is one `cargo package`'s verification compiles"
    );
    assert!(
        !a_shipped_source_holds_release_code("src/toolchain/manager_installs_tests.rs"),
        "a file whose name ends `_tests.rs` is compiled into the test binary alone"
    );
    assert!(
        !a_shipped_source_holds_release_code("README.md"),
        "a file that is no Rust source is compiled by nothing"
    );
}
