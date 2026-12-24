//! What:
//!     Starts the built `monochromatic-browserslist` program with a home folder,
//!     a lock,
//!     a cache and a config file of its own,
//!     and reads its exit status and its two output streams.
//! Why:
//!     The tests inside `src/` call `cli::run`.
//!     Only a started program shows what `main` does with an answer or an error.
//!
//!     No test here uses the network:
//!     the registry it names is refused before a connection is opened.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('monochromatic-browserslist', () => { /* spawnSync the built program */ });
//! ```

/// Import the trait that gives the base64 codec its `encode` method.
/// What:
///     `base64` is a library that writes bytes as letters and digits and back.
///     A trait is a set of methods a type can have,
///     much like a TS interface,
///     and its methods can be called only where the trait is imported.
///     `Engine` is the trait with `encode` and `decode`.
/// Why:
///     A lock states each tarball's digest in base64.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Buffer.from(bytes).toString('base64')`.
/// ```
use base64::Engine;

/// Import the standard base64 alphabet.
/// What:
///     `STANDARD` is the ready-made codec with the usual alphabet and `=` padding.
///     Its siblings write addresses-safe or unpadded forms.
/// Why:
///     The npm registry states digests in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the `'base64'` argument of `toString`.
/// ```
use base64::engine::general_purpose::STANDARD;

/// Import the type of the lock file.
/// What:
///     `DataLock` is the crate's own record of the two pinned packages and the Firefox ESR value,
///     and it can write itself as the lock's JSON.
/// Why:
///     The test's lock is written the way the program's `update` writes one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DataLock } from '../src/lib';
/// ```
use monochromatic_browserslist::DataLock;

/// Import the type of one pinned package.
/// What:
///     `PinnedPackage` holds a package's name,
///     version and digest.
/// Why:
///     A `DataLock` is built from two of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PinnedPackage } from '../src/lib';
/// ```
use monochromatic_browserslist::PinnedPackage;

/// Import the type of any JSON value.
/// What:
///     `serde_json` is the usual JSON library of Rust,
///     and `Value` is one parsed JSON value of whatever shape.
///     Its alternative is a struct with named fields,
///     filled by the same library.
/// Why:
///     The tests read a few members of the recorded answers and compare the program's output as JSON,
///     not as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The `unknown` that `JSON.parse` gives back.
/// ```
use serde_json::Value;

/// Import the trait that gives a hash function its `digest` method.
/// What:
///     `sha2` is a library of the SHA-2 hash functions,
///     and `Digest` is the trait they share.
/// Why:
///     `Sha512::digest` can be called only where this trait is imported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::Digest;

/// Import the SHA-512 hash function.
/// What:
///     `Sha512` is the 64-byte member of the family;
///     `Sha256` and `Sha384` are its siblings.
/// Why:
///     The lock pins SHA-512 digests,
///     and a cached tarball is named after one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `createHash('sha512')`.
/// ```
use sha2::Sha512;

/// Import the file system calls.
/// What:
///     `std` is the library that ships with Rust,
///     and `fs` is its module of file system calls
///     (a module is a named group of items).
/// Why:
///     The tests write the lock,
///     the config and the cache the program reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// Import the type of a borrowed file system path.
/// What:
///     `Path` is a view of a path that someone else owns.
///     Its sibling `PathBuf` owns its text and can grow.
/// Why:
///     The helpers only read the folder they are given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has no path type: a path is a `string`.
/// ```
use std::path::Path;

/// Import the builder that starts another program.
/// What:
///     `Command` collects a program,
///     its arguments,
///     its variables and its working folder,
///     and then starts it.
///     Its sibling `Child` is a program that already runs.
/// Why:
///     The tests start the built program the way a shell does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the record of a finished program.
/// What:
///     `Output` holds the exit status and the bytes of both output streams.
///     Its sibling `ExitStatus` holds the status alone.
/// Why:
///     Every test reads all three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::Output;

/// What:
///     The answers npm `browserslist` 4.29.5 gave in a container,
///     with the data revision it ran on,
///     from `conformance/expected.json`.
///     `include_str!` is a macro (the `!` marks one) that pastes a file's text into the test while it is built,
///     and `&str` is borrowed text;
///     its sibling `String` owns its text.
/// Why:
///     The expected answer is recorded from the real npm package,
///     not typed in here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import expectedText from '../conformance/expected.json' with { type: 'text' };
/// ```
const EXPECTED: &str = include_str!("../conformance/expected.json");

/// `agents.js` of the recorded `caniuse-lite` revision,
/// pasted in the same way.
const AGENTS_JS: &str = include_str!("../fixtures/data/agents.js.txt");

/// `browsers.js` of the recorded `caniuse-lite` revision.
const BROWSERS_JS: &str = include_str!("../fixtures/data/browsers.js.txt");

/// `browserVersions.js` of the recorded `caniuse-lite` revision.
const BROWSER_VERSIONS_JS: &str = include_str!("../fixtures/data/browserVersions.js.txt");

/// `envs.json` of the recorded `node-releases` revision.
const ENVS_JSON: &str = include_str!("../fixtures/data/envs.json.txt");

/// What:
///     A registry the program refuses before it opens a connection,
///     because it fetches plain `http` from this machine only.
///     No network resolves a name that ends in `.invalid`.
/// Why:
///     A cache that was not used shows up at once as a failure,
///     and nothing leaves the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REFUSED_REGISTRY = 'http://registry.invalid';
/// ```
const REFUSED_REGISTRY: &str = "http://registry.invalid";

/// What:
///     The status of a start that failed.
///     `i32` is a whole number that may be negative;
///     `u32` and `i64` are its siblings.
/// Why:
///     `i32` is the type an exit status is reported in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAILED = 1;
/// ```
const FAILED: i32 = 1;

/// What:
///     `struct` declares a record with named fields,
///     here one recorded case and the lock and tarballs that go with it.
///     `String` is owned text (sibling:
///     borrowed `&str`),
///     `Vec<u8>` is an owned growable list of bytes (siblings:
///     `&[u8]` and `[u8; 64]`).
/// Why:
///     Both `resolve` tests start from the same case.
///     The record owns everything,
///     so it outlives the function that builds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepositoryCase = {
///   config: string; wanted: unknown; lock: string;
///   caniuseVersion: string; caniuseLite: Uint8Array; nodeReleases: Uint8Array;
/// };
/// ```
struct RepositoryCase {
    /// The text of the `.browserslistrc` this repository uses.
    config: String,
    /// The targets npm `browserslist` answered for it.
    wanted: Value,
    /// The text of a lock that pins the two tarballs.
    lock: String,
    /// The `caniuse-lite` version the lock pins.
    caniuse_version: String,
    /// The `caniuse-lite` tarball.
    caniuse_lite: Vec<u8>,
    /// The `node-releases` tarball.
    node_releases: Vec<u8>,
}

/// What:
///     `fn fresh_folder() -> tempfile::TempDir` makes one disposable folder
///     holding an empty `home` and an empty `cache` folder.
///     `->` names the type that comes back.
///     `TempDir` is a folder that is deleted when the value holding it goes away;
///     its siblings are `PathBuf` (a name only) and `NamedTempFile` (one file).
/// Why:
///     Each test sees only its own files,
///     and they are gone afterwards,
///     which a `PathBuf` would not do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function freshFolder(): { path: string; [Symbol.dispose](): void };
/// ```
fn fresh_folder() -> tempfile::TempDir {
    // What:     `tempfile::tempdir_in(...)` makes a folder with a random name inside the one given.
    //           `::` steps from a library into what it holds,
    //           `env!("CARGO_TARGET_TMPDIR")` pastes in the scratch folder Cargo keeps under its build folder,
    //           and `.expect("...")` takes the folder out of the result or ends the test with this message.
    // Why:      The folder stays off `/tmp`,
    //           and a machine that cannot make it fails the test instead of passing it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = mkdtempSync(join(buildScratch, 'x-')); // throws on failure
    // ```
    let folder =
        tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a disposable folder");
    // What:     `folder.path()` lends the folder's path,
    //           `.join("home")` builds a new path below it,
    //           and `fs::create_dir` makes that folder.
    // Why:      The program is told that this is the home folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(join(folder.path, 'home'));
    // ```
    fs::create_dir(folder.path().join("home")).expect("make the home folder");
    // The folder the program is told to keep tarballs in.
    fs::create_dir(folder.path().join("cache")).expect("make the cache folder");
    return folder;
}

/// What:
///     `fn start_program(folder: &Path, arguments: &[&str]) -> Output` starts the built program with the arguments,
///     waits for its end and gives back what it did.
///     `&` lends a value instead of giving it away.
///     `&[&str]` is a borrowed list of borrowed texts;
///     its siblings are `Vec<String>` (owns everything) and `[&str; 2]` (a length fixed in the type).
/// Why:
///     Every test starts the program here,
///     so every start is cut off from this machine's settings the same way.
///     A borrowed list of any length is enough,
///     because nothing keeps the arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startProgram(folder: string, args: readonly string[]): SpawnSyncReturns<Buffer>;
/// ```
fn start_program(
    folder: &Path,
    arguments: &[&str],
) -> Output {
    // What:     `Command::new(...)` begins the description of a program to start.
    //           `env!("CARGO_BIN_EXE_monochromatic-browserslist")` is the path of the program Cargo built
    //           for this run.
    //           `mut` lets the next lines change `command`.
    // Why:      The test starts what was just built,
    //           not whatever is installed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = { file: builtProgramPath, args: [], options: {} };
    // ```
    let mut command = Command::new(env!("CARGO_BIN_EXE_monochromatic-browserslist"));
    // What:     `env_clear` drops every variable the test inherited,
    //           `env` sets one,
    //           `current_dir` sets the working folder and `args` adds each entry of the list.
    // Why:      Neither this machine's settings nor the real home folder and its cache reach the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.options = { env: { HOME: join(folder, 'home') }, cwd: folder };
    // command.args.push(...args);
    // ```
    command
        .env_clear()
        .env("HOME", folder.join("home"))
        .current_dir(folder)
        .args(arguments);
    // What:     `output()` starts the program,
    //           waits for its end and collects both streams.
    //           `.expect` ends the test with the program's name when it cannot be started.
    // Why:      Every test needs the status and both streams, so it waits for the end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return spawnSync(command.file, command.args, command.options);
    // ```
    return command
        .output()
        .expect("start the built monochromatic-browserslist program");
}

/// What:
///     `fn text_of(bytes: &[u8]) -> String` reads bytes a program wrote as text.
///     `u8` is one byte and `&[u8]` a borrowed run of them.
/// Why:
///     A failed assertion then shows words instead of a list of numbers.
///     The result is an owned `String`,
///     not a borrowed `&str`,
///     so it can be kept and searched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textOf(bytes: Uint8Array): string { return new TextDecoder().decode(bytes); }
/// ```
fn text_of(bytes: &[u8]) -> String {
    // What:     `from_utf8_lossy` reads the bytes as UTF-8 and puts a replacement mark for any that are not,
    //           and `into_owned` makes the result own its text.
    // Why:      A broken byte shows up in the failure message instead of hiding the rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new TextDecoder('utf-8').decode(bytes);
    // ```
    return String::from_utf8_lossy(bytes).into_owned();
}

/// What:
///     `fn packed(entries: &[(&str, &str)]) -> Vec<u8>` packs files into a gzip-compressed tar,
///     the format of an npm tarball.
///     `(&str, &str)` is a pair,
///     here a file's path and its text,
///     like a TS tuple.
///     `Vec<u8>` is an owned list of bytes;
///     `&[u8]` is its borrowed sibling.
/// Why:
///     The program reads its data out of tarballs,
///     and the repository commits the files and not the tarballs.
///     The bytes are new,
///     so the caller has to own them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packed(entries: [path: string, text: string][]): Uint8Array;
/// ```
fn packed(entries: &[(&str, &str)]) -> Vec<u8> {
    // What:     `flate2` is a compression library:
    //           `GzEncoder` compresses what is written into it,
    //           here into `Vec::new()`,
    //           an empty list of bytes.
    //           `tar` is the archive library:
    //           `Builder` writes an archive into that encoder.
    //           `Compression::fast()` picks speed over size.
    // Why:      The same two libraries the program reads with,
    //           so no extra program has to be installed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const builder = tarBuilder(gzipStream(collect, { level: 'fast' }));
    // ```
    let mut builder = tar::Builder::new(flate2::write::GzEncoder::new(
        Vec::new(),
        flate2::Compression::fast(),
    ));
    // What:     `for (path, contents) in entries` takes each pair apart into two names.
    // Why:      Each member needs both its path and its text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [path, contents] of entries) {}
    // ```
    for (path, contents) in entries {
        // What:     A tar header says what a member is.
        //           `new_gnu()` makes an empty one of the GNU kind,
        //           and the `set_...` calls fill in size,
        //           permission bits (`0o644` is octal) and "ordinary file".
        //           `as u64` turns the length into the unsigned 64-bit number the header takes.
        // Why:      The program refuses anything that is not an ordinary file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const header = { size: contents.length, mode: 0o644, type: 'file' };
        // ```
        let mut header = tar::Header::new_gnu();
        header.set_size(contents.len() as u64);
        header.set_mode(0o644);
        // `::` reaches the "ordinary file" kind among the kinds a tar member can have.
        header.set_entry_type(tar::EntryType::Regular);
        // What:     `&mut header` lends the header to be completed,
        //           and `as_bytes()` lends the text as bytes.
        // Why:      The archive writes the path and a checksum into the header, so it needs the right to change it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // builder.append(header /* changed by the call */, path, Buffer.from(contents));
        // ```
        builder
            .append_data(&mut header, path, contents.as_bytes())
            .expect("add a member to the tarball");
    }
    // What:     `into_inner()` closes the archive and gives the encoder back;
    //           `finish()` closes the compression and gives the bytes back.
    // Why:      Both write their last bytes at this point.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return builder.finish();
    // ```
    return builder
        .into_inner()
        .expect("finish the archive")
        .finish()
        .expect("finish the compression");
}

/// What:
///     `fn two_hex_digits(byte: &u8) -> String` writes one byte as two hexadecimal digits.
///     `&u8` lends one byte.
/// Why:
///     A cached tarball's name is its digest written this way.
///     It returns an owned `String` because the text is new.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function twoHexDigits(byte: number): string { return byte.toString(16).padStart(2, '0'); }
/// ```
fn two_hex_digits(byte: &u8) -> String {
    // What:     `format!` builds text from a pattern;
    //           `{byte:02x}` is "in hexadecimal,
    //           at least two digits,
    //           zero filled".
    // Why:      A digest is written two digits to a byte, and a small byte must keep its leading zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return byte.toString(16).padStart(2, '0');
    // ```
    return format!("{byte:02x}");
}

/// What:
///     The path of a tarball inside the cache folder:
///     its SHA-512 digest in hexadecimal,
///     then `.tgz`,
///     the layout the README gives under "Data lock and cache".
///     `PathBuf` is an owned path;
///     `Path` is its borrowed sibling.
/// Why:
///     The path is new,
///     so the caller has to own it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cachedPath(cache: string, tarball: Uint8Array): string;
/// ```
fn cached_path(
    cache: &Path,
    tarball: &[u8],
) -> std::path::PathBuf {
    // What:     `Sha512::digest(tarball)` hashes the bytes.
    //           `.iter()` walks the digest byte by byte,
    //           `.map(two_hex_digits)` turns each into text,
    //           and `.collect()` joins the pieces into the `String` named on the left.
    // Why:      The cache finds a tarball by this text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const digest = [...createHash('sha512').update(tarball).digest()].map(twoHexDigits).join('');
    // ```
    let digest: String = Sha512::digest(tarball).iter().map(two_hex_digits).collect();
    // `format!` adds the ending and `join` puts the name below the cache folder.
    return cache.join(format!("{digest}.tgz"));
}

/// What:
///     `fn pinned(name, version, tarball) -> PinnedPackage` is the lock's entry for a tarball:
///     its name,
///     its version and `sha512-` followed by its digest in base64.
/// Why:
///     The program checks every cached byte against this entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pinned(name: string, version: string, tarball: Uint8Array): PinnedPackage;
/// ```
fn pinned(
    name: &str,
    version: &str,
    tarball: &[u8],
) -> PinnedPackage {
    // What:     `STANDARD.encode(...)` writes the digest in base64,
    //           and `as_slice()` lends the digest as a run of bytes.
    // Why:      The lock states the digest in this form, and the program compares the cached bytes with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const digest = createHash('sha512').update(tarball).digest('base64');
    // ```
    let digest = STANDARD.encode(Sha512::digest(tarball).as_slice());
    // What:     `PinnedPackage { ... }` fills the record.
    //           `to_string()` copies borrowed text into the owned text the record keeps.
    // Why:      The record outlives the borrowed arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name, version, integrity: `sha512-${digest}` };
    // ```
    return PinnedPackage {
        // `to_string()` makes the record its own copy of the name.
        name: name.to_string(),
        // `to_string()` again, for the version.
        version: version.to_string(),
        // `format!` puts the algorithm's name in front of the digest.
        integrity: format!("sha512-{digest}"),
    };
}

/// What:
///     `fn repository_case() -> RepositoryCase` reads the recorded case named `repository file`
///     and builds the two tarballs and the lock for the data it was recorded on.
/// Why:
///     A daily update rewrites the recorded answers and the data files together,
///     so reading both keeps this test true after one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repositoryCase(): RepositoryCase;
/// ```
fn repository_case() -> RepositoryCase {
    // What:     `serde_json::from_str(...)` parses JSON text,
    //           and `: Value` asks for a value of any shape.
    // Why:      The expected answer and the data revision are read out of the recorded file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = JSON.parse(EXPECTED);
    // ```
    let recorded: Value = serde_json::from_str(EXPECTED).expect("parse expected.json");
    // `&recorded["cases"][0]` lends the first recorded case without copying it.
    let case = &recorded["cases"][0];
    // `assert_eq!`: the case read is the one for the file this repository uses.
    assert_eq!(case["name"], "repository file");
    // What:     `as_str()` gives the text of a JSON string,
    //           or nothing when the value is not a string,
    //           and `.expect` ends the test in that case.
    // Why:      The lock names the revision the answers were recorded on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const caniuseVersion = expectString(recorded.caniuseLite);
    // ```
    let caniuse_version = recorded["caniuseLite"]
        .as_str()
        .expect("caniuseLite version");
    // `as_str()` and `.expect`, as for the `caniuse-lite` version.
    let node_version = recorded["nodeReleases"]
        .as_str()
        .expect("nodeReleases version");
    // What:     `strip_prefix` cuts `firefox ` off the front of the entry and leaves the major version.
    // Why:      The lock gets an ESR value of the major version npm answered with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const major = recorded.npmFirefoxEsr.slice('firefox '.length);
    // ```
    let major = recorded["npmFirefoxEsr"]
        .as_str()
        .and_then(without_firefox_prefix)
        .expect("npm's Firefox ESR entry");
    // What:     `&[(...), (...)]` lends a list of pairs:
    //           where each file sits inside the npm package,
    //           and its text.
    // Why:      These are the paths the program looks for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const caniuseLite = packed([['package/data/agents.js', AGENTS_JS] /* and so on */]);
    // ```
    let caniuse_lite = packed(&[
        ("package/data/agents.js", AGENTS_JS),
        ("package/data/browsers.js", BROWSERS_JS),
        ("package/data/browserVersions.js", BROWSER_VERSIONS_JS),
    ]);
    // `&[...]` lends a list of one pair: the `node-releases` package holds one file that is read.
    let node_releases = packed(&[("package/data/processed/envs.json", ENVS_JSON)]);
    // What:     `DataLock { ... }.to_json()` fills the lock record and writes it as the lock file's text.
    //           `&caniuse_lite` lends the tarball to be hashed.
    // Why:      The program reads its versions and digests from this file only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lock = toJson({ caniuseLite: pinned(/* */), nodeReleases: pinned(/* */), firefoxEsr });
    // ```
    let lock = DataLock {
        // `&caniuse_lite` lends the tarball to be hashed.
        caniuse_lite: pinned("caniuse-lite", caniuse_version, &caniuse_lite),
        // `&node_releases` lends the second tarball.
        node_releases: pinned("node-releases", node_version, &node_releases),
        // `format!` shapes the major version as an ESR version number.
        firefox_esr: format!("{major}.0.0esr"),
    }
    .to_json();
    // What:     `RepositoryCase { ... }` fills the record declared at the top.
    //           `clone()` copies the recorded answer out of the parsed file,
    //           which goes away when this function ends.
    //           npm's answer is the one recorded with Node.js pre-releases removed,
    //           the difference the README names.
    // Why:      The tests take the config, the lock, the tarballs and the answer from one value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { config: case_.config, wanted: case_.npmPrereleaseFiltered.result /* and the rest */ };
    // ```
    return RepositoryCase {
        // `as_str()`, `.expect` and `to_string()` take the config out of the parsed file as owned text.
        config: case["config"].as_str().expect("config text").to_string(),
        // `clone()` copies the recorded targets.
        wanted: case["npmPrereleaseFiltered"]["result"].clone(),
        lock,
        // `to_string()` copies the version text, which is borrowed from the parsed file.
        caniuse_version: caniuse_version.to_string(),
        caniuse_lite,
        node_releases,
    };
}

/// What:
///     `fn without_firefox_prefix(entry: &str) -> Option<&str>` cuts `firefox ` off a target entry.
///     `Option<&str>` is "a borrowed text or nothing",
///     like `string | undefined`;
///     an owned `Option<String>` is its sibling.
/// Why:
///     The text stays part of the entry,
///     so nothing has to be copied,
///     and an entry of another shape gives nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutFirefoxPrefix(entry: string): string | undefined;
/// ```
fn without_firefox_prefix(entry: &str) -> Option<&str> {
    // `strip_prefix` gives the rest of the text,
    // or nothing when the text does not begin that way.
    return entry.strip_prefix("firefox ");
}

/// What:
///     `fn resolve(folder: &Path, case: &RepositoryCase) -> Output` writes the case's lock and config
///     into the folder and starts `resolve` on them,
///     with the folder's cache and the refused registry.
/// Why:
///     The two `resolve` tests differ only in what the cache holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolve(folder: string, case_: RepositoryCase): SpawnSyncReturns<Buffer>;
/// ```
fn resolve(
    folder: &Path,
    case: &RepositoryCase,
) -> Output {
    // What:     `fs::write` creates a file with the given text.
    //           `&case.lock` lends the text.
    // Why:      The program reads both from the folder it runs in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.writeFileSync(join(folder, 'lock.json'), case_.lock);
    // ```
    fs::write(folder.join("lock.json"), &case.lock).expect("write the lock");
    // `&case.config` lends the config text to the second write.
    fs::write(folder.join(".browserslistrc"), &case.config).expect("write the config");
    // Paths are given relative to the folder the program runs in,
    // as a person at a shell gives them.
    return start_program(
        folder,
        &[
            "resolve",
            "--config",
            ".browserslistrc",
            "--lock",
            "lock.json",
            "--cache-dir",
            "cache",
            "--registry",
            REFUSED_REGISTRY,
        ],
    );
}

/// What:
///     `#[test]` marks a function that the test runner calls.
/// Why:
///     A word the program does not know is a mistake of the command line:
///     it fails,
///     prints nothing that a pipe would take for an answer,
///     and says which word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a word it does not know', () => {});
/// ```
#[test]
fn a_word_it_does_not_know_is_a_command_line_error() {
    let folder = fresh_folder();
    // `folder.path()` lends the path and `&["frobnicate"]` lends a list of one.
    let output = start_program(folder.path(), &["frobnicate"]);
    // `&output.stderr` lends the bytes to be read as text.
    let errors = text_of(&output.stderr);
    // What:     `assert_eq!` ends the test when its two sides differ.
    //           `Some(FAILED)` is "there is a status, and it is that one":
    //           `code()` gives `None` for a program that a signal ended.
    //           `"{errors}"` is shown on failure.
    // Why:      A script tells success from failure by this status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(output.status, FAILED, errors);
    // ```
    assert_eq!(output.status.code(), Some(FAILED), "{errors}");
    // `&output.stdout`: nothing is on standard output.
    assert_eq!(text_of(&output.stdout), "");
    // What:     `assert!` ends the test when its condition is false;
    //           `starts_with` and `contains` look for text at the front and anywhere.
    // Why:      The message has to say that the command line was at fault and which word it was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.ok(errors.startsWith('error: command line:'), errors);
    // ```
    assert!(errors.starts_with("error: command line:"), "{errors}");
    // `assert!`: the refused word is named, in quotes.
    assert!(errors.contains("\"frobnicate\""), "{errors}");
}

/// What:
///     `resolve` with both tarballs in the cache.
/// Why:
///     It has to succeed without any registry and answer what npm `browserslist` answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers from a filled cache', () => {});
/// ```
#[test]
fn resolve_answers_from_a_filled_cache_what_npm_browserslist_answered() {
    let folder = fresh_folder();
    let case = repository_case();
    // `join` builds the path of the cache folder that `fresh_folder` made.
    let cache = folder.path().join("cache");
    // `&case.caniuse_lite` and `&case.node_releases` lend each tarball in turn.
    for tarball in [&case.caniuse_lite, &case.node_releases] {
        // `&cache` lends the cache folder to the helper.
        fs::write(cached_path(&cache, tarball), tarball).expect("fill the cache");
    }
    // `&case` lends the case.
    let output = resolve(folder.path(), &case);
    // `&output.stderr` lends the bytes to be read as text.
    let errors = text_of(&output.stderr);
    // `Some(0)`: there is a status, and it is success.
    assert_eq!(output.status.code(), Some(0), "{errors}");
    // `assert_eq!`: success is silent on standard error.
    assert_eq!(errors, "");
    // `&text_of(...)` lends the printed text to the parser.
    // The answer is compared as a list of targets, so a change of spacing alone does not fail the test.
    let answer: Value = serde_json::from_str(&text_of(&output.stdout)).expect("the answer is JSON");
    // `assert_eq!` compares the two JSON values member by member.
    assert_eq!(answer, case.wanted);
}

/// What:
///     `resolve` with nothing in the cache and no registry to fetch from.
/// Why:
///     It has to fail and name the tarball it lacks.
///     This also shows that the filled-cache test got its answer from the cache it filled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('names the tarball an empty cache lacks', () => {});
/// ```
#[test]
fn resolve_with_an_empty_cache_fails_and_names_the_tarball_it_lacks() {
    let folder = fresh_folder();
    let case = repository_case();
    // `&case` lends the case, whose tarballs stay out of the cache.
    let output = resolve(folder.path(), &case);
    // `&output.stderr` lends the message to be read as text.
    let errors = text_of(&output.stderr);
    // `Some(FAILED)`: there is a status, and it is a failure.
    assert_eq!(output.status.code(), Some(FAILED), "{errors}");
    // `&output.stdout`: nothing is on standard output.
    assert_eq!(text_of(&output.stdout), "");
    // `format!` builds the address from the registry and the version that `case` holds.
    let asked = format!(
        "{REFUSED_REGISTRY}/caniuse-lite/-/caniuse-lite-{}.tgz",
        case.caniuse_version
    );
    // `assert!`: the message is printed the way `main` prints every error.
    assert!(errors.starts_with("error: "), "{errors}");
    // `&asked` lends the text to the search.
    assert!(errors.contains(&asked), "{errors}");
}
