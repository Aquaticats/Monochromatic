// A disposable copy of what the scanner's two verification commands read, for the tests that start them.
// What: `bin/` of this package beside stand-in crate files, at the same places below a root of its own.
// Why: both commands work on the repository that holds their own file and write their evidence inside it, so starting
// them here keeps this checkout's evidence, build contexts and containers untouched.
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { chmod, cp, mkdir, mkdtemp, readFile, realpath, rm, writeFile } from 'node:fs/promises';
import { dirname, join } from 'node:path';
import { text } from 'node:stream/consumers';

/** Bound of one started command. */
const COMMAND_DEADLINE_MS = 120_000;

/** Repository-relative folder of the scanner. */
export const SCANNER = 'package/forbidden-strings/cli';

/** Repository-relative folder of the engine. */
export const ENGINE = 'package/forbidden-strings/core';

/**
 * Stand-in files by repository-relative path: the compiled inputs both commands copy or hash. None stands for the text
 * of the real file.
 */
export const COMPILED_INPUTS: Readonly<Record<string, string>> = {
  [`${SCANNER}/Cargo.toml`]: '[package]\nname = "stand-in"\n',
  [`${SCANNER}/Cargo.lock`]: 'stand-in lock\n',
  [`${SCANNER}/build.rs`]: 'fn main() {}\n',
  [`${SCANNER}/src/lib.rs`]: '// stand-in scanner\n',
  [`${SCANNER}/tests/sample.rs`]: '// stand-in test\n',
  [`${SCANNER}/data/sample.txt`]: 'stand-in data\n',
  [`${ENGINE}/Cargo.toml`]: '[package]\nname = "stand-in-engine"\n',
  [`${ENGINE}/Cargo.lock`]: 'stand-in engine lock\n',
  [`${ENGINE}/src/lib.rs`]: '// stand-in engine\n',
  'forbidden-strings.append.txt': 'stand-in rule\n',
  'clippy.toml': '# stand-in\n',
  '.github/workflows/push-checks.yml': '# stand-in\n',
};

/** Write one file, making the folders above it. */
export async function writeInto({ path, content }: { readonly path: string; readonly content: string }): Promise<void> {
  await mkdir(dirname(path), { recursive: true });
  await writeFile(path, content);
}

/** A copy that removes itself at the end of an `await using` scope. */
export type RepositoryCopy = AsyncDisposable & { readonly root: string };

/** Make the copy below this package's ignored test scratch folder, where its imports still resolve. */
export async function makeRepositoryCopy(label: string): Promise<RepositoryCopy> {
  const scratch = join(import.meta.dirname, '..', 'target', 'test-scratch');
  await mkdir(scratch, { recursive: true });
  const root = await realpath(await mkdtemp(join(scratch, `${label}-`)));
  await cp(import.meta.dirname, join(root, SCANNER, 'bin'), { recursive: true });
  await Promise.all(
    Object.entries({ ...COMPILED_INPUTS, [`${SCANNER}/BUILD`]: '# stand-in\n' }).map(async function writeOne([
      path,
      content,
    ]) {
      await writeInto({ path: join(root, path), content });
    }),
  );
  return {
    root,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(root, { recursive: true, force: true });
    },
  };
}

/**
 * Write stand-in programs as CommonJS Node scripts into a folder of their own, which becomes the whole `PATH`.
 * Each body finds `args` and `record(entry)`, which appends one JSON line to the record.
 */
export async function writeStandIns({
  folder,
  record,
  bodies,
}: {
  readonly folder: string;
  readonly record: string;
  readonly bodies: Readonly<Record<string, string>>;
}): Promise<void> {
  await writeInto({ path: join(folder, 'package.json'), content: '{"type":"commonjs"}\n' });
  await writeFile(record, '');
  await Promise.all(
    Object.entries(bodies).map(async function writeProgram([name, body]) {
      const program = join(folder, name);
      await writeFile(
        program,
        `#!${process.execPath}
const fs = require('node:fs')
const args = process.argv.slice(2)
const record = (entry) => fs.appendFileSync(${JSON.stringify(record)}, JSON.stringify(entry) + '\\n')
${body}
`,
      );
      await chmod(program, 0o700);
    }),
  );
}

/** Every entry the stand-ins recorded, in order. */
export async function recordedIn(record: string): Promise<readonly unknown[]> {
  return (await readFile(record, 'utf8')).split('\n')
    .filter(function holdsAnEntry(line) {
      return line !== '';
    })
    .map(function parsed(line): unknown {
      return JSON.parse(line);
    });
}

/** Start one command of the copy with `programs` as its whole `PATH` and the copy as its home. */
export async function startIn({
  repository,
  script,
  args,
  programs,
}: {
  readonly repository: string;
  readonly script: string;
  readonly args: readonly string[];
  readonly programs: string;
}): Promise<{ readonly status: unknown; readonly stdout: string; readonly stderr: string }> {
  const child = spawn(process.execPath, [join(repository, SCANNER, script), ...args], {
    cwd: repository,
    env: { HOME: repository, PATH: programs, TMPDIR: repository },
    stdio: ['ignore', 'pipe', 'pipe'],
    timeout: COMMAND_DEADLINE_MS,
  });
  const [stdout, stderr, [status]] = await Promise.all([
    text(child.stdout),
    text(child.stderr),
    once(child, 'close'),
  ]);
  return { status, stdout, stderr };
}
