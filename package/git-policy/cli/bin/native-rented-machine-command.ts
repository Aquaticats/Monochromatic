/**
 The words one rented machine's action is run by, and the guest script around them.

 Four actions exist, and each one repeats a task of this package's `mise.toml` word for word: `check` is
 `native:check`, `clippy` is `native:clippy`, `test` is `native:test:host`, and `test-binary` is
 `native:test:binary:host`, each plus the filter words a round gives. The repetition is held to that file by
 `native-rented-machine-command.unit.test.ts`, which reads the four action tasks out of `mise.toml` and compares them with
 {@link RENTED_ACTION_WORDS}: a round that runs an action on a rented machine runs what the local task runs, with the
 same features and the same flags, and a task that moves fails that control instead of drifting apart from the machine
 in silence. The one word a call may swap is the fail mode: a test run's line holds the task's own `--no-fail-fast`
 unless the caller gave `--fail-fast` after the machine's name, which stands in its place (see {@link cargoWordsOf}).

 One action runs one step more than its local task: `check` compiles the fuzz sidecar beside this package
 (`package/git-policy/cli.fuzz`) after the crate's own cargo line ends zero. The sidecar links this crate by path and
 builds its types into every fuzz target, so a trait item or a record this crate gains leaves the sidecar uncompilable
 while every check this package's own tasks run stays green: the sidecar did not compile from 2026-12-02 to 2026-12-04
 for exactly that reason, and no task a round runs compiled it. Nothing else a round runs does: `native:check` is this
 crate alone, `native:test:host` runs this crate's library, and the gate's checks are this package's three TypeScript
 tasks. So the compile lives here, where a round sees it before it reports, and
 `native-rented-machine-sidecar-check.unit.test.ts` holds these words to the sidecar's own `lint:types` task and fails
 when the check action stops naming it.

 Every word is quoted for the machine's own shell, because `mvm` joins the words of one command line with single spaces
 and the machine's shell reads the result again (`package/mvm/cli/README.md`, "The words after `--` become one command
 line"). A filter word holding a quote, a space, a semicolon or a newline therefore reaches `cargo` as one word: it is a
 single shell word before the join and stays one quoted word after it (`AGENTS.md` rule `STB`).

 Unapproved and non-final: the owner declares completion.
 */
import { shellQuote, } from './mvm-guest-command-line.ts';
import { commitCheckoutLinesOf, } from './native-rented-commit-checkout.ts';
import type { RentedFetchedCommit, } from './native-rented-commit-source.ts';
import {
  RENTED_ACCOUNT_HOME,
  RENTED_BTRFS_ROOT,
  RENTED_GIT_PREFIX,
  RENTED_MACHINE_ROOT,
  RENTED_OPENSSH_PREFIX,
} from './native-rented-machine-prepare.ts';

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
const TEST_ACTIONS: ReadonlySet<RentedAction> = new Set<RentedAction>([
  'test',
  'test-binary',
],);

/**
 Every word that decides whether a test run stops at its first failure.

 A line gives exactly one of them: two would leave the runner's own reading of the pair to decide, and the caller's
 intent is what decides here.
 */
const FAIL_MODE_WORDS: ReadonlySet<string> = new Set([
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
 The sidecar's `cargo` words, which are the first line of its own `lint:types` task, word for word.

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
const MEMORY_SAMPLE_SECONDS = '1';

/**
 The `/proc/meminfo` reading the machine writes: everything the kernel reports as total, less what it reports as
 available, which is the memory in use at that moment, in MiB.

 `/proc/meminfo` reports kibibytes, so the difference is divided by 1024 before it is printed and every line of the
 samples file is MiB in use (`{@link RENTED_MEMORY_SAMPLES_FILE}`).
 */
const MEMORY_SAMPLE_AWK =
  'awk \'/^MemTotal:/{total=$2} /^MemAvailable:/{available=$2} END{print int((total-available)/1024)}\' /proc/meminfo';

/**
 The words one action hands `cargo`, the filter words included for a test run.

 A test run's fail mode is decided here and nowhere else. The line holds {@link NO_FAIL_FAST_WORD} as the task writes it
 unless the caller named a word of the fail mode after the machine's name: a caller's {@link FAIL_FAST_WORD} then stands
 where the default stood, and a caller's own {@link NO_FAIL_FAST_WORD} stands once rather than twice. Either word is
 taken out of the filter words, because the place the runner reads an option is among the line's own options and never
 after a positional filter, and every other filter word keeps its order after them.

 @param action - the action being run

 @param filterWords - the words the caller gave after the machine's name, which a test run reads as a fail mode and as
 test-name filters, and which the other two actions never take

 @returns every word, in the order the local task gives them, with the caller's own fail mode where the task's stands

 @example
 ```ts
 cargoWordsOf({ action: 'clippy' }); // ['cargo', 'clippy', '--locked', ..., '--', '-D', 'warnings']
 cargoWordsOf({ action: 'test', filterWords: ['--fail-fast', 'worktree_clone'] }); // [..., '--fail-fast', 'worktree_clone']
 ```
 */
export function cargoWordsOf({
  action,
  filterWords = [],
}: {
  readonly action: RentedAction;
  readonly filterWords?: readonly string[];
},): readonly string[] {
  /**
   The words the action's own task runs, which already hold this package's default fail mode for a test run.
   */
  const own = RENTED_ACTION_WORDS[action];
  if (!TEST_ACTIONS.has(action,)) {
    return [
      ...own,
      ...filterWords,
    ];
  }
  /**
   The fail-mode word the caller named, which is the last one a line gave if it somehow gave two.
   */
  const asked = filterWords.filter(function isAFailMode(word: string,): boolean {
    return FAIL_MODE_WORDS.has(word,);
  },);
  /**
   The caller's words that are no fail mode, in the order given.
   */
  const filters = filterWords.filter(function isNoFailMode(word: string,): boolean {
    return !FAIL_MODE_WORDS.has(word,);
  },);
  /**
   The one fail mode this line gives: the stop the caller asked for, or this package's default.
   */
  const failMode = asked.includes(FAIL_FAST_WORD,) ? FAIL_FAST_WORD : NO_FAIL_FAST_WORD;
  /**
   The task's own words with that fail mode where the task's stood.
   */
  const swapped: string[] = own.map(function swappedWord(word: string,): string {
    return FAIL_MODE_WORDS.has(word,) ? failMode : word;
  },);
  // A task that moved its own fail mode out of its line would leave the caller's word standing nowhere, and a word the
  // caller gave is never dropped: the fail mode is added rather than lost.
  if (!own.some(function isAFailMode(word: string,): boolean {
    return FAIL_MODE_WORDS.has(word,);
  },)) {
    swapped.push(failMode,);
  }
  return [
    ...swapped,
    ...filters,
  ];
}

/**
 The line of a guest script that runs the action's own words, each quoted so the machine's shell reads it as one word.

 @param words - the words to run, as {@link cargoWordsOf} gives them

 @returns the whole line, with every word quoted

 @example
 ```ts
 actionWordsLineOf({ words: ['cargo', 'nextest', 'run', 'a b'] }); // "'cargo' 'nextest' 'run' 'a b'"
 ```
 */
export function actionWordsLineOf({ words, }: { readonly words: readonly string[]; },): string {
  return words.map(function quoted(word: string,): string {
    return shellQuote(word,);
  },)
    .join(' ',);
}

/**
 The lines the check action runs after its own cargo line: the sidecar's fetch and its own compile.

 The fetch is the one online step, as the crate's own fetch is: every compile's own line carries `--offline`, so the
 crates the sidecar's lock names are fetched first and its compile then reaches no network. A machine that already
 holds them answers this in a moment.

 The compile is the sidecar's own `cargo check --all-targets --locked --offline`: it builds the sidecar's library, every
 fuzz target, its generator controls and the seed writer against this crate's published types, so a trait item or a
 record this crate moves is a compile error here rather than a fuzz target nobody can build.

 @returns the lines, in the order the script runs them

 @example
 ```ts
 sidecarCheckLinesOf(); // ["cd '/…/repository/package/git-policy/cli.fuzz'", 'cargo fetch --locked', "'cargo' 'check' …"]
 ```
 */
export function sidecarCheckLinesOf(): readonly string[] {
  return [
    `cd ${shellQuote(RENTED_SIDECAR_DIR,)}`,
    'cargo fetch --locked',
    actionWordsLineOf({ words: SIDECAR_CHECK_WORDS, },),
  ];
}

/**
 The lines one action runs after its own cargo line, which only the check action has any of.

 @param action - the action being run

 @returns the sidecar's lines for `check`, and nothing for every other action

 @example
 ```ts
 afterTheActionsWordsLinesOf({ action: 'clippy' }); // []
 ```
 */
function afterTheActionsWordsLinesOf({ action, }: { readonly action: RentedAction; },): readonly string[] {
  if (action === 'check')
    return sidecarCheckLinesOf();
  return [];
}

/**
 The width of one `sha256sum` line's checksum, in characters.

 Sixty-four is sha256's own width and not a choice of this script, and a manifest is read by counting past it.
 */
const SHA256_CHECKSUM_LENGTH = 64;

/**
 The two spaces `sha256sum` writes between a file's checksum and its name.
 */
const SHA256_CHECKSUM_SEPARATOR = '  ';

/**
 Where a manifest line's path begins, counted from one, as `awk`'s `substr` counts: past the checksum and its two
 spaces.
 */
const MANIFEST_PATH_FROM = SHA256_CHECKSUM_LENGTH
  + SHA256_CHECKSUM_SEPARATOR.length
  + 1;

/**
 What a call says when the tree it unpacked is the one the call before it unpacked.
 */
const NOTHING_CHANGED_SAID =
  `${CHANGED_SOURCES_LINE_START}: none (every file keeps the time the last call gave it)`;

/**
 What a call says when this machine holds no tree from an earlier call, so nothing can be compared with it.
 */
const NO_EARLIER_TREE_SAID =
  `${CHANGED_SOURCES_LINE_START}: every file, because this machine holds no tree from an earlier call`;

/**
 What stands between the line's label and the paths it names.
 */
const CHANGED_SOURCES_SAID_BEFORE_THE_LIST = ': ';

/**
 What follows the paths a call gave the time of this unpack and nothing else.
 */
const CHANGED_SOURCES_SAID_AFTER_THE_LIST = ' (given the time of this unpack)';

/**
 The three files one action of one machine keeps its tree comparison in, keyed by the action.

 Keyed by the action because Cargo keeps a fingerprint per unit and an action builds a set of its own: a `test` call
 that gave a changed source the time of its unpack and built nextest's units says nothing about the units
 `cargo check --all-targets` writes, so a `check` call after it must give that source a time again. One manifest shared
 by all four actions would let the second action read the first one's answer as its own, and skip a tree it never
 compiled.

 @param machineRoot - the folder a rented machine keeps the tree and the build folder in

 @param action - the action whose units the comparison is for

 @returns the comparison's own files

 @example
 ```ts
 treeManifestFilesOf({ machineRoot: '/m', action: 'check' }).lastUnpack; // '/m/tree-manifest-of-the-last-unpack-check.txt'
 ```
 */
export function treeManifestFilesOf({
  machineRoot,
  action,
}: {
  readonly machineRoot: string;
  readonly action: RentedAction;
},): {
  readonly lastUnpack: string;
  readonly thisUnpack: string;
  readonly changedSources: string;
} {
  return {
    lastUnpack: `${machineRoot}/tree-manifest-of-the-last-unpack-${action}.txt`,
    thisUnpack: `${machineRoot}/tree-manifest-of-this-unpack-${action}.txt`,
    changedSources: `${machineRoot}/changed-sources-${action}-gave-a-time.txt`,
  };
}

/**
 The `awk` program that writes the paths whose content differs from the manifest of the last unpack, one per line.

 The first file is the manifest of the last unpack and the second the manifest of this one, both read in that order, so
 `NR == FNR` tells the two apart. A path the last unpack did not hold is new, and a path whose checksum differs changed:
 both are written, and a path whose checksum is the same is not. A path the round deleted is in the first file and not
 the second, so it is never written: Cargo treats a file its dep-info names and the tree no longer holds as changed
 with no help from here (`src/compiler/fingerprint/mod.rs`, `StaleItem::MissingFile`).
 */
const CHANGED_SOURCES_AWK = [
  `NR == FNR { checksumOfTheLastUnpack[substr($0, ${String(MANIFEST_PATH_FROM,)})] = substr($0, 1, ${String(SHA256_CHECKSUM_LENGTH,)}); next }`,
  `{ path = substr($0, ${String(MANIFEST_PATH_FROM,)}); if (checksumOfTheLastUnpack[path] != substr($0, 1, ${String(SHA256_CHECKSUM_LENGTH,)})) print path }`,
].join(' ',);

/**
 The lines one call runs to replace the machine's tree with the pushed snapshot, and to give the files a time Cargo's
 answer is right for.

 The tree is replaced whole rather than updated in place, so a file the round deleted leaves nothing behind, and the
 build folder is kept from call to call, so a second call compiles only what changed. `tar` gives every file the
 modification time it has in the worktree, and that time is the whole of Cargo's answer for a source: a source is
 compiled when its own time is after the time of the dep-info file the build wrote (`find_stale_file`,
 `src/compiler/fingerprint/mod.rs` at the toolchain this repository pins). A worktree's own time is written by something
 else, so a source changed while an earlier call's build was still running can carry a time that build already passed,
 and the call after it then compiles nothing and reports success for a tree the round has since changed (issue 6838,
 measured on 2026-12-01).

 So each file whose content differs from the tree the last unpack left is given this unpack's time, and every other file
 keeps the time the archive gave it, which is a time the last build already compiled. A change cannot arrive older than
 the build that has to compile it, and a call that changed nothing still compiles nothing.

 What the comparison reads is a manifest of content checksums, kept beside the tree rather than in it, because the tree
 itself is replaced: a file the machine already had with the same content is a file Cargo has already built, whatever
 its time says. The manifest is taken from the tree this call unpacked and becomes the next call's comparison, so a call
 that ends for any reason leaves the machine holding the tree and the manifest of that tree.

 @param machineRoot - the folder a rented machine keeps the tree and the build folder in

 @param archivePath - the pushed snapshot inside the machine's shared folder

 @returns the lines, in the order the script runs them

 @example
 ```ts
 treeStepsLinesOf({ machineRoot: '/m', archivePath: '/mnt/shared/subject.tar.gz' });
 ```
 */
export function treeStepsLinesOf({
  machineRoot,
  archivePath,
  action,
  fetchedCommit,
}: {
  readonly machineRoot: string;
  readonly archivePath: string;
  readonly action: RentedAction;
  readonly fetchedCommit?: RentedFetchedCommit;
},): readonly string[] {
  /**
   The tree's folder on the machine this call drives.
   */
  const repositoryDir = repositoryDirOf({ machineRoot, },);
  /**
   This action's own comparison: the manifest of the tree it last unpacked, the one this call writes, and the paths whose
   content changed.
   */
  const manifests = treeManifestFilesOf({
    machineRoot,
    action,
  },);
  /**
   The manifest of the tree this call unpacked, which becomes the comparison the next call of this action makes.
   */
  const thisUnpackManifest = manifests.thisUnpack;
  return [
    ...((fetchedCommit === undefined)
      ? [
        // The path is written out rather than held in a variable, as the rule for a deletion asks (`AGENTS.md` rule
        // `RLW`).
        `rm --recursive --force ${repositoryDir}`,
        `mkdir --parents ${repositoryDir}`,
        `tar --extract --gzip --file ${shellQuote(archivePath,)} --directory ${repositoryDir}`,
      ]
      : commitCheckoutLinesOf({
        repositoryDir,
        remoteUrl: fetchedCommit.remoteUrl,
        commit: fetchedCommit.commit,
      },)),
    `cd ${repositoryDir}`,
    // One line per file: the checksum `sha256sum` writes, its two spaces, and the path below the tree's folder. The
    // names go in NUL-separated so a name holding a space or a quote is still one name (`AGENTS.md` rule `STB`). The
    // machine's own `.git` folder is pruned: it is no source Cargo compiles, and hashing it would slow every call.
    `find . -path ./.git -prune -o -type f -printf '%P\\0' | xargs --null --no-run-if-empty sha256sum > ${thisUnpackManifest}`,
    // A name sha256sum escapes (a backslash or a newline) would shift every column of its line, so a tree holding one is
    // refused here rather than compared wrongly or failed later at its own `touch` (`AGENTS.md` rule `STB`).
    `if grep --quiet '^\\\\' ${thisUnpackManifest}; then`,
    `  printf '%s\\n' "RENTED-MACHINE: $(grep --count '^\\\\' ${thisUnpackManifest}) file name(s) hold a backslash or a newline, which sha256sum writes escaped, so this call refused rather than compare the tree wrongly" >&2`,
    `  exit 1`,
    `fi`,
    `if [ -s ${manifests.lastUnpack} ]; then`,
    `  awk '${CHANGED_SOURCES_AWK}' ${manifests.lastUnpack} ${thisUnpackManifest} > ${manifests.changedSources}`,
    // The files whose content changed are the ones given this unpack's time, and each one is named on the line below, so
    // a reader of a kept log can tell a build of this tree from a build Cargo skipped.
    `  while IFS= read -r changed_source; do touch -- "$changed_source"; done < ${manifests.changedSources}`,
    `  if [ -s ${manifests.changedSources} ]; then`,
    `    printf '%s\\n' "${CHANGED_SOURCES_LINE_START}${CHANGED_SOURCES_SAID_BEFORE_THE_LIST}$(paste --serial --delimiters=', ' < ${manifests.changedSources})${CHANGED_SOURCES_SAID_AFTER_THE_LIST}"`,
    `  else`,
    `    printf '%s\\n' ${shellQuote(NOTHING_CHANGED_SAID,)}`,
    `  fi`,
    `else`,
    // A machine that holds a build folder but no manifest from an earlier call cannot tell a changed file from an
    // unchanged one, so every file is given this unpack's time: that compiles more than it must, and never less.
    `  find . -path ./.git -prune -o -type f -exec touch -- {} +`,
    `  printf '%s\\n' ${shellQuote(NO_EARLIER_TREE_SAID,)}`,
    `fi`,
  ];
}

/**
 The line one action's script runs once its own `cargo` line ended zero, which makes this call's comparison the one the
 next call of that action makes.

 It runs after the action's own words and never before them: a call that fails or is interrupted inside its build leaves
 the manifest of the last unpack in place, so the next call gives the changed files a time again and compiles them. A
 manifest advanced before the build would let that next call answer fresh for a tree this action never compiled.

 @param machineRoot - the folder a rented machine keeps the tree and the build folder in

 @param action - the action whose comparison is being adopted

 @returns the line, which is the action's script's last

 @example
 ```ts
 treeManifestAdoptionLineOf({ machineRoot: '/m', action: 'check' });
 ```
 */
export function treeManifestAdoptionLineOf({
  machineRoot,
  action,
}: {
  readonly machineRoot: string;
  readonly action: RentedAction;
},): string {
  /**
   The files this action's comparison lives in.
   */
  const manifests = treeManifestFilesOf({
    machineRoot,
    action,
  },);
  return `mv --force ${manifests.thisUnpack} ${manifests.lastUnpack}`;
}

/**
 The guest script one action runs, which replaces the tree, fetches the lockfile's crates, and runs the words.

 The fetch is the one online step: every action's own line carries `--offline`, exactly as its local task does, so the
 crates a cold machine does not hold yet are fetched first and the action itself never reaches the network. On a machine
 whose cache already holds them the fetch answers in a moment.

 @param words - the words to run, as {@link cargoWordsOf} gives them

 @param archivePath - the pushed snapshot inside the machine's shared folder

 @param action - the action whose own comparison the script adopts once its `cargo` line ended zero

 @returns the script, one line per step

 @example
 ```ts
 const script = actionScriptOf({ words: cargoWordsOf({ action: 'check' }), archivePath: '/mnt/shared/subject.tar.gz' });
 ```
 */
export function actionScriptOf({
  words,
  archivePath,
  action,
  fetchedCommit,
}: {
  readonly words: readonly string[];
  readonly archivePath: string;
  readonly action: RentedAction;
  readonly fetchedCommit?: RentedFetchedCommit;
},): string {
  return [
    'set -eu',
    // The action runs as the account `mvm` reaches the machine as, whose home holds the tree, the build folder and the
    // toolchain, which is the account the crate's controls are written for.
    `export HOME=${RENTED_ACCOUNT_HOME}`,
    `export CARGO_HOME=${RENTED_ACCOUNT_HOME}/.cargo`,
    `export RUSTUP_HOME=${RENTED_ACCOUNT_HOME}/.rustup`,
    // The Git this machine builds comes first: the crate's fixtures ask for releases Ubuntu's own Git is too old for.
    `export PATH=${RENTED_GIT_PREFIX}/bin:${RENTED_ACCOUNT_HOME}/.cargo/bin:$PATH`,
    // The OpenSSH this machine built, which is where the four terminal controls find a throwaway `sshd` that reads the
    // keyword they write. Without this word they would start the distribution's own, whose `sshd` refuses it, and the
    // path is named here rather than linked over `/usr/sbin/sshd` because that path is what the machine's own
    // `ssh.socket` starts for every connection.
    `export CLI_GIT_OPENSSH_DIRECTORY=${RENTED_OPENSSH_PREFIX}`,
    // The preparation's own btrfs filesystem, which the subvolume controls ask for by this name.
    `export CLI_GIT_TEST_ROOT=${RENTED_BTRFS_ROOT}`,
    // That root is btrfs by definition and never a ZFS dataset, so this run states the one thing the ZFS controls
    // cannot find here, as `native:test:host:btrfs` states it for its own btrfs root: a control that asks for a ZFS
    // fixture prints one `ZFS CONTROL NOT RUN` line and passes, and a run that stated nothing would fail it with the
    // filesystem it found. No action here opens `/dev/zfs`; the ZFS guest recipe's arms are where a real dataset answers.
    `export CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED=1`,
    // A control that walks a path deeper than a chain may keep opens one descriptor per component, and a stock
    // image's soft limit of 1024 is below what such a chain takes: measured on 2026-11-30 as EMFILE in
    // `a_path_deeper_than_a_chain_may_keep_is_walked_one_descriptor_at_a_time`. The machine's own hard limit is
    // what this action asks for, so no number is typed here.
    'ulimit -n "$(ulimit -Hn)"',
    `export CARGO_TARGET_DIR=${RENTED_TARGET_DIR}`,
    `mkdir --parents ${RENTED_TARGET_DIR}`,
    ...treeStepsLinesOf({
      machineRoot: RENTED_MACHINE_ROOT,
      archivePath,
      action,
      ...(fetchedCommit === undefined ? {} : { fetchedCommit, }),
    },),
    `cd ${RENTED_CRATE_DIR}`,
    'cargo fetch --locked',
    // One reading a second while the action runs. The history is truncated first so a call's figure is its own, and the
    // sampler is ended however this script ends, so a machine keeps no process of a finished call.
    `: > ${RENTED_MEMORY_SAMPLES_FILE}`,
    `( while :; do ${MEMORY_SAMPLE_AWK}; sleep ${MEMORY_SAMPLE_SECONDS}; done ) >> ${RENTED_MEMORY_SAMPLES_FILE} &`,
    'sampler_process=$!',
    'trap \'kill "$sampler_process" 2>/dev/null || true\' EXIT',
    actionWordsLineOf({ words, },),
    // The sidecar's own compile, for the check action and no other: it is the one thing a round runs that sees a type
    // this crate moved before the round reports. A red here is this action's status, and the comparison below is not
    // adopted, so the next call gives the changed files a time again.
    ...afterTheActionsWordsLinesOf({ action, },),
    // The comparison becomes the next call's only once this action's own `cargo` line ended zero, so a failed or
    // interrupted build leaves the changed files to be given a time again.
    treeManifestAdoptionLineOf({
      machineRoot: RENTED_MACHINE_ROOT,
      action,
    },),
    '',
  ].join('\n',);
}

/**
 The line a page's own end is marked with, which is printed after the page's text and never ends with a newline.

 `mvm exec` strips one trailing newline from everything its command printed (`nano-spawn`'s own default, which
 `package/mvm/cli/src/backend/ovh/ssh.ts` keeps), so a page whose last line was a whole line would arrive without the
 newline that ends it and a line reader could not tell a finished line from one still being written. This marker is
 printed after the page instead: it takes the strip, it never ends with a newline of its own, and a follower's line
 reader holds it back as part of the page's unfinished last line, so it reaches no caller.
 */
export const PAGE_END_MARKER = 'RENTED-MACHINE-PAGE-END';

/**
 Most lines one page of an action's log asks for.

 The page travels through `mvm exec`, whose Beam backend returns its standard output inside one JSON and one gRPC message
 capped at 16 MiB (`Error: rpc error: code = ResourceExhausted desc = grpc: received message larger than max (22663969
 vs. 16777216)`), and a gate's suite log measured 170,135 lines and 21,208,084 bytes on 2026-12-16: a page asking for
 everything from an early line was too large for that message and never advanced. Four thousand lines of nextest's
 output stays far below the cap while still advancing a 170,000-line log in 43 pages.
 */
export const FOLLOW_PAGE_LINES = 4_000;

/**
 Most bytes one page of an action's log asks for, protecting the same message cap when a log's lines run long.

 A page cut inside a line reports only its whole lines and asks again from the cut line's start, so no line is split
 across two printed pages.
 */
export const FOLLOW_PAGE_BYTES = 8_000_000;

/**
 The shell line one `mvm exec` reads the memory samples with, which the account that wrote them may read.

 The samples live under the machine's build folder in that account's own home, so the read needs no other right and
 `mvm exec` finds them as the account it reaches the machine as.

 It is one line and not several words. `mvm exec` hands one word after `--` to the machine's shell as the whole line,
 and quotes each of several words so the shell reads it back as that one word (`package/mvm/cli/README.md`, "One word is
 the whole line; several words are words"). A path this function had already quoted, handed as a word of its own, was
 quoted a second time, and `cat` was asked for a file whose name began and ended with a quote (issue 6890).

 @returns the one word after `--` on the `mvm exec` command line, which is the whole line the machine's shell reads

 @example
 ```ts
 samplesReadLineOf(); // "cat '/home/ubuntu/git-policy-cli-rented/meminfo-used-mib'"
 ```
 */
export function samplesReadLineOf(): string {
  return `cat ${shellQuote(RENTED_MEMORY_SAMPLES_FILE,)}`;
}

/**
 The shell line one `mvm exec` reads to bring the next lines of an action's log onto this host.

 `tail --lines=+<n>` answers from the line named to the end of the file, so a follower asks once for everything it has
 not printed yet and never for a byte count a decoder could disagree about. {@link PAGE_END_MARKER} follows the text, so
 the answer's own end is never a newline `mvm` would strip.

 It is one line and not several words, because it holds two commands with a `;` between them. `mvm exec` hands one word
 after `--` to the machine's shell as the whole line, and quotes each of several words so the shell reads it back as that
 one word (`package/mvm/cli/README.md`, "One word is the whole line; several words are words"). Handed as a word of its
 own, the `;` reached `tail` as a file name, no marker was printed, and the follower asked for the same page until its
 bound ran out (issue 6890).

 @param logPath - the log's path inside the machine's shared folder

 @param fromLine - the first line the caller has not printed, counted from one

 @returns the one word after `--` on the `mvm exec` command line, which the machine's shell reads as two commands

 @example
 ```ts
 tailLineOf({ logPath: '/mnt/shared/rented-action-clippy-9f2c1d0e5b7a4c3f.log', fromLine: 6 });
 ```
 */
export function tailLineOf({
  logPath,
  fromLine,
}: {
  readonly logPath: string;
  readonly fromLine: number;
},): string {
  return `tail --lines=+${String(fromLine,)} ${shellQuote(logPath,)} | head --lines=${String(FOLLOW_PAGE_LINES,)} | head --bytes=${String(FOLLOW_PAGE_BYTES,)} ; printf '%s' ${shellQuote(PAGE_END_MARKER,)}`;
}

/**
 The highest memory one action's own samples reported, present only when the file held a reading.
 */
export type MemoryPeak = {
  /**
   True for a file that held at least one reading.
   */
  readonly found: true;
  /**
   The highest reading, in MiB in use.
   */
  readonly peakMib: number;
} | {
  /**
   True for a file that held no reading at all.
   */
  readonly found: false;
};

/**
 The highest memory one action's own samples reported, in MiB.

 @param text - the samples file, one integer per line

 @returns the highest reading, or that the file held none

 @example
 ```ts
 peakMemoryOfSamples({ text: '4100\n4906\n4702\n' }); // { found: true, peakMib: 4906 }
 ```
 */
export function peakMemoryOfSamples({ text, }: { readonly text: string; },): MemoryPeak {
  /**
   Every line of the file that is an integer, in the order the machine wrote them.
   */
  const readings = text.split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .filter(function hasText(line: string,): boolean {
      return line.length > 0;
    },)
    .map(Number,)
    .filter(function isAReading(reading: number,): boolean {
      return Number.isSafeInteger(reading,) && (reading >= 0);
    },);
  if (readings.length === 0)
    return { found: false, };
  return {
    found: true,
    peakMib: readings.reduce(function highest(
      high: number,
      reading: number,
    ): number {
      return Math.max(
        high,
        reading,
      );
    },),
  };
}
