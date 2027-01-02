#!/usr/bin/env node

// Runs the `cargo` command a Pants target asks for under the Rust toolchain the repository lock pins.
//
// The `cargo` a Pants target finds on `PATH` is the repository shadow or the toolchain's own binary, neither of which is
// a rustup proxy, so it does not set `RUSTUP_TOOLCHAIN` for the processes it starts. `dylint-link`, which Cargo runs as
// the linker for this package, reads `RUSTUP_TOOLCHAIN` on every link and fails without it; Dylint's test driver
// removes the variable before rebuilding its driver and relies on a rustup proxy to restore it from the package's
// `rust-toolchain.toml`. This wrapper takes the channel from the nearest `rust-toolchain.toml`, or from
// `chromapm.lock.json` when the package has none, and runs Cargo through the rustup proxy with the proxy directory
// first on `PATH` for everything Cargo starts.
//
// The root `BUILD` file's `cargo` system binary runs this file for every Pants Cargo target.

import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { access, mkdir, readFile, realpath, symlink } from 'node:fs/promises';
import { constants } from 'node:fs';
import { delimiter, dirname, join, resolve } from 'node:path';

const ROOT_MARKER = 'pants.toml';
const LOCK_FILE = 'chromapm.lock.json';
const TOOLCHAIN_FILE = 'rust-toolchain.toml';
const TOOLCHAIN_VARIABLE = 'RUSTUP_TOOLCHAIN';
const PROXY_PROGRAM = 'rustup';
const CARGO_PROGRAM = 'cargo';
// Every toolchain lies below a folder of this name in rustup's home.
const TOOLCHAINS_FOLDER = '/toolchains/';
const PROXY_FOLDER = join('.cache', 'cargo-through-rustup');
// Pants runs this argument while fingerprinting the system binary; it needs no program on PATH.
const FINGERPRINT_FLAG = '--cargo-with-lock-toolchain-fingerprint';

async function exists(path) {
  try {
    await access(path);
    return true;
  }
  catch (error) {
    void String(error);
    return false;
  }
}

async function isExecutable(path) {
  try {
    await access(path, constants.X_OK);
    return true;
  }
  catch (error) {
    void String(error);
    return false;
  }
}

async function findRepositoryRoot(start) {
  let current = resolve(start);
  while (true) {
    if (await exists(join(current, ROOT_MARKER))) return current;
    const parent = dirname(current);
    if (parent === current) return resolve(start);
    current = parent;
  }
}

async function channelOfToolchainFile(file) {
  const text = await readFile(file, 'utf8');
  for (const line of text.split('\n')) {
    const trimmed = line.trim();
    if (!trimmed.startsWith('channel')) continue;
    const equals = trimmed.indexOf('=');
    if (equals === -1) continue;
    const value = trimmed.slice(equals + 1).trim();
    if (!value.startsWith('"')) continue;
    const end = value.indexOf('"', 1);
    if (end === -1) continue;
    return value.slice(1, end);
  }
  throw new Error(`${file} names no quoted channel`);
}

async function nearestToolchainChannel(start, root) {
  let current = resolve(start);
  while (true) {
    const file = join(current, TOOLCHAIN_FILE);
    if (await exists(file)) return channelOfToolchainFile(file);
    if (current === root) return '';
    const parent = dirname(current);
    if (parent === current) return '';
    current = parent;
  }
}

async function lockToolchainChannel(root) {
  const text = await readFile(join(root, LOCK_FILE), 'utf8');
  const parsed = JSON.parse(text);
  const version = parsed?.tools?.rust?.version;
  if (typeof version !== 'string' || version === '') {
    throw new Error(`${join(root, LOCK_FILE)} names no tools.rust.version`);
  }
  return version;
}

async function findProgram(name, pathValue) {
  for (const entry of pathValue.split(delimiter)) {
    if (entry === '') continue;
    const candidate = join(entry, name);
    if (await isExecutable(candidate)) return candidate;
  }
  return '';
}

async function findRealCargo(pathValue) {
  const ownPath = resolve(process.argv[1] ?? '');
  for (const entry of pathValue.split(delimiter)) {
    if (entry === '') continue;
    const candidate = join(entry, CARGO_PROGRAM);
    if (resolve(candidate) === ownPath) continue;
    if (await isExecutable(candidate)) return candidate;
  }
  return '';
}

// The folder to put first on `PATH`, so that `cargo` is rustup's proxy there. It is rustup's own folder, except on a
// machine that put a toolchain's own `cargo` beside `rustup`, as the rented ones do. There a folder of the repository
// gets a link named `cargo` to `rustup`, which acts by the name it is called with.
async function folderOfTheProxy({ root, rustup }) {
  const beside = join(dirname(rustup), CARGO_PROGRAM);
  if (!(await exists(beside)) || !(await realpath(beside)).includes(TOOLCHAINS_FOLDER)) return dirname(rustup);
  const folder = join(root, PROXY_FOLDER);
  await mkdir(folder, { recursive: true });
  try {
    await symlink(rustup, join(folder, CARGO_PROGRAM));
  }
  catch (error) {
    // A run before this one, or one beside it, made the link.
    if (error.code !== 'EEXIST') throw error;
  }
  return folder;
}

async function runCargo(args) {
  const root = await findRepositoryRoot(process.cwd());
  let channel = await nearestToolchainChannel(process.cwd(), root);
  if (channel === '') channel = await lockToolchainChannel(root);
  const pathValue = process.env.PATH ?? '';
  const rustup = await findProgram(PROXY_PROGRAM, pathValue);
  const proxyDirectory = rustup === '' ? '' : await folderOfTheProxy({ root, rustup });
  const cargo = proxyDirectory === ''
    ? await findRealCargo(pathValue)
    : join(proxyDirectory, CARGO_PROGRAM);
  if (cargo === '') {
    throw new Error(`cargo-with-lock-toolchain: no cargo program found on PATH (${pathValue}); install cargo or add it to PATH`);
  }
  const environment = {
    ...process.env,
    [TOOLCHAIN_VARIABLE]: channel,
  };
  if (proxyDirectory !== '') {
    environment.PATH = pathValue === ''
      ? proxyDirectory
      : [proxyDirectory, pathValue].join(delimiter);
  }
  const child = spawn(cargo, args, { env: environment, stdio: 'inherit' });
  try {
    const [code] = await once(child, 'exit');
    process.exitCode = code === null ? 1 : code;
  }
  catch (error) {
    throw new Error(`cargo-with-lock-toolchain: could not start ${cargo}: ${String(error)}`, { cause: error });
  }
}

const args = process.argv.slice(2);
if (args.length === 1 && args[0] === FINGERPRINT_FLAG) {
  process.stdout.write('cargo-with-lock-toolchain\n');
}
else {
  await runCargo(args);
}
