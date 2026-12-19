/**
 The action words and machine paths of a rented machine command.
 */

import { RENTED_MACHINE_ROOT, } from './native-rented-machine-prepare.ts';

/**
 The actions a round runs on a rented machine.

 `test` runs the library's tests and `test-binary` the executable's, because the crate has two test targets and a local
 task for each (`native:test:host` and `native:test:binary:host`). The two are separate actions rather than one word with
 a switch, so each action's words are one local task's words and nothing else.
 */
export type RentedAction = 'check' | 'clippy' | 'test' | 'test-binary';

/**
 The word a test run carries unless its caller asks it to stop, which both test tasks of this package give it.

 The runner stops at the first failure without a word, and a run that stops early reports a whole that is not one: a
 whole run of the library on 2026-12-04 with no filter stopped at its 2,643rd test of 12,346, so the round that read it
 saw three of the four failures. Every test task of this package therefore gives this word, and a caller who wants the
 stop gives {@link FAIL_FAST_WORD} after the machine's name, which stands in this word's place.
 */
export const NO_FAIL_FAST_WORD = '--no-fail-fast';

/**
 The word a caller gives to stop at the first failure, which stands in the place of {@link NO_FAIL_FAST_WORD} and never
 beside it.
 */
export const FAIL_FAST_WORD = '--fail-fast';

/**
 The actions whose line runs the test runner, which are the crate's two test targets.

 Only those take a fail mode: a `check` or a `clippy` line has no test to stop in the middle of, and no word after such
 an action's machine name reaches it at all (`rentedOptionsOf` refuses one).
 */
export const TEST_ACTIONS: ReadonlySet<RentedAction> = new Set<RentedAction>([
  'test',
  'test-binary',
],);

/**
 Every word that decides whether a test run stops at its first failure.

 A line gives exactly one of them: two would leave the runner's own reading of the pair to decide, and the caller's
 intent is what decides here.
 */
export const FAIL_MODE_WORDS: ReadonlySet<string> = new Set([
  NO_FAIL_FAST_WORD,
  FAIL_FAST_WORD,
],);

/**
 The words each action hands `cargo`, which are the `run` line of its local task without the program's own name.

 `native:check` runs `cargo check --locked --offline --all-targets`, `native:clippy` runs
 `cargo clippy --locked --offline --all-targets -- -D warnings`, `native:test:host` runs
 `cargo nextest run --locked --offline --lib --features test-only-switches --no-fail-fast`, and
 `native:test:binary:host` runs `cargo nextest run --locked --offline --test native_binary --features test-only-switches
 --no-fail-fast`. Written as one word per element so a word holding a space (`-D warnings`) stays one word.

 The fail-mode word stands among the line's own options and never after a filter word, which the runner would read as a
 positional filter: {@link cargoWordsOf} replaces it there when a caller asks for the stop.
 */
export const RENTED_ACTION_WORDS: Readonly<Record<RentedAction, readonly string[]>> = {
  check: [
    'cargo',
    'check',
    '--locked',
    '--offline',
    '--all-targets',
  ],
  clippy: [
    'cargo',
    'clippy',
    '--locked',
    '--offline',
    '--all-targets',
    '--',
    '-D',
    'warnings',
  ],
  test: [
    'cargo',
    'nextest',
    'run',
    '--locked',
    '--offline',
    '--lib',
    '--features',
    'test-only-switches',
    NO_FAIL_FAST_WORD,
  ],
  'test-binary': [
    'cargo',
    'nextest',
    'run',
    '--locked',
    '--offline',
    '--test',
    'native_binary',
    '--features',
    'test-only-switches',
    NO_FAIL_FAST_WORD,
  ],
};

/**
 The words every line a call prints about the sources whose content changed starts with.

 A reader of a kept log reads this line to tell a build of the tree just pushed from a build Cargo answered as fresh
 without compiling, and the line names the sources the unpack gave a new time. It is written once here so the control
 that reads the line and the guest script that prints it cannot drift apart (`AGENTS.md` rule `MGN`).
 */
export const CHANGED_SOURCES_LINE_START = 'RENTED-MACHINE: sources changed since the last unpack';

/**
 The folder inside a rented machine the worktree's snapshot is unpacked into, which every call replaces whole.

 It is replaced rather than updated in place so a file the round deleted leaves nothing behind, and the compile output
 lives outside it (`{@link RENTED_TARGET_DIR}`), which is what makes a second call compile only what changed.

 @param machineRoot - the folder a rented machine keeps the tree and the build folder in

 @returns the tree's own folder

 @example
 ```ts
 repositoryDirOf('/home/ubuntu/git-policy-cli-rented'); // '/home/ubuntu/git-policy-cli-rented/repository'
 ```
 */
export function repositoryDirOf({ machineRoot, }: { readonly machineRoot: string; },): string {
  return `${machineRoot}/repository`;
}

/**
 The tree's folder on this round's machine, which every call replaces whole.
 */
export const RENTED_REPOSITORY_DIR: string = repositoryDirOf({ machineRoot: RENTED_MACHINE_ROOT, },);

/**
 The folder the crate's compile output is kept in, which every call of a machine's life shares.

 It sits beside the tree rather than inside it, because the tree is replaced by every call and the build folder is what
 the next call reuses.
 */
export const RENTED_TARGET_DIR: string = `${RENTED_MACHINE_ROOT}/target`;

/**
 The crate's own folder inside the replaced tree, which the action is run from.
 */
export const RENTED_CRATE_DIR: string = `${RENTED_REPOSITORY_DIR}/package/git-policy/cli`;

/**
 The fuzz sidecar's folder inside the replaced tree, which the check action compiles after the crate's own cargo line.

 It is a crate of its own (`package/git-policy/cli.fuzz`), linking this crate by path, so its compile is a second
 `cargo` line in a folder of its own and never a target of this crate.
 */
export const RENTED_SIDECAR_DIR: string = `${RENTED_REPOSITORY_DIR}/package/git-policy/cli.fuzz`;

/**
 The sidecar's `cargo` words, which are the first line of its own `lint.types` task, word for word.

 Written as one word per element so a word holding a space stays one word, as {@link RENTED_ACTION_WORDS} is.
 `native-rented-machine-sidecar-check.unit.test.ts` reads that task out of `package/git-policy/cli.fuzz/mise.toml` and
 fails while the two disagree.
 */
export const SIDECAR_CHECK_WORDS: readonly string[] = [
  'cargo',
  'check',
  '--all-targets',
  '--locked',
  '--offline',
];

/**
 The file a rented machine's own `/proc/meminfo` readings are appended to while an action runs, in MiB in use.

 Its history is truncated at the start of every action, so one call's figure is that call's alone. What it holds is read
 by the caller and reduced with {@link peakMemoryOfSamples}.
 */
export const RENTED_MEMORY_SAMPLES_FILE: string = `${RENTED_MACHINE_ROOT}/meminfo-used-mib`;

/**
 How often the machine samples its own memory, in seconds, inside the script.

 One second is finer than the minutes a compile spends at its peak, and each reading is one `awk` over a procfs file.
 */
export const MEMORY_SAMPLE_SECONDS = '1';

/**
 The `/proc/meminfo` reading the machine writes: everything the kernel reports as total, less what it reports as
 available, which is the memory in use at that moment, in MiB.

 `/proc/meminfo` reports kibibytes, so the difference is divided by 1024 before it is printed and every line of the
 samples file is MiB in use (`{@link RENTED_MEMORY_SAMPLES_FILE}`).
 */
export const MEMORY_SAMPLE_AWK =
  'awk \'/^MemTotal:/{total=$2} /^MemAvailable:/{available=$2} END{print int((total-available)/1024)}\' /proc/meminfo';
