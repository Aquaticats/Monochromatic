// Measurement harness for the revised Rust cli-fy design proposal.
// Run from the repository root:
//   node doc/planning/rust-cli-fy-measurement-2026-12-19/measure-rust-cli-fy.ts <scratch-work-dir>

import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import {
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  realpathSync,
  writeFileSync,
} from 'node:fs';
import { dirname, join } from 'node:path';

const REPO = process.cwd();
const WORK = process.argv[2];
if (WORK === undefined) {
  throw new Error('usage: measure-rust-cli-fy.ts <scratch-work-dir>');
}
mkdirSync(WORK, { recursive: true });

function writeFile(path: string, content: string) {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, content);
}

function run(
  command: string,
  args: string[],
  options: { cwd?: string; env?: Record<string, string>; timeoutMs?: number } = {},
) {
  const started = performance.now();
  const result = spawnSync(command, args, {
    cwd: options.cwd ?? REPO,
    encoding: 'utf8',
    env: { ...process.env, ...(options.env ?? {}) },
    maxBuffer: 64 * 1024 * 1024,
    timeout: options.timeoutMs ?? 240_000,
  });
  const elapsedMs = performance.now() - started;
  if (result.error !== undefined) { throw result.error; }
  return {
    status: result.status,
    stdout: result.stdout ?? '',
    stderr: result.stderr ?? '',
    elapsedMs,
  };
}

function stats(values: number[]) {
  const sorted = [...values].sort((a, b) => a - b);
  const count = values.length;
  const mean = values.reduce((sum, value) => sum + value, 0) / count;
  const squared = values.reduce((sum, value) => sum + ((value - mean) ** 2), 0);
  return {
    count,
    minMs: sorted[0],
    medianMs: count % 2 === 1
      ? sorted[(count - 1) / 2]
      : (sorted[count / 2 - 1] + sorted[count / 2]) / 2,
    maxMs: sorted[count - 1],
    meanMs: mean,
    sampleStddevMs: Math.sqrt(squared / (count - 1)),
    populationStddevMs: Math.sqrt(squared / count),
  };
}

function maskIdentity(text: string) {
  return text.replaceAll(/FsId\("[^"]*"\)/g, 'FsId("<identity>")');
}

function fnv1a(text: string) {
  let hash = 14695981039346656037n;
  for (const byte of Buffer.from(text)) {
    hash ^= BigInt(byte);
    hash = (hash * 1099511628211n) & 0xffffffffffffffffn;
  }
  return hash.toString(16).padStart(16, '0');
}

function parsePackageVersions(lockText: string) {
  const packages: Record<string, string> = {};
  for (const block of lockText.split('[[package]]').slice(1)) {
    const nameMatch = block.match(/name = "([^"]+)"/);
    const versionMatch = block.match(/version = "([^"]+)"/);
    if (nameMatch !== null && versionMatch !== null) {
      packages[nameMatch[1]] = versionMatch[1];
    }
  }
  return packages;
}

function toolchainVersions() {
  return {
    cargo: run('cargo', ['--version']).stdout.trim(),
    rustc: run('rustc', ['--version']).stdout.trim(),
    stableCargo: run('rustup', ['run', 'stable', 'cargo', '--version']).stdout.trim(),
    stableRustc: run('rustup', ['run', 'stable', 'rustc', '--version']).stdout.trim(),
  };
}

function packageAndLibFromManifest(text: string) {
  const packageMatch = text.match(/^\[package\][\s\S]*?^name\s*=\s*"([^"]+)"/m);
  if (packageMatch === null) { return null; }
  const packageName = packageMatch[1];
  const libSection = text.match(/^\[lib\]([\s\S]*?)(?=\n\[|$(?![\s\S]))/m);
  let libName = packageName.replaceAll('-', '_');
  if (libSection !== null) {
    const libNameMatch = libSection[1].match(/^\s*name\s*=\s*"([^"]+)"/m);
    if (libNameMatch !== null) { libName = libNameMatch[1]; }
  }
  return { packageName, libName };
}

function repositoryFacts() {
  const tracked = run('git', ['ls-files', 'package/**/Cargo.toml']);
  const manifests = tracked.stdout.split('\n')
    .filter((line) => line !== '' && !line.includes('/vendor/'));
  const parseStarted = performance.now();
  const parsed = manifests.map((relative) => {
    const text = readFileSync(join(REPO, relative), 'utf8');
    const names = packageAndLibFromManifest(text);
    return {
      manifest: relative,
      hasWorkspace: /^\[workspace\]/m.test(text),
      packageName: names?.packageName ?? null,
      libName: names?.libName ?? null,
    };
  });
  const manifestParseMs = performance.now() - parseStarted;
  const mismatches = parsed.filter((entry) =>
    entry.packageName !== null
    && entry.libName !== null
    && entry.packageName.replaceAll('-', '_') !== entry.libName);
  const metadataChecks = mismatches.map((entry) => {
    const metadata = run('cargo', [
      'metadata', '--no-deps', '--format-version', '1',
      '--manifest-path', join(REPO, entry.manifest),
    ]);
    if (metadata.status !== 0) {
      return { manifest: entry.manifest, exit: metadata.status, stderr: metadata.stderr };
    }
    const value = JSON.parse(metadata.stdout);
    const pkg = value.packages[0];
    const libTarget = pkg.targets.find((target: { kind: string[] }) => target.kind.includes('lib'));
    return { manifest: entry.manifest, packageName: pkg.name, libName: libTarget?.name ?? null };
  });
  const rootMetadata = run('cargo', ['metadata', '--format-version', '1']);
  return {
    rootManifestExists: existsSync(join(REPO, 'Cargo.toml')),
    manifestListingMs: tracked.elapsedMs,
    manifestParseMs,
    trackedPackageManifests: manifests.length,
    withoutWorkspace: parsed.filter((entry) => !entry.hasWorkspace).map((entry) => entry.manifest),
    monochromaticPackageNames: parsed.filter((entry) => entry.packageName?.startsWith('monochromatic-')).length,
    mismatchedLibNames: mismatches.map((entry) => ({
      manifest: entry.manifest,
      packageName: entry.packageName,
      libName: entry.libName,
    })),
    metadataChecks,
    rootMetadata: { status: rootMetadata.status, stderr: rootMetadata.stderr.trim() },
  };
}

function coverageProbe() {
  const crates = [
    { name: 'fs-id', manifest: 'package/fs-id/core-rust/Cargo.toml', lib: 'monochromatic_fs_id' },
    { name: 'jsonc-edit', manifest: 'package/jsonc-edit/core-rust/Cargo.toml', lib: 'monochromatic_jsonc_edit' },
    { name: 'forbidden-strings-core', manifest: 'package/forbidden-strings/core/Cargo.toml', lib: 'forbidden_regex' },
    { name: 'file-enforcer-core', manifest: 'package/file-enforcer/core-rust/Cargo.toml', lib: 'monochromatic_file_enforcer' },
  ];
  const simplePrimitives = new Set([
    'bool', 'char', 'str', 'i8', 'i16', 'i32', 'i64', 'i128', 'isize',
    'u8', 'u16', 'u32', 'u64', 'u128', 'usize', 'f32', 'f64',
  ]);
  const isSimpleType = (type: any): boolean => {
    if (type === null || type === undefined) { return false; }
    if (type.primitive !== undefined) { return simplePrimitives.has(type.primitive); }
    if (type.borrowed_ref !== undefined) {
      return type.borrowed_ref.is_mutable === false && isSimpleType(type.borrowed_ref.type);
    }
    if (type.resolved_path !== undefined) {
      const path = type.resolved_path.path;
      return path === 'std::string::String' || path === 'String'
        || path === 'std::path::Path' || path === 'Path'
        || path === 'std::path::PathBuf' || path === 'PathBuf';
    }
    return false;
  };
  const results: Record<string, unknown> = {};
  for (const crate of crates) {
    const dir = join(WORK, 'coverage', crate.name);
    const target = join(dir, 'target');
    const build = join(dir, 'build');
    const result = run('cargo', [
      'rustdoc', '--offline', '--manifest-path', join(REPO, crate.manifest), '--lib', '--',
      '-Z', 'unstable-options', '--output-format', 'json',
    ], { env: { CARGO_TARGET_DIR: target, CARGO_BUILD_BUILD_DIR: build } });
    if (result.status !== 0) {
      results[crate.name] = { exit: result.status, stderr: result.stderr };
      continue;
    }
    const jsonPath = join(target, 'doc', `${crate.lib}.json`);
    const raw = readFileSync(jsonPath, 'utf8');
    const doc = JSON.parse(raw);
    const associated = new Set<string>();
    for (const item of Object.values(doc.index) as any[]) {
      if (item.inner?.impl?.items !== undefined) {
        for (const id of item.inner.impl.items) { associated.add(String(id)); }
      }
      if (item.inner?.trait?.items !== undefined) {
        for (const id of item.inner.trait.items) { associated.add(String(id)); }
      }
    }
    const freeFunctions: { path: string; callable: boolean }[] = [];
    for (const [id, entry] of Object.entries(doc.paths) as [string, any][]) {
      if (entry.crate_id !== 0 || entry.kind !== 'function' || associated.has(id)) { continue; }
      const item = doc.index[id];
      if (item === undefined || item.inner?.function === undefined || item.visibility !== 'public') { continue; }
      const callable = item.inner.function.sig.inputs
        .every(([, type]: [string, any]) => isSimpleType(type));
      freeFunctions.push({ path: entry.path.join('::'), callable });
    }
    results[crate.name] = {
      exit: 0,
      coldRustdocMs: result.elapsedMs,
      bytes: Buffer.byteLength(raw),
      formatVersion: doc.format_version,
      publicFreeFunctions: freeFunctions.length,
      callableBySimpleAdapter: freeFunctions.filter((entry) => entry.callable).length,
      callableNames: freeFunctions.filter((entry) => entry.callable).map((entry) => entry.path),
    };
  }
  const values = Object.values(results) as any[];
  return {
    totals: {
      publicFreeFunctions: values.reduce((sum, value) => sum + value.publicFreeFunctions, 0),
      callableBySimpleAdapter: values.reduce((sum, value) => sum + value.callableBySimpleAdapter, 0),
    },
    crates: results,
  };
}

function lockAndFreshnessProbe() {
  const root = join(WORK, 'freshness');
  writeFile(join(root, 'dep-lib/Cargo.toml'), `[package]
name = "dep-lib"
version = "0.1.0"
edition = "2024"

[workspace]

[lib]
name = "dep_lib"
`);
  writeFile(join(root, 'dep-lib/src/lib.rs'), `pub fn value() -> &'static str {
    return include_str!("data.txt");
}
`);
  writeFile(join(root, 'dep-lib/src/data.txt'), 'data-one\n');
  writeFile(join(root, 'root-lib/Cargo.toml'), `[package]
name = "root-lib"
version = "0.1.0"
edition = "2024"
build = "build.rs"

[workspace]

[lib]
name = "root_lib"

[dependencies]
dep-lib = { path = "../dep-lib" }
`);
  writeFile(join(root, 'root-lib/build.rs'), `fn main() {
    println!("cargo::rerun-if-changed=build-input.txt");
    let value = std::fs::read_to_string("build-input.txt").unwrap_or_else(|_| "missing".to_owned());
    println!("cargo::rustc-env=PROBE_BUILD_VALUE={}", value.trim());
}
`);
  writeFile(join(root, 'root-lib/build-input.txt'), 'build-one\n');
  writeFile(join(root, 'root-lib/src/lib.rs'), `pub fn value() -> &'static str {
    return dep_lib::value();
}

pub fn built() -> &'static str {
    return env!("PROBE_BUILD_VALUE");
}
`);
  writeFile(join(root, 'generated/Cargo.toml'), `[package]
name = "cli_fy_probe_generated"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
root-lib = { path = "../root-lib" }
`);
  writeFile(join(root, 'generated/src/main.rs'), `fn main() {
    println!("{}|{}", root_lib::value(), root_lib::built());
}
`);
  const manifest = join(root, 'generated/Cargo.toml');
  const target = join(root, 'target');
  const build = join(root, 'build');
  const env = { CARGO_TARGET_DIR: target, CARGO_BUILD_BUILD_DIR: build };
  const binary = join(target, 'debug/cli_fy_probe_generated');
  const buildAndRun = () => {
    const built = run('cargo', [
      'build', '--offline', '--locked', '--manifest-path', manifest, '--target-dir', target,
    ], { env });
    const called = run(binary, [], { env });
    return {
      buildStatus: built.status,
      buildMs: built.elapsedMs,
      status: called.status,
      output: called.stdout.trim(),
    };
  };
  const firstBuild = run('cargo', [
    'build', '--offline', '--manifest-path', manifest, '--target-dir', target,
  ], { env });
  const firstRun = run(binary, [], { env });
  writeFile(join(root, 'dep-lib/src/data.txt'), 'data-two\n');
  const afterInclude = buildAndRun();
  writeFile(join(root, 'root-lib/build-input.txt'), 'build-two\n');
  const afterBuildScript = buildAndRun();
  writeFile(join(root, 'dep-lib/src/lib.rs'), `pub fn value() -> &'static str {
    return "source-two";
}
`);
  const afterPathDependencySource = buildAndRun();
  return {
    firstBuildStatus: firstBuild.status,
    firstOutput: firstRun.stdout.trim(),
    afterIncludeTargetChange: afterInclude,
    afterBuildScriptInputChange: afterBuildScript,
    afterPathDependencySourceChange: afterPathDependencySource,
  };
}

function autorefProbe() {
  const dir = join(WORK, 'autoref');
  const source = join(dir, 'probe.rs');
  writeFile(source, `use std::fmt::{Debug, Display};
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

struct Wrap<T>(T);
struct DebugOnly;
impl Debug for DebugOnly {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return write!(f, "DebugOnly");
    }
}

trait Print {
    fn print(self);
}

impl<T: Debug> Print for &Wrap<T> {
    fn print(self) {
        println!("[debug] {:?}", self.0);
    }
}

impl<T: Display> Print for &&Wrap<T> {
    fn print(self) {
        println!("[display] {}", self.0);
    }
}

impl<T: Debug, E: Debug> Print for &&&Wrap<Result<T, E>> {
    fn print(self) {
        match &self.0 {
            Ok(value) => println!("[result ok] {:?}", value),
            Err(error) => {
                eprintln!("[result err] {:?}", error);
                std::process::exit(1);
            }
        }
    }
}

fn block_on<F: Future>(future: F) -> F::Output {
    let waker = Waker::noop();
    let mut context = Context::from_waker(waker);
    let mut future = pin!(future);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

async fn async_result() -> Result<u32, String> {
    return Ok(5);
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_default();
    if mode == "future" {
        println!("[future] {:?}", block_on(async_result()));
        return;
    }
    if mode == "string" {
        let wrapped = Wrap("str:42".to_owned());
        (&&&wrapped).print();
        return;
    }
    if mode == "debug-only" {
        let wrapped = Wrap(DebugOnly);
        (&&&wrapped).print();
        return;
    }
    if mode == "error" {
        let wrapped = Wrap(Err::<u32, String>("refused".to_owned()));
        (&&&wrapped).print();
        return;
    }
    let wrapped = Wrap(Ok::<u32, String>(42));
    (&&&wrapped).print();
}
`);
  const stableBinary = join(dir, 'probe-stable');
  const nightlyBinary = join(dir, 'probe-nightly');
  const stableCompile = run('rustup', ['run', 'stable', 'rustc', '--edition', '2024', source, '-o', stableBinary]);
  const nightlyCompile = run('rustup', ['run', 'nightly', 'rustc', '--edition', '2024', source, '-o', nightlyBinary]);
  const modes: Record<string, unknown> = {};
  for (const mode of ['ok', 'error', 'string', 'debug-only', 'future']) {
    const called = run(stableBinary, [mode]);
    modes[mode] = { status: called.status, stdout: called.stdout.trim(), stderr: called.stderr.trim() };
  }
  return {
    stableCompileStatus: stableCompile.status,
    nightlyCompileStatus: nightlyCompile.status,
    stableCompileStderr: stableCompile.stderr.trim(),
    modes,
  };
}

function metadataAndHashProbe() {
  const manifest = join(REPO, 'package/fs-id/core-rust/Cargo.toml');
  const noDeps: number[] = [];
  const full: number[] = [];
  for (let round = 0; round < 7; round += 1) {
    const noDepsRun = run('cargo', ['metadata', '--no-deps', '--offline', '--format-version', '1', '--manifest-path', manifest]);
    if (noDepsRun.status !== 0) { throw new Error(noDepsRun.stderr); }
    noDeps.push(noDepsRun.elapsedMs);
    const fullRun = run('cargo', ['metadata', '--offline', '--format-version', '1', '--manifest-path', manifest]);
    if (fullRun.status !== 0) { throw new Error(fullRun.stderr); }
    full.push(fullRun.elapsedMs);
  }
  const hashPaths = (pathspec: string) => {
    const listed = run('git', ['ls-files', pathspec]);
    const files = listed.stdout.split('\n').filter((line) => line.endsWith('.rs'));
    const started = performance.now();
    const hash = createHash('sha256');
    let bytes = 0;
    for (const relative of files) {
      const content = readFileSync(join(REPO, relative));
      bytes += content.length;
      hash.update(content);
    }
    hash.digest('hex');
    return { files: files.length, bytes, elapsedMs: performance.now() - started };
  };
  return {
    noDepsMetadata: { stats: stats(noDeps), timesMs: noDeps },
    fullMetadata: { stats: stats(full), timesMs: full },
    sourceHash: {
      fsId: hashPaths('package/fs-id/core-rust'),
      gitPolicyCli: hashPaths('package/git-policy/cli'),
    },
  };
}

function prototypeToolSource() {
  return `use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, exit};

fn fnv1a(text: &str) -> u64 {
    let mut hash: u64 = 14695981039346656037;
    for byte in text.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(1099511628211);
    }
    return hash;
}

fn run_metadata(manifest: &Path) -> Result<(String, String), String> {
    let output = Command::new("cargo")
        .args(["metadata", "--no-deps", "--format-version", "1", "--manifest-path"])
        .arg(manifest)
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).to_string());
    }
    let json = String::from_utf8_lossy(&output.stdout).to_string();
    let packages_at = json.find("\\"packages\\":[").ok_or_else(|| "no packages".to_owned())?;
    let rest = &json[packages_at..];
    let name_key = "\\"name\\":\\"";
    let name_at = rest.find(name_key).ok_or_else(|| "no package name".to_owned())? + name_key.len();
    let name_end = rest[name_at..].find('"').ok_or_else(|| "bad package name".to_owned())? + name_at;
    let package_name = rest[name_at..name_end].to_owned();
    let lib_marker = "\\"kind\\":[\\"lib\\"]";
    let lib_at = json.find(lib_marker).ok_or_else(|| "no lib target".to_owned())?;
    let lib_rest = &json[lib_at..];
    let lib_name_at = lib_rest.find(name_key).ok_or_else(|| "no lib name".to_owned())? + name_key.len();
    let lib_name_end = lib_rest[lib_name_at..].find('"').ok_or_else(|| "bad lib name".to_owned())? + lib_name_at;
    let lib_name = lib_rest[lib_name_at..lib_name_end].to_owned();
    return Ok((package_name, lib_name));
}

fn adapter_source() -> &'static str {
    return r#"
use std::path::Path;

pub trait FromCliArgument<'a>: Sized {
    fn from_cli_argument(word: &'a str) -> Result<Self, String>;
}

impl<'a> FromCliArgument<'a> for &'a str {
    fn from_cli_argument(word: &'a str) -> Result<Self, String> {
        return Ok(word);
    }
}

impl<'a> FromCliArgument<'a> for &'a Path {
    fn from_cli_argument(word: &'a str) -> Result<Self, String> {
        return Ok(Path::new(word));
    }
}

impl<'a> FromCliArgument<'a> for String {
    fn from_cli_argument(word: &'a str) -> Result<Self, String> {
        return Ok(word.to_owned());
    }
}

impl<'a> FromCliArgument<'a> for std::path::PathBuf {
    fn from_cli_argument(word: &'a str) -> Result<Self, String> {
        return Ok(Path::new(word).to_path_buf());
    }
}

pub fn argument<'a, T: FromCliArgument<'a>>(word: &'a str) -> Result<T, String> {
    return T::from_cli_argument(word);
}
"#;
}

fn main_body(lib_name: &str, function: &str, arg_count: usize) -> String {
    let mut body = String::from("\\nfn main() -> Result<(), String> {\\n    let words: Vec<String> = std::env::args().skip(1).collect();\\n");
    let mut params = Vec::new();
    for index in 0..arg_count {
        body.push_str(&format!("    let a{index} = argument(&words[{index}])?;\\n"));
        params.push(format!("a{index}"));
    }
    body.push_str(&format!("    let result = {lib_name}::{function}({}) ;\\n", params.join(", ")));
    body.push_str("    println!(\\"{result:?}\\");\\n    return Ok(());\\n}\\n");
    return body;
}

fn main_source(lib_name: &str, function: &str, arg_count: usize) -> String {
    return format!("{}{}", adapter_source(), main_body(lib_name, function, arg_count));
}

fn write_if_changed(path: &Path, content: &[u8]) -> Result<(), String> {
    if let Ok(existing) = fs::read(path) {
        if existing == content {
            return Ok(());
        }
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    fs::write(path, content).map_err(|error| error.to_string())?;
    return Ok(());
}

fn run_generated(cache_root: &Path, manifest: &Path, function: &str, args: &[String]) -> Result<(), String> {
    let canonical_manifest = fs::canonicalize(manifest).map_err(|error| error.to_string())?;
    let hash = fnv1a(&canonical_manifest.to_string_lossy());
    let entry = cache_root.join("generated").join(format!("{hash:016x}"));
    fs::create_dir_all(&entry).map_err(|error| error.to_string())?;
    let names_path = entry.join("target-names.txt");
    let (package_name, lib_name) = if let Some(bytes) = fs::read(&names_path).ok() {
        let text = String::from_utf8_lossy(&bytes).to_string();
        let mut parts = text.lines();
        (parts.next().unwrap_or_default().to_owned(), parts.next().unwrap_or_default().to_owned())
    } else {
        let names = run_metadata(&canonical_manifest)?;
        fs::write(&names_path, format!("{}\\n{}\\n", names.0, names.1)).map_err(|error| error.to_string())?;
        names
    };
    let crate_dir = canonical_manifest.parent().unwrap().to_string_lossy().to_string();
    let cargo_toml = format!(
        "[package]\\nname = \\"cli_fy_call\\"\\nversion = \\"0.0.0\\"\\nedition = \\"2024\\"\\npublish = false\\n\\n[workspace]\\n\\n[dependencies]\\n{package_name} = {{ path = \\"{crate_dir}\\" }}\\n"
    );
    write_if_changed(&entry.join("Cargo.toml"), cargo_toml.as_bytes())?;
    write_if_changed(&entry.join("src/main.rs"), main_source(&lib_name, function, args.len()).as_bytes())?;

    let lock_path = entry.join("Cargo.lock");
    let snapshot_path = entry.join("source-Cargo.lock");
    let crate_lock_bytes = fs::read(canonical_manifest.parent().unwrap().join("Cargo.lock")).map_err(|error| error.to_string())?;
    let lock_changed = fs::read(&snapshot_path).map(|bytes| bytes != crate_lock_bytes).unwrap_or(true);
    if lock_changed || !lock_path.exists() {
        fs::write(&lock_path, &crate_lock_bytes).map_err(|error| error.to_string())?;
        fs::write(&snapshot_path, &crate_lock_bytes).map_err(|error| error.to_string())?;
    }
    let mut build = Command::new("cargo");
    build.args(["build", "--offline"]);
    if !lock_changed && lock_path.exists() {
        build.arg("--locked");
    }
    build.arg("--manifest-path").arg(entry.join("Cargo.toml"));
    build.env("CARGO_TARGET_DIR", entry.join("target"));
    build.env("CARGO_BUILD_BUILD_DIR", entry.join("build"));
    let status = build.status().map_err(|error| error.to_string())?;
    if !status.success() {
        return Err(format!("cargo build failed with {status}"));
    }
    let binary = entry.join("target/debug/cli_fy_call");
    let status = Command::new(binary).args(args).status().map_err(|error| error.to_string())?;
    if !status.success() {
        return Err(format!("call failed with {status}"));
    }
    return Ok(());
}

fn run_script(cache_root: &Path, manifest: &Path, function: &str, args: &[String]) -> Result<(), String> {
    let canonical_manifest = fs::canonicalize(manifest).map_err(|error| error.to_string())?;
    let hash = fnv1a(&canonical_manifest.to_string_lossy());
    let entry = cache_root.join("script").join(format!("{hash:016x}"));
    fs::create_dir_all(&entry).map_err(|error| error.to_string())?;
    let names_path = entry.join("target-names.txt");
    let (package_name, lib_name) = if let Some(bytes) = fs::read(&names_path).ok() {
        let text = String::from_utf8_lossy(&bytes).to_string();
        let mut parts = text.lines();
        (parts.next().unwrap_or_default().to_owned(), parts.next().unwrap_or_default().to_owned())
    } else {
        let names = run_metadata(&canonical_manifest)?;
        fs::write(&names_path, format!("{}\\n{}\\n", names.0, names.1)).map_err(|error| error.to_string())?;
        names
    };
    let crate_dir = canonical_manifest.parent().unwrap().to_string_lossy().to_string();
    let script = format!(
        "#!/usr/bin/env -S cargo +nightly -Zscript\\n---cargo\\n[package]\\nedition = \\"2024\\"\\n[dependencies]\\n{package_name} = {{ path = \\"{crate_dir}\\" }}\\n---\\n{}{}",
        adapter_source(),
        main_body(&lib_name, function, args.len())
    );
    let script_path = entry.join("call.rs");
    write_if_changed(&script_path, script.as_bytes())?;

    let lock_path = entry.join("lock/Cargo.lock");
    let snapshot_path = entry.join("source-Cargo.lock");
    let crate_lock_bytes = fs::read(canonical_manifest.parent().unwrap().join("Cargo.lock")).map_err(|error| error.to_string())?;
    let lock_changed = fs::read(&snapshot_path).map(|bytes| bytes != crate_lock_bytes).unwrap_or(true);
    if lock_changed || !lock_path.exists() {
        fs::create_dir_all(lock_path.parent().unwrap()).map_err(|error| error.to_string())?;
        fs::write(&lock_path, &crate_lock_bytes).map_err(|error| error.to_string())?;
        fs::write(&snapshot_path, &crate_lock_bytes).map_err(|error| error.to_string())?;
    }
    let mut command = Command::new("cargo");
    command.args(["--offline", "-Zscript", "-Zunstable-options", "--config"]);
    command.arg(format!("resolver.lockfile-path=\\"{}\\"", lock_path.display()));
    if !lock_changed && lock_path.exists() {
        command.arg("--locked");
    }
    command.arg(&script_path);
    command.args(args);
    command.env("CARGO_TARGET_DIR", entry.join("target"));
    command.env("CARGO_BUILD_BUILD_DIR", entry.join("build"));
    let status = command.status().map_err(|error| error.to_string())?;
    if !status.success() {
        return Err(format!("cargo script failed with {status}"));
    }
    return Ok(());
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 5 {
        eprintln!("usage: tool_proto <generated|script> <cache-root> <manifest> <function> [args...]");
        exit(2);
    }
    let kind = &args[1];
    let cache_root = PathBuf::from(&args[2]);
    let manifest = PathBuf::from(&args[3]);
    let function = &args[4];
    let call_args = &args[5..];
    let result = if kind == "generated" {
        run_generated(&cache_root, &manifest, function, call_args)
    } else {
        run_script(&cache_root, &manifest, function, call_args)
    };
    if let Err(error) = result {
        eprintln!("{error}");
        exit(1);
    }
}
`;
}

function hitPathProbe() {
  const toolSource = join(WORK, 'tool-proto/main.rs');
  const toolBinary = join(WORK, 'tool-proto/tool_proto');
  writeFile(toolSource, prototypeToolSource());
  const compile = run('rustc', ['--edition', '2024', '-O', toolSource, '-o', toolBinary]);
  if (compile.status !== 0) { throw new Error(compile.stderr); }
  const manifest = join(REPO, 'package/fs-id/core-rust/Cargo.toml');
  const canonicalManifest = realpathSync(manifest);
  const callTool = (kind: string, cacheRoot: string, functionPath: string, args: string[]) => {
    return run(toolBinary, [kind, cacheRoot, manifest, functionPath, ...args]);
  };

  const firstCalls: Record<string, number[]> = { generated: [], script: [] };
  const firstOutputs: Record<string, string[]> = { generated: [], script: [] };
  for (let trial = 0; trial < 5; trial += 1) {
    for (const kind of ['generated', 'script'] as const) {
      const cacheRoot = join(WORK, 'first-call', `${kind}-trial-${trial + 1}`);
      const called = callTool(kind, cacheRoot, 'resolve_fs_id', ['/']);
      if (called.status !== 0) { throw new Error(`${kind} first call failed: ${called.stderr}`); }
      firstCalls[kind].push(called.elapsedMs);
      firstOutputs[kind].push(maskIdentity(called.stdout.trim()));
    }
  }

  const hitCacheRoot = join(WORK, 'hit-cache');
  for (const kind of ['generated', 'script'] as const) {
    const initialize = callTool(kind, hitCacheRoot, 'resolve_fs_id', ['/']);
    if (initialize.status !== 0) { throw new Error(`${kind} init failed: ${initialize.stderr}`); }
  }
  const hash = fnv1a(canonicalManifest);
  const generatedEntry = join(hitCacheRoot, 'generated', hash);
  const scriptEntry = join(hitCacheRoot, 'script', hash);
  const generatedTarget = join(generatedEntry, 'target');
  const generatedBuild = join(generatedEntry, 'build');
  const scriptTarget = join(scriptEntry, 'target');
  const scriptBuild = join(scriptEntry, 'build');
  const generatedBinary = join(generatedTarget, 'debug', 'cli_fy_call');
  const scriptLock = join(scriptEntry, 'lock', 'Cargo.lock');
  const scriptSource = join(scriptEntry, 'call.rs');

  const rounds: Record<string, number[]> = {
    toolGenerated: [],
    controlGeneratedCargo: [],
    controlGeneratedBinary: [],
    toolScript: [],
    controlScriptCargo: [],
  };
  const ratiosGenerated: number[] = [];
  const ratiosScript: number[] = [];
  for (let round = 0; round < 20; round += 1) {
    const toolGenerated = callTool('generated', hitCacheRoot, 'resolve_fs_id', ['/']);
    if (toolGenerated.status !== 0) { throw new Error(toolGenerated.stderr); }
    const cargoGenerated = run('cargo', [
      'build', '--offline', '--locked', '--manifest-path', join(generatedEntry, 'Cargo.toml'),
      '--target-dir', generatedTarget,
    ], { env: { CARGO_TARGET_DIR: generatedTarget, CARGO_BUILD_BUILD_DIR: generatedBuild } });
    if (cargoGenerated.status !== 0) { throw new Error(cargoGenerated.stderr); }
    const binaryGenerated = run(generatedBinary, ['/']);
    if (binaryGenerated.status !== 0) { throw new Error(binaryGenerated.stderr); }
    const controlGenerated = cargoGenerated.elapsedMs + binaryGenerated.elapsedMs;
    const toolScript = callTool('script', hitCacheRoot, 'resolve_fs_id', ['/']);
    if (toolScript.status !== 0) { throw new Error(toolScript.stderr); }
    const controlScript = run('cargo', [
      '--offline', '-Zscript', '-Zunstable-options', '--config',
      `resolver.lockfile-path="${scriptLock}"`, '--locked', scriptSource, '/',
    ], { env: { CARGO_TARGET_DIR: scriptTarget, CARGO_BUILD_BUILD_DIR: scriptBuild } });
    if (controlScript.status !== 0) { throw new Error(controlScript.stderr); }
    rounds.toolGenerated.push(toolGenerated.elapsedMs);
    rounds.controlGeneratedCargo.push(cargoGenerated.elapsedMs);
    rounds.controlGeneratedBinary.push(binaryGenerated.elapsedMs);
    rounds.toolScript.push(toolScript.elapsedMs);
    rounds.controlScriptCargo.push(controlScript.elapsedMs);
    ratiosGenerated.push(toolGenerated.elapsedMs / controlGenerated);
    ratiosScript.push(toolScript.elapsedMs / controlScript.elapsedMs);
  }

  const rebuildMs: number[] = [];
  for (let index = 0; index < 3; index += 1) {
    const mainPath = join(generatedEntry, 'src/main.rs');
    const existing = readFileSync(mainPath, 'utf8');
    writeFileSync(mainPath, `${existing}\n// rebuild-probe-${index}\n`);
    const rebuilt = run('cargo', [
      'build', '--offline', '--locked', '--manifest-path', join(generatedEntry, 'Cargo.toml'),
      '--target-dir', generatedTarget,
    ], { env: { CARGO_TARGET_DIR: generatedTarget, CARGO_BUILD_BUILD_DIR: generatedBuild } });
    if (rebuilt.status !== 0) { throw new Error(rebuilt.stderr); }
    rebuildMs.push(rebuilt.elapsedMs);
  }

  const rustdocTimes: number[] = [];
  let rustdocBytes = 0;
  for (let index = 0; index < 2; index += 1) {
    const documented = run('cargo', [
      'rustdoc', '--offline', '--manifest-path', manifest, '--lib', '--',
      '-Z', 'unstable-options', '--output-format', 'json',
    ], { env: { CARGO_TARGET_DIR: generatedTarget, CARGO_BUILD_BUILD_DIR: generatedBuild } });
    if (documented.status !== 0) { throw new Error(documented.stderr); }
    rustdocTimes.push(documented.elapsedMs);
    const jsonPath = join(generatedTarget, 'doc', 'monochromatic_fs_id.json');
    if (existsSync(jsonPath)) { rustdocBytes = readFileSync(jsonPath).length; }
  }

  const crateLock = readFileSync(join(REPO, 'package/fs-id/core-rust/Cargo.lock'), 'utf8');
  const crateVersions = parsePackageVersions(crateLock);
  const generatedVersions = parsePackageVersions(readFileSync(join(generatedEntry, 'Cargo.lock'), 'utf8'));
  const scriptVersions = parsePackageVersions(readFileSync(scriptLock, 'utf8'));
  const compareLock = (other: Record<string, string>, rootName: string) => {
    const differences: string[] = [];
    const names = new Set([...Object.keys(crateVersions), ...Object.keys(other)]);
    for (const name of names) {
      if (crateVersions[name] !== other[name]) {
        differences.push(`${name}: crate=${crateVersions[name] ?? 'absent'} generated=${other[name] ?? 'absent'}`);
      }
    }
    return {
      onlyRootAdded: differences.length === 1 && differences[0].startsWith(`${rootName}: crate=absent`),
      differences,
    };
  };

  return {
    toolCompileStatus: compile.status,
    firstCall: {
      generated: { stats: stats(firstCalls.generated), timesMs: firstCalls.generated, outputs: firstOutputs.generated },
      script: { stats: stats(firstCalls.script), timesMs: firstCalls.script, outputs: firstOutputs.script },
    },
    hitPath: {
      toolGenerated: { stats: stats(rounds.toolGenerated), timesMs: rounds.toolGenerated },
      controlGeneratedCargo: { stats: stats(rounds.controlGeneratedCargo), timesMs: rounds.controlGeneratedCargo },
      controlGeneratedBinary: { stats: stats(rounds.controlGeneratedBinary), timesMs: rounds.controlGeneratedBinary },
      toolScript: { stats: stats(rounds.toolScript), timesMs: rounds.toolScript },
      controlScriptCargo: { stats: stats(rounds.controlScriptCargo), timesMs: rounds.controlScriptCargo },
      ratiosToolOverControl: {
        generated: { stats: stats(ratiosGenerated), values: ratiosGenerated },
        script: { stats: stats(ratiosScript), values: ratiosScript },
      },
    },
    changedGeneratedMainRebuild: { stats: stats(rebuildMs), timesMs: rebuildMs },
    warmRustdoc: { timesMs: rustdocTimes, bytes: rustdocBytes },
    locks: {
      generated: compareLock(generatedVersions, 'cli_fy_call'),
      script: compareLock(scriptVersions, 'call'),
    },
  };
}

const result: Record<string, unknown> = {
  toolchain: toolchainVersions(),
  repositoryFacts: repositoryFacts(),
  coverage: coverageProbe(),
  lockAndFreshness: lockAndFreshnessProbe(),
  autoref: autorefProbe(),
  metadataAndHash: metadataAndHashProbe(),
  hitPath: hitPathProbe(),
};
const outputPath = join(WORK, 'rust-cli-fy-measurement-output.json');
writeFileSync(outputPath, `${JSON.stringify(result, null, 2)}\n`);
console.log(outputPath);
