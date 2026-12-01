/**
 The one script a rented machine runs for a whole gate: the worktree unpacked, the checks started beside the gate, the
 gate itself, and the two files a reader takes its stages from.

 The gate's words are the workstation's, read out of `mise.toml` by `bin/native-rented-gate-script.unit.test.ts` and
 repeated here as {@link GATE_PROGRAM_WORDS}: `native:test:container`'s second step is the program, run from the crate's
 own folder as the task runs it, and `native:ts-checks`'s program is the checks' one, run from the repository's own
 folder as the checks unit runs it. The container bounds are the gate's own, so nothing here names a `--memory` or a
 `--cpus`: what the machine does not need is the workstation's `systemd` unit caps, whose bounds exist because that
 machine is shared with every other round.

 Three files are this script's own evidence, and each names one producer:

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

import { shellQuote, } from './mvm-guest-command-line.ts';
import {
  RENTED_ACCOUNT_HOME,
  RENTED_GIT_PREFIX,
  RENTED_MACHINE_ACCOUNT,
  RENTED_MACHINE_ROOT,
  RENTED_PNPM_PREFIX,
} from './native-rented-machine-prepare.ts';
import {
  RENTED_CRATE_DIR,
  RENTED_REPOSITORY_DIR,
} from './native-rented-machine-command.ts';

//region The words a rented gate repeats

/**
 The program the gate runs, which is `native:test:container`'s second step word for word.
 */
export const GATE_PROGRAM_WORDS: readonly string[] = [
  'node',
  'bin/test-native-container.ts',
];

/**
 The program the checks run, which is `native:ts-checks`'s own command word for word.
 */
export const CHECKS_PROGRAM_WORDS: readonly string[] = [
  'node',
  'bin/native-ts-checks.ts',
];

/**
 The repository inside the machine the gate builds from, which every call replaces whole.
 */
export const RENTED_GATE_REPOSITORY_DIR: string = RENTED_REPOSITORY_DIR;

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
 The Node release this repository pins, unpacked under the machine's own root and put first on a script's search path.
 */
export const RENTED_NODE_PREFIX: string = `${RENTED_MACHINE_ROOT}/node`;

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

 @param checksDeadlineSeconds - the deadline every check is given, which `native:ts-checks` reads
 @param checksProcess - the shell variable this script reads the checks' process from
 @returns the lines that start the checks detached inside the script

 @example
 ```ts
 checksStartLinesOf({ checksDeadlineSeconds: 900, checksProcess: 'checks_process' });
 ```
 */
function checksStartLinesOf({
  checksDeadlineSeconds,
  checksProcess,
}: {
  readonly checksDeadlineSeconds: number;
  readonly checksProcess: string;
},): readonly string[] {
  return [
    `: > ${RENTED_GATE_CHECKS_LOG}`,
    `( set -o pipefail; cd ${shellQuote(RENTED_GATE_REPOSITORY_DIR,)} && ${wordsLineOf({
      words: [
        ...CHECKS_PROGRAM_WORDS,
        '--worktree',
        RENTED_GATE_REPOSITORY_DIR,
        '--deadline-seconds',
        String(checksDeadlineSeconds,),
      ],
    },)} 2>&1 | ${STAMP_FILTER} >> ${RENTED_GATE_CHECKS_LOG}; checks_status=$?; ${markLineOf({
      mark: 'checks-status',
    },)}; printf '%s%s\\n' 'CHECKS-END=' "$checks_status" >> ${RENTED_GATE_CHECKS_LOG} ) &`,
    `${checksProcess}=$!`,
  ];
}

//endregion The filters and the sampler

//region The two scripts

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
}: {
  readonly archivePath: string;
  readonly checksDeadlineSeconds: number;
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
    // The workspace's own tools are the ones this repository pins, so mise reads the repository's configuration and
    // installs nothing while it runs a task.
    `export MISE_TRUSTED_CONFIG_PATHS=${RENTED_GATE_REPOSITORY_DIR}`,
    `export MISE_YES=1`,
    // A control that walks a path deeper than a chain may keep opens one descriptor per component, and a stock image's
    // soft limit is below what such a chain takes; the machine's own hard limit is what this asks for.
    'ulimit -n "$(ulimit -Hn)"',
    `: > ${RENTED_GATE_TIMELINE}`,
    markLineOf({ mark: 'unpack-start', },),
    // The tree is replaced whole, so a file the round deleted is gone from the machine too, and the path is written out
    // rather than held in a variable, as the rule for a deletion asks.
    `rm --recursive --force ${RENTED_GATE_REPOSITORY_DIR}`,
    `mkdir --parents ${RENTED_GATE_REPOSITORY_DIR}`,
    `tar --extract --gzip --file ${shellQuote(archivePath,)} --directory ${RENTED_GATE_REPOSITORY_DIR}`,
    markLineOf({ mark: 'unpack-end', },),
    markLineOf({ mark: 'install-start', },),
    `cd ${shellQuote(RENTED_GATE_REPOSITORY_DIR,)}`,
    // The TypeScript checks run the workspace's own programs, so the workspace's dependencies are installed once here
    // from the lockfile the tree carries; nothing is installed from a resolution this call made up.
    'pnpm install --frozen-lockfile',
    markLineOf({ mark: 'install-end', },),
    ...samplerLinesOf(),
    markLineOf({ mark: 'checks-start', },),
    ...checksStartLinesOf({
      checksDeadlineSeconds,
      checksProcess: 'checks_process',
    },),
    markLineOf({ mark: 'gate-start', },),
    // The gate's own defaults are the container bounds the workstation runs it with, so nothing is passed but the
    // program: a bound the machine cannot spare is not this script's to lower.
    'set +e',
    `cd ${shellQuote(RENTED_CRATE_DIR,)} && ${wordsLineOf({ words: GATE_PROGRAM_WORDS, },)} 2>&1 | ${STAMP_FILTER} >> ${RENTED_GATE_LOG}`,
    'gate_status=$?',
    'set -e',
    // The gate's own end line is stamped into its own log, so the reader bounds the gate by it rather than by the
    // checks' lines that follow.
    `printf '%s %s%s\\n' "$(date +%s)" '${GATE_END_MARK}' "$gate_status" >> ${RENTED_GATE_LOG}`,
    markLineOf({ mark: 'gate-status', },),
    `printf '%s\\n' "$gate_status" > ${RENTED_MACHINE_ROOT}/rented-gate-status`,
    // The checks' own lines are put at the end of the gate's stream, so the follower prints them once the gate has
    // answered: they are a page of the same run, not a second one.
    `wait "$checks_process" || true`,
    `cat ${RENTED_GATE_CHECKS_LOG} >> ${RENTED_GATE_LOG}`,
    markLineOf({ mark: 'checks-end', },),
    'exit "$gate_status"',
    '',
  ].join('\n',);
}

/**
 The script a rented machine runs when only the checks are asked for, which is what a round runs while it mends one.

 @param checksDeadlineSeconds - the deadline every check is given

 @returns the script, one line per step

 @example
 ```ts
 const script = checksScriptOf({ checksDeadlineSeconds: 900 });
 ```
 */
export function checksScriptOf({ checksDeadlineSeconds, }: { readonly checksDeadlineSeconds: number; },): string {
  return [
    'set -eu',
    `export HOME=${RENTED_ACCOUNT_HOME}`,
    `export PATH=${RENTED_NODE_PREFIX}/bin:${RENTED_PNPM_PREFIX}:${RENTED_GIT_PREFIX}/bin:${RENTED_ACCOUNT_HOME}/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`,
    `export MISE_TRUSTED_CONFIG_PATHS=${RENTED_GATE_REPOSITORY_DIR}`,
    `export MISE_YES=1`,
    `: > ${RENTED_GATE_TIMELINE}`,
    `cd ${shellQuote(RENTED_GATE_REPOSITORY_DIR,)}`,
    'pnpm install --frozen-lockfile',
    'set +e',
    `set -o pipefail`,
    `${wordsLineOf({
      words: [
        ...CHECKS_PROGRAM_WORDS,
        '--worktree',
        RENTED_GATE_REPOSITORY_DIR,
        '--deadline-seconds',
        String(checksDeadlineSeconds,),
      ],
    },)} 2>&1 | ${STAMP_FILTER} >> ${RENTED_GATE_LOG}`,
    'checks_status=$?',
    'set -e',
    markLineOf({ mark: 'checks-status', },),
    'exit "$checks_status"',
    '',
  ].join('\n',);
}

/**
 The account whose home holds the tree, the toolchains and the build folder a gate writes.

 @returns the account name, which is the image's own
 */
export function rentedGateAccount(): string {
  return RENTED_MACHINE_ACCOUNT;
}

//endregion The two scripts
