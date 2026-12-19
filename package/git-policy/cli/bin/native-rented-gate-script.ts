/**
 The one script a rented machine runs for a whole gate: the worktree unpacked, the checks started beside the gate, the
 gate itself, and the two files a reader takes its stages from.

 The gate's steps are `bin/native-rented-gate-program.ts`, which is the four steps of `native:test:container` in the order
 that task runs them, on a machine with no `systemd` unit around it; `bin/native-rented-gate-images.ts` holds the image
 builds and the container bounds those steps run under, and those bounds are the gate's own measured ones. The checks'
 words are `native:ts-checks`'s program, read out of the committed Pants targets by `bin/native-rented-gate-script.unit.test.ts`
 and repeated here as {@link CHECKS_PROGRAM_WORDS}. Nothing here names a `--memory` or a `--cpus`: the workstation's `systemd`
 unit caps exist because that machine is shared with every other round, and this one is not.

 Four files are this script's own evidence, and each names one producer:

 - {@link RENTED_GATE_LOG}, every line the gate printed, each with the machine's epoch second in front of it, written by
   an `awk` filter that prints `systime()` and flushes every line so a follower's page is never left behind;
 - {@link RENTED_GATE_CHECKS_LOG}, the checks' own lines, stamped the same way;
 - {@link RENTED_GATE_SAMPLES_FILE}, one line a second holding the machine's memory in use and the containers `podman ps`
   named, which is where the suite's and Clippy's own lives come from;
 - {@link RENTED_GATE_TIMELINE}, one `<epoch second> <mark>` line per step of the script, so a reader can say when the
   tree was unpacked, when the checks started and when the gate answered.

 The gate's status is read through `pipefail` and never through `${PIPESTATUS[0]}`
 (`doc/troubleshooting/systemd-run-expands-dollar-brace-in-the-command-it-is-given.md` mirrors the shell rule), and the
 script ends with that status, so the detached-script launcher's own `DONE=` line carries the gate's answer.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import {
  shellQuote,
} from './mvm-guest-command-line.ts';
import {
  RENTED_ACCOUNT_HOME,
  RENTED_GIT_PREFIX,
  RENTED_MACHINE_ACCOUNT,
  RENTED_MACHINE_ROOT,
  RENTED_NODE_PREFIX,
  RENTED_PNPM_PREFIX,
} from './native-rented-machine-prepare.ts';
import {
  RENTED_CRATE_DIR,
  RENTED_REPOSITORY_DIR,
} from './native-rented-machine-command.ts';
import { commitCheckoutLinesOf, } from './native-rented-commit-checkout.ts';
import type { RentedFetchedCommit, } from './native-rented-commit-source.ts';

//region The account the machine's own work belongs to

/**
 The words every line that prepares or runs the account's own work is started by: `runuser`'s, with the machine's
 account named after it.

 Only the container engine stays root, because a rootful engine is the mode whose bounds need nothing else prepared. The
 tree, the workspace's dependencies, the crate's registry and the three checks are the account's, and root preparing any
 of them leaves files the account cannot read: measured on a fresh gate machine on 2026-12-02,
 `/home/ubuntu/.cargo/registry/src/…/fnv-1.0.7/lib.rs` stood `-rw-r----- root root` after the gate's own `cargo fetch`,
 so the account's compile answered `permission denied when opening file`, and
 `/home/ubuntu/temp` stood `drwx------ root root` after the root-run checks, so a control could not create its socket
 directory (`doc/troubleshooting/a-fresh-gate-machines-account-cannot-read-what-root-prepared-for-it.md`).
 */
export const ACCOUNT_WORDS: readonly string[] = [
  'runuser',
  '--user',
  RENTED_MACHINE_ACCOUNT,
  '--',
];

/**
 One shell line as the machine's account runs it.

 @param line - the line's own words, as root would run them

 @returns the same words behind the account's own

 @example
 ```ts
 lineAsTheAccount({ line: 'cargo fetch --locked' }); // 'runuser --user ubuntu -- cargo fetch --locked'
 ```
 */
export function lineAsTheAccount({ line }: { readonly line: string; }): string {
  return `${ACCOUNT_WORDS.join(' ',)} ${line}`;
}

//endregion The account the machine's own work belongs to

/**
 The Node program that prints the checkout search path the environment launcher computes for this tree.

 It names the tree's root explicitly, so it runs before the launcher's Git-marker walk can fail on an unpacked archive
 and before the launcher build writes `dist`, and it reads the same declarations the launcher command reads.
 */
export const LAUNCHER_PATH_NODE_SCRIPT: string =
  'import { computeEnvironment } from "@monochromatic-dev/environment-launcher/ts"; const computed = await computeEnvironment({ cwd: process.cwd(), env: process.env, root: process.cwd() }); process.stdout.write(computed.path);';

/**
 The shell line that gives the script and every child the checkout search path the environment launcher computes.

 The account has to run the Node program, because the launcher refuses a declaration owned by another user, and the
 directory is the tree the account already installs into.

 @returns the line, which `export`s `PATH` for the rest of the script

 @example
 ```ts
 launcherPathLineOf(); // 'export PATH="$(runuser --user ubuntu -- node ... )"'
 ```
 */
function launcherPathLineOf(): string {
  return `export PATH="$(${lineAsTheAccount({ line: `node --input-type=module-typescript -e ${shellQuote(LAUNCHER_PATH_NODE_SCRIPT,)}`, }) })"`;
}

//region The words a rented gate repeats

/**
 The program the gate runs: the four steps of `native:test:container`, run by the module that is that task's second step
 repeated for a machine with no `systemd` unit around it.

 `bin/native-rented-gate-program.ts` names every stage each step is, and `bin/native-rented-gate-images.ts` holds the
 bounds those steps run under.
 */
export const GATE_PROGRAM_WORDS: readonly string[] = [
  'node',
  'bin/native-rented-gate-program.ts',
];

/**
 The line one check's own end is marked with in the checks' log, followed by the task's name and its status.

 The reader takes each check's answer from this line, because the three run beside each other in one file and only the
 task's own status says which of them passed.
 */
export const CHECK_END_MARK = 'CHECKS-END:';

/**
 The words one check is run by: the environment launcher running Pants over one of the package's three recorded check
 targets.

 `native:ts-checks` starts each of the three in a capped systemd scope of its own, and a rented machine reached over SSH
 gives the account that runs a gate no user manager to put a scope in: measured on the first call, `systemd-run --user`
 answers no bus from that session. So the three are started here through Pants, with the environment launcher supplying
 the checkout's search path, and the caps the scopes carried are what a machine rented for one gate has no other work to
 share.
 */
export const CHECK_PROGRAM_WORDS: readonly string[] = [
  'launcher',
  'exec',
  '--',
  'pants',
  '--no-pantsd',
  'export-codegen',
];

/**
 The three tasks a gate's checks run, which are the package's recorded check tasks
 (`bin/native-check-answers.ts`, `recordedCheckTasks`): its unit tests, its types and its lint.
 */
export const RENTED_GATE_CHECK_TASKS: readonly string[] = [
  '//package/git-policy/cli:test.unit',
  '//package/git-policy/cli:lint.types',
  '//package/git-policy/cli:lint.oxlint',
];

/**
 The prefix every one of those tasks carries, which a check's mark leaves out so a line of the checks' log names the
 check by itself.
 */
export const CHECK_TASK_PACKAGE_PREFIX = '//package/git-policy/cli:';

/**
 The name one check's mark carries: the task's own name without its package prefix.

 @param task - the task as the script's own list spells it

 @returns the name the mark and the call's own line carry

 @example
 ```ts
 checkSourceNameOf({ task: '//package/git-policy/cli:test.unit' }); // 'test.unit'
 ```
 */
export function checkSourceNameOf({ task }: { readonly task: string; },): string {
  return task.replace(
    CHECK_TASK_PACKAGE_PREFIX,
    '',
  );
}

//endregion The words a rented gate repeats

//region Where the evidence is written

/**
 Every line the gate printed, each with the machine's epoch second in front of it.
 */
export const RENTED_GATE_LOG: string = `${RENTED_MACHINE_ROOT}/rented-gate.log`;

/**
 The checks' own lines, stamped the same way as the gate's.
 */
export const RENTED_GATE_CHECKS_LOG: string = `${RENTED_MACHINE_ROOT}/rented-checks.log`;

/**
 One `<epoch second> <mark>` line per step of the script, which places each step on the machine's clock.
 */
export const RENTED_GATE_TIMELINE: string = `${RENTED_MACHINE_ROOT}/rented-timeline.log`;

/**
 One line a second holding the machine's memory in use and the containers `podman ps` named.
 */
export const RENTED_GATE_SAMPLES_FILE: string = `${RENTED_MACHINE_ROOT}/rented-samples.txt`;

/**
 The line the gate's script stamps into the gate's own log when the gate has answered, followed by its status.

 The checks' lines are appended after it, so the reader bounds the gate by this line and never by the last line of a
 file that also holds the checks.
 */
export const GATE_END_MARK = 'GATE-END=';


//endregion Where the evidence is written

//region The filters and the sampler

/**
 The `awk` program that puts the machine's own epoch second in front of every line it reads.
 */
export const STAMP_FILTER = `awk '{ print systime(), $0; fflush() }'`;

/**
 The `awk` program that reads the memory in use out of `/proc/meminfo`, in MiB.
 */
const MEMORY_IN_USE_AWK =
  `awk '/^MemTotal:/{total=$2} /^MemAvailable:/{available=$2} END{print int((total-available)/1024)}' /proc/meminfo`;

/**
 The words that read the names of the containers running at this moment, joined by a comma on one line.
 */
const CONTAINER_NAMES_WORDS = `podman ps --format '{{.Names}}' | tr '\\n' ','`;

/**
 How often the sampler writes a line, in seconds.
 */
const SAMPLE_SECONDS = '1';

/**
 The lines that start the sampler, which writes one line a second while the gate runs and stops with the script.

 The samples file is truncated first, so a call's figures are that call's alone.

 @returns the lines that start and end the sampler

 @example
 ```ts
 samplerLinesOf(); // [': > /home/ubuntu/.../rented-samples.txt', ...]
 ```
 */
function samplerLinesOf(): readonly string[] {
  return [
    `: > ${RENTED_GATE_SAMPLES_FILE}`,
    `( while :; do printf '%s %s %s\\n' "$(date +%s)" "$(${MEMORY_IN_USE_AWK})" "$(${CONTAINER_NAMES_WORDS})" >> ${RENTED_GATE_SAMPLES_FILE}; sleep ${SAMPLE_SECONDS}; done ) &`,
    'sampler_process=$!',
    `trap 'kill "$sampler_process" 2>/dev/null || true' EXIT`,
  ];
}

/**
 One line of the timeline file, written at the step it marks.

 @param mark - the step's own name, as a reader matches it

 @returns the shell line that writes it

 @example
 ```ts
 markLineOf({ mark: 'gate-start' }); // `printf '%s %s\n' "$(date +%s)" gate-start >> /.../rented-timeline.log`
 ```
 */
function markLineOf({ mark, }: { readonly mark: string; },): string {
  return `printf '%s %s\\n' "$(date +%s)" ${shellQuote(mark,)} >> ${RENTED_GATE_TIMELINE}`;
}

/**
 The words one program is run by, each quoted so the machine's shell reads it as one word.

 @param words - the words to run

 @returns the whole line, with every word quoted

 @example
 ```ts
 wordsLineOf({ words: ['node', 'bin/a b.ts'] }); // "'node' 'bin/a b.ts'"
 ```
 */
function wordsLineOf({ words, }: { readonly words: readonly string[]; },): string {
  return words.map(function quoted(word: string,): string {
    return shellQuote(word,);
  },)
    .join(' ',);
}

/**
 The lines that run the checks beside the gate, stamped and written to the checks' own log, with their status marked.

 The checks write their own answers as they end, and this script's line waits for all of them: the gate is what the exit
 status ends with, and a checks run that ends first never stops the gate.

 Each check's own status is caught into a variable and printed from it, never read from `$?` after a line the subshell's
 `set -e` could have ended it at: a check that fails is the one whose name the record needs most, and the pipeline that
 carries its status is the last command of the subshell, so an uncaught nonzero status ends the subshell before the
 `printf` of the mark. A rented machine's call of 2026-12-04 lost two marks of three that way
 (`package/git-policy/cli/doc/the-end-mark-a-check-that-fails-writes-2026-12-04.md`).

 @param checksDeadlineSeconds - the deadline every check is given, which `native:ts-checks` reads

 @param checksProcess - the shell variable this script reads the checks' process from

 @returns the lines that start the checks detached inside the script

 @example
 ```ts
 checksStartLinesOf({ checksDeadlineSeconds: 900, checksProcess: 'checks_process' });
 ```
 */
function checksStartLinesOf({
  checksProcess,
  checksDeadlineSeconds,
}: {
  readonly checksProcess: string;
  readonly checksDeadlineSeconds: number;
},): readonly string[] {
  return [
    `: > ${RENTED_GATE_CHECKS_LOG}`,
    `${checksProcess}=''`,
    ...RENTED_GATE_CHECK_TASKS.map(function onePerTask(task: string,): string {
      /**
       The source name the mark carries, which is the task's own name with its package prefix taken off.
       */
      const sourceName = checkSourceNameOf({ task, },);
      /**
       The check's own command line, which runs its Pants target through the environment launcher under the deadline the
       call gave.
       */
      const command = wordsLineOf({
        words: [
          ...CHECK_PROGRAM_WORDS,
          task,
        ],
      },);
      /**
       The shell's own reference to the process list, which this run appends each check's number to.
       */
      const processList = `\${${checksProcess}}`;
      return `( set -o pipefail; check_status=0; cd ${shellQuote(RENTED_REPOSITORY_DIR,)} && ${lineAsTheAccount({ line: `timeout ${String(checksDeadlineSeconds,)} ${command}`, })} 2>&1 | ${STAMP_FILTER} | tee --append ${RENTED_GATE_CHECKS_LOG} || check_status=$?; printf '\\n%s %s %s %s\\n' "$(date +%s)" '${CHECK_END_MARK}' '${sourceName}' "$check_status" | tee --append ${RENTED_GATE_CHECKS_LOG} > /dev/null ) & ${checksProcess}="${processList} $!"`;
    },),
  ];
}

//endregion The filters and the sampler

//region The two scripts

/**
 The lines a gate's script runs to lay the tree down, either by unpacking the pushed archive or by checking out the
 exact commit from its anonymous remote as the machine's account.

 @param fetchedCommit - the commit and anonymous remote URL, absent when the archive is unpacked

 @returns the lines that put the tree in place

 @example
 ```ts
 gateTreeLinesOf({ fetchedCommit: { commit, remoteUrl } });
 ```
 */
export function gateTreeLinesOf({
  archivePath,
  fetchedCommit,
}: {
  readonly archivePath: string;
  readonly fetchedCommit?: RentedFetchedCommit;
},): readonly string[] {
  if (fetchedCommit !== undefined) {
    return commitCheckoutLinesOf({
      repositoryDir: RENTED_REPOSITORY_DIR,
      remoteUrl: fetchedCommit.remoteUrl,
      commit: fetchedCommit.commit,
      gitPrefix: `${ACCOUNT_WORDS.join(' ',)} `,
      beforeInitLines: [`chown ${RENTED_MACHINE_ACCOUNT}:${RENTED_MACHINE_ACCOUNT} ${RENTED_REPOSITORY_DIR}`,],
    },);
  }
  return [
    // The tree is replaced whole, so a file the round deleted is gone from the machine too, and the path is written out
    // rather than held in a variable, as the rule for a deletion asks.
    `rm --recursive --force ${RENTED_REPOSITORY_DIR}`,
    `mkdir --parents ${RENTED_REPOSITORY_DIR}`,
    // The tree is the account's before anything is unpacked into it, and the extraction is the account's own: a tree
    // root unpacked is a tree the account's checks and builds cannot write to.
    `chown ${RENTED_MACHINE_ACCOUNT}:${RENTED_MACHINE_ACCOUNT} ${RENTED_REPOSITORY_DIR}`,
    lineAsTheAccount({ line: `tar --extract --gzip --file ${shellQuote(archivePath,)} --directory ${RENTED_REPOSITORY_DIR}`, }),
  ];
}

/**
 The script a rented machine runs for a whole gate.

 @param archivePath - the pushed snapshot inside the machine's shared folder

 @param checksDeadlineSeconds - the deadline every check is given, which `native:ts-checks` reads

 @returns the script, one line per step

 @example
 ```ts
 const script = gateScriptOf({ archivePath: '/mnt/shared/subject.tar.gz', checksDeadlineSeconds: 900 });
 ```
 */
export function gateScriptOf({
  archivePath,
  checksDeadlineSeconds,
  fetchedCommit,
}: {
  readonly archivePath: string;
  readonly checksDeadlineSeconds: number;
  readonly fetchedCommit?: RentedFetchedCommit;
},): string {
  return [
    'set -eu',
    // The gate's status is the pipeline's, so each line of the gate's own stream is stamped and the pipeline's status is
    // still the program's; the reader never sees `${PIPESTATUS[0]}`.
    'set -o pipefail',
    // The gate and its containers belong to the account an OVHcloud image logs in as, which root reaches, so every path
    // below is that account's own and no step needs it to be anything else.
    `export HOME=${RENTED_ACCOUNT_HOME}`,
    `export CARGO_HOME=${RENTED_ACCOUNT_HOME}/.cargo`,
    `export RUSTUP_HOME=${RENTED_ACCOUNT_HOME}/.rustup`,
    // The pinned Node comes first, then pnpm's own release, then the Git this machine builds, then cargo's programs: the
    // gate runs its own programs under this Node, and the checks' tasks run the workspace's.
    `export PATH=${RENTED_NODE_PREFIX}/bin:${RENTED_PNPM_PREFIX}:${RENTED_GIT_PREFIX}/bin:${RENTED_ACCOUNT_HOME}/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`,
    // A control that walks a path deeper than a chain may keep opens one descriptor per component, and a stock image's
    // soft limit is below what such a chain takes; the machine's own hard limit is what this asks for.
    'ulimit -n "$(ulimit -Hn)"',
    `: > ${RENTED_GATE_TIMELINE}`,
    // Every file this run's report is read from is truncated first, so a machine a call before this one left standing
    // reports this run and never the last one's tail.
    `: > ${RENTED_GATE_LOG}`,
    markLineOf({ mark: 'unpack-start', },),
    ...gateTreeLinesOf({
      archivePath,
      ...(fetchedCommit === undefined ? {} : { fetchedCommit, }),
    },),
    markLineOf({ mark: 'unpack-end', },),
    markLineOf({ mark: 'install-start', },),
    `cd ${shellQuote(RENTED_REPOSITORY_DIR,)}`,
    // The TypeScript checks run the workspace's own programs, so the workspace's dependencies are installed once here
    // from the lockfile the tree carries; nothing is installed from a resolution this call made up. The install is the
    // account's, because the modules it writes are read and rebuilt by the account's checks.
    lineAsTheAccount({ line: 'pnpm install --frozen-lockfile', }),
    // Pants finds its system binaries on the search path, so the tree's workspace bin folders must stand on it before
    // the first Pants run: the launcher build below itself needs rolldown from `node_modules/.bin`.
    launcherPathLineOf(),
    // The environment launcher is a workspace package built from this tree; its command delegates to the built entry
    // point, so the checks run with the checkout's search path and declarations.
    lineAsTheAccount({ line: 'pants --no-pantsd export-codegen //package/environment/launcher:build', }),
    markLineOf({ mark: 'install-end', },),
    ...samplerLinesOf(),
    markLineOf({ mark: 'checks-start', },),
    ...checksStartLinesOf({
      checksDeadlineSeconds,
      checksProcess: 'checks_process',
    },),
    // The gate's image build vendors the crate's registry sources out of the machine's own Cargo cache, and every step
    // of it runs offline, so the cache is filled once here rather than by a step of the gate. The fuzz sidecar beside
    // the package is fetched too: the gate's first step resolves that crate's lock, and what it names is not in the
    // wrapper's own.
    `cd ${shellQuote(RENTED_CRATE_DIR,)}`,
    // Both fetches are the account's: the sources they unpack are the ones its own builds read, and root unpacking them
    // leaves `registry/src` root-owned with the crate archives' own `-rw-r-----` modes.
    lineAsTheAccount({ line: 'cargo fetch --locked', }),
    lineAsTheAccount({ line: 'cargo fetch --locked --manifest-path ../cli.fuzz/Cargo.toml', }),
    markLineOf({ mark: 'gate-start', },),
    // The gate's own defaults are the container bounds the workstation runs it with, so nothing is passed but the
    // program: a bound the machine cannot spare is not this script's to lower.
    'set +e',
    `cd ${shellQuote(RENTED_CRATE_DIR,)} && ${wordsLineOf({ words: GATE_PROGRAM_WORDS, },)} 2>&1 | ${STAMP_FILTER} | tee --append ${RENTED_GATE_LOG}`,
    'gate_status=$?',
    'set -e',
    // The gate's own end line is stamped into its own log, so the reader bounds the gate by it rather than by the
    // checks' lines that follow.
    `printf '%s %s%s\\n' "$(date +%s)" '${GATE_END_MARK}' "$gate_status" | tee --append ${RENTED_GATE_LOG}`,
    markLineOf({ mark: 'gate-status', },),
    `printf '%s\\n' "$gate_status" > ${RENTED_MACHINE_ROOT}/rented-gate-status`,
    // The checks' own lines are put at the end of the gate's stream, so the follower prints them once the gate has
    // answered: they are a page of the same run, not a second one.
    'for checks_pid in $checks_process; do wait "$checks_pid" || true; done',
    `cat ${RENTED_GATE_CHECKS_LOG} >> ${RENTED_GATE_LOG}`,
    markLineOf({ mark: 'checks-end', },),
    'exit "$gate_status"',
    '',
  ].join('\n',);
}

/**
 The script a rented machine runs when only the checks are asked for, which is what a round runs while it mends one.

 The three are the same three tasks the gate's own script starts beside the gate, run the same way, and the tree they run
 on is the one this call pushed: the script lays that tree down itself, with the four lines the gate's own script uses to
 replace it, so a `checks` call is a round's first call on a fresh machine and never a call that needs a gate to have run
 before it. The tree is replaced whole so a file the round deleted leaves nothing behind that a check would still read, and
 the compile output lives outside the tree (`{@link RENTED_TARGET_DIR}`), so replacing it costs the machine no build. The
 unpack and the install are the account's own, as they are in the gate's script, because a tree or a dependency folder root
 made is one the account's checks cannot write to.

 @param archivePath - the pushed snapshot inside the machine's shared folder

 @param checksDeadlineSeconds - the deadline every check is given

 @returns the script, one line per step

 @example
 ```ts
 const script = checksScriptOf({ archivePath: '/mnt/shared/gate-subject.tar.gz', checksDeadlineSeconds: 900 });
 ```
 */
export function checksScriptOf({
  archivePath,
  checksDeadlineSeconds,
  fetchedCommit,
}: {
  readonly archivePath: string;
  readonly checksDeadlineSeconds: number;
  readonly fetchedCommit?: RentedFetchedCommit;
},): string {
  return [
    'set -eu',
    `export HOME=${RENTED_ACCOUNT_HOME}`,
    `export PATH=${RENTED_NODE_PREFIX}/bin:${RENTED_PNPM_PREFIX}:${RENTED_GIT_PREFIX}/bin:${RENTED_ACCOUNT_HOME}/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`,
    `: > ${RENTED_GATE_TIMELINE}`,
    `: > ${RENTED_GATE_CHECKS_LOG}`,
    markLineOf({ mark: 'unpack-start', },),
    ...gateTreeLinesOf({
      archivePath,
      ...(fetchedCommit === undefined ? {} : { fetchedCommit, }),
    },),
    markLineOf({ mark: 'unpack-end', },),
    `cd ${shellQuote(RENTED_REPOSITORY_DIR,)}`,
    // The install is the account's, as it is in the gate's own script: root installing the workspace's dependencies with
    // the account's home in `HOME` makes root-owned folders under that home (`~/.local/share/pnpm/store`), which the
    // account's own tools then cannot write beside.
    lineAsTheAccount({ line: 'pnpm install --frozen-lockfile', }),
    launcherPathLineOf(),
    lineAsTheAccount({ line: 'pants --no-pantsd export-codegen //package/environment/launcher:build', }),
    markLineOf({ mark: 'checks-start', },),
    ...checksStartLinesOf({
      checksDeadlineSeconds,
      checksProcess: 'checks_process',
    },),
    // Every check's own end line is read back, and the step is red when any of the three is.
    'for checks_pid in $checks_process; do wait "$checks_pid" || true; done',
    `checks_failed=0`,
    ...RENTED_GATE_CHECK_TASKS.map(function readBack(task: string,): string {
      /**
       The source name the mark carries, which is the task's own name with its package prefix taken off.
       */
      const sourceName = checkSourceNameOf({ task, },);
      return `if ! grep --quiet ' ${CHECK_END_MARK} ${sourceName} 0$' ${RENTED_GATE_CHECKS_LOG}; then checks_failed=1; fi`;
    },),
    markLineOf({ mark: 'checks-end', },),
    'exit "$checks_failed"',
    '',
  ].join('\n',);
}

//endregion The two scripts
