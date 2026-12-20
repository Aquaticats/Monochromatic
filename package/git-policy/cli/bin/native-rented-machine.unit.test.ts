/**
 What one round's command line asks a rented machine for, and the few decisions a call makes off the machine.

 The command line is read here the way `mvm` reads its own (`--backend <kind>` anywhere after the action, or
 `MVM_BACKEND`), so a round may spell the backend either way and the machine's name is what follows the action. The
 rest of this file's subjects are the answers a call makes before it reaches a machine: the worktree-relative names the
 snapshot is written from, the `tar` words that write it, the deletion line an interrupted call prints, and the
 preparation's own text with the two releases it installs.
 */
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  ACTION_TIMEOUT_MS,
  asTheAccount,
  main,
  makeTheMachineWhenNoneIsListed,
  rentedOptionsOf,
  RENTED_STEPS,
} from './native-rented-machine.ts';
import {
  machineListing,
  type MachineListing,
} from './native-rented-machine-listing.ts';
import { prefixOfTheMachinesName, } from './native-rented-machine-machines-of-a-round.ts';
import { createGateScratchDirectory, } from './stand-in-gate-programs-for-tests.ts';
import {
  createMvmStandIn,
  runAStandInDriver,
  standInCalls,
  type StandInAnswer,
} from './stand-in-mvm-for-tests.ts';
import {
  announceTheMachineOnInterrupt,
  deleteRequestOf,
} from './native-rented-machine-interrupt-notice.ts';
import {
  repositoryRootEntries,
  snapshotEntryNames,
  snapshotTarWordsOf,
} from './native-rented-machine-worktree-snapshot.ts';
import {
  RENTED_MEMORY_SAMPLES_FILE,
  RENTED_REPOSITORY_DIR,
} from './native-rented-machine-command.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';
import { GUEST_BACKENDS, } from './mvm-guest-backend.ts';
import { gateMachineSizeWords, } from './native-rented-gate-machine-size.ts';
import {
  NEXTEST_DOWNLOAD_URL,
  prepareScriptOf,
  RENTED_ACCOUNT_HOME,
  RENTED_BTRFS_IMAGE,
  RENTED_BTRFS_IMAGE_SIZE,
  RENTED_BTRFS_MODULES_ROOT,
  RENTED_BTRFS_ROOT,
  RENTED_GIT_LFS_RELEASE,
  RENTED_GIT_LFS_PREFIX,
  RENTED_GIT_LFS_TARBALL_SHA256,
  RENTED_GIT_LFS_TARBALL_URL,
  RENTED_GIT_MANPAGES_DIRECTORY,
  RENTED_GIT_MANPAGES_TARBALL_SHA256,
  RENTED_GIT_MANPAGES_TARBALL_URL,
  RENTED_GIT_PREFIX,
  RENTED_GIT_RELEASE,
  RENTED_GIT_TARBALL_SHA256,
  RENTED_GIT_TARBALL_URL,
  RENTED_KERNEL_SOURCE_SITE,
  RENTED_MACHINE_ACCOUNT,
  RENTED_MACHINE_PACKAGES,
  RENTED_LAUNCHER_PATH,
  RENTED_PANTS_PREFIX,
  RENTED_OPENSSH_PREFIX,
  RENTED_OPENSSH_PRIVSEP_PATH,
  RENTED_OPENSSH_RELEASE,
  RENTED_OPENSSH_TARBALL_SHA256,
  RENTED_OPENSSH_TARBALL_URL,
  RENTED_PNPM_PREFIX,
  RUSTUP_INIT_RELEASE,
  RUSTUP_INIT_SHA256,
  RUSTUP_INIT_URL,
} from './native-rented-machine-prepare.ts';

/**
 The machine this file's listing cases name, which no real provider is ever asked about.
 */
const LISTED_MACHINE = 'zh-r1';

/**
 Another machine a fixture's listing names, so a listing that was read can name machines and still name none of this
 call's, and the second name a listing of one round's prefix holds.
 */
const ANOTHER_MACHINE = 'zh-r2';

/**
 A machine name that begins with no round's prefix: one letter and no hyphen, which the tool refuses because it cannot
 tell which machines such a name would make a call end.
 */
const A_NAME_OUTSIDE_A_ROUND = 'r1';

/**
 A machine name whose first three characters are a round's prefix in another case, which the tool refuses because a
 round's prefix is two lowercase Latin letters and a hyphen and no backend's own case rule is known here.
 */
const AN_UPPERCASE_PREFIX_MACHINE = 'ZH-r1';

/**
 A machine whose name begins the prefix `zh-` and is no machine at all, so a listing case reads the hyphen after the two
 letters and not the two letters alone.
 */
const A_THIRD_MACHINE = 'zh-r3';

/**
 The rows a fixture's listing holds beside this round's machines, each of which the tool's own cut of the listing has to
 drop: another round's prefix that shares one letter, the round's two letters and then a letter where the hyphen belongs,
 the two letters later in a name, the same letters in another case, and a row of another shape.

 These shapes are this fixture's own and no claim about what a real `mvm list` prints rests on them: the stand-in `mvm`
 answers a `list` with whatever rows a case hands it and ignores the `--prefix` word it was given
 (`bin/stand-in-mvm-for-tests.ts`), so what drops them is the tool's own cut and nothing else. The row of another shape
 is made up: it stands for a line of a listing that is not a machine's row at all.
 */
const ROWS_UNDER_OTHER_PREFIXES_AND_SHAPES: readonly string[] = [
  'za-r1',
  'oh-r1',
  'zhx-r1',
  'xzh-r1',
  'mvm-zh-r1',
  'ZH-r1',
  'zh_r1',
  'zh',
  'total 2 machines of the provider',
];

/**
 The two letters and the hyphen both machines of this file's listings begin with, which is the round's prefix the tool
 reads from a machine's own name.
 */
const THE_ROUNDS_PREFIX = 'zh-';

/**
 The machine the pages of this package show in their command lines, which the tool refuses.

 A page a person copies a command line from may not hand out a name the tool accepts: two lowercase Latin letters can be a
 running round's prefix, and a destroy ends every machine of the prefix it reads from the machine's own name, so a pasted
 example would end another round's machines. This name is no round's prefix: it is four letters and no hyphen where the
 round's two letters and the hyphen belong, which `prefixOfTheMachinesName` refuses before anything reaches a provider, and
 it reads as a sample beside the commands it stands in.
 */
const SAMPLE_MACHINE = 'sample-r1';

/**
 The characters a machine's name is written with in a page: the letters and digits of a name, the hyphen of the round's
 prefix and of the counter before it, the underscore a word of a page may carry, and the angle brackets a page writes a
 placeholder in.

 A page's prose, its fenced examples and its module doc stand in the same text, so a name is read as the run of these
 characters around it, which ends at a space, a quote, a comma, a colon, a slash or an equals sign.
 */
const A_MACHINE_NAME_CHARACTERS = new Set('abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_<>-',);

/**
 The two characters a machine's name carries before the counter a call adds: the hyphen and the `r` of `-r1`.

 A word is a machine's name when it ends those two characters and a counter, which is what `mvm` writes for every machine
 of a round (`package/mvm/cli/src/machines-of-round.ts`).
 */
const A_MACHINE_COUNTER_START = '-r';

/**
 The digit a machine's counter begins at.
 */
const COUNTER_FIRST_DIGIT = '0';

/**
 The digit a machine's counter ends at.
 */
const COUNTER_LAST_DIGIT = '9';

/**
 Whether one character is a decimal digit.

 @param character - the character to judge, which is empty text where a word holds none at that place

 @returns whether that character is a digit

 @example
 ```ts
 isADigit({ character: '1' }); // true
 isADigit({ character: 'r' }); // false
 ```
 */
function isADigit({ character, }: { readonly character: string; },): boolean {
  return (character >= COUNTER_FIRST_DIGIT) && (character <= COUNTER_LAST_DIGIT);
}

/**
 The word a page shows a machine by, as the run of name characters around it.

 @param word - one run of a page's name characters

 @returns whether that run ends the hyphen, the `r` and the counter of a machine's name

 @example
 ```ts
 carriesAMachineCounter({ word: 'sample-r1' }); // true
 carriesAMachineCounter({ word: 'sample' }); // false
 ```
 */
function carriesAMachineCounter({ word, }: { readonly word: string; },): boolean {
  /**
   The word's characters from its end back to its start, which is the order the counter is read in.
   */
  const fromTheEnd = Array.from(word,).toReversed();
  /**
   How many digits stand at the word's end, which is the counter's own length.
   */
  const counterLength = fromTheEnd.findIndex(function notADigit(character: string,): boolean {
    return !isADigit({ character, },);
  },);
  /**
   Whether every character of the word is a digit, where {@link counterLength} found no other character at all.
   */
  const allDigits = counterLength === (-1);
  if (allDigits)
    return false;
  if (counterLength === 0)
    return false;
  /**
   Where the counter starts, which is what the two characters before it are read from.
   */
  const counterStart = word.length - counterLength;
  return word.slice(counterStart - A_MACHINE_COUNTER_START.length, counterStart,) === A_MACHINE_COUNTER_START;
}

/**
 Every word of one page that is shaped as a machine's name.

 The page is scanned once, from left to right, and each run of name characters is judged where it ends: no pattern is
 matched against the whole text, so a page of any length costs one pass.

 @param text - what one page holds

 @returns the words shaped as machine names, in the order the page shows them

 @example
 ```ts
 machineNamesInAPage({ text: "pants --no-pantsd run ... -- --prefix sample destroy sample-r1" }); // ['sample-r1']
 ```
 */
function machineNamesInAPage({ text, }: { readonly text: string; },): readonly string[] {
  /**
   The names the page shows.
   */
  const names: string[] = [];
  // The scan stands at the character it reads next, and each iteration reads one run of name characters and moves past
  // it: the loop's own binding keeps the position out of this function's root, where a `let` would reach every statement
  // after it.
  for (let index = 0; index < text.length;) {
    if (!A_MACHINE_NAME_CHARACTERS.has(text.charAt(index,),)) {
      index += 1;
      continue;
    }
    /**
     Where the run of name characters starts, which is where this iteration's word is read from.
     */
    const start = index;
    while ((index < text.length) && A_MACHINE_NAME_CHARACTERS.has(text.charAt(index,),))
      index += 1;
    /**
     The run of name characters itself.
     */
    const word = text.slice(start, index,);
    if (carriesAMachineCounter({ word, },))
      names.push(word,);
  }
  return names;
}

/**
 The pages that show a person a command line of a rented machine: this package's README, the guide to its code and its
 tests, the tool's own module doc, the gate's option text, and the gate's module doc.

 The brief names four of them, the README, the guide, the tool's docs and the gate's option text; the gate's module doc is
 read beside them because its example is the one a person running a gate copies first.
 */
const PAGES_A_PERSON_TYPES_FROM: readonly string[] = [
  'package/git-policy/cli/README.md',
  'package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md',
  'package/git-policy/cli/bin/native-rented-machine.ts',
  'package/git-policy/cli/bin/native-rented-gate-options.ts',
  'package/git-policy/cli/bin/native-rented-gate.ts',
];

/**
 The repository root this file stands in, four folders below the file itself.
 */
const REPOSITORY_ROOT = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 The column `mvm list` pads each name to, which is `NAME_COL_WIDTH` in `package/mvm/cli/src/cli.ts:275`.
 */
const LISTING_NAME_COLUMN_WIDTH = 24;

/**
 The state `mvm list` prints for a machine that is up: the backend's status lower-cased, as
 `package/mvm/cli/src/backend/ovh/destroy-and-list.ts:414` does it.
 */
const A_LISTED_STATE = 'active';

/**
 The size `mvm list` prints for the flavor this package's machines are made with, `c3-16-flex`: 8 vCPUs and 16 GiB.
 */
const A_LISTED_SIZE = '8 vCPUs, 16 GiB';

/**
 The place clause `mvm list` prints after the size, which is `  in <region>` for a backend whose machines stand in one
 region of several (`package/mvm/cli/src/cli.ts:292`).
 */
const A_LISTED_PLACE = '  in GRA9';

/**
 The provider's own line about the instance listing, copied from
 `doc/a-provider-500-on-a-rented-machines-push-is-reported-as-a-step-that-exited-1.md`,
 where a round typed the same push by hand and the real `mvm` printed it on standard error.

 Its producer is `OvhApiError`'s constructor (`package/mvm/cli/src/backend/ovh/api.ts:568`), whose text is
 `OVHcloud ${method} ${path} answered ${status}: ${message}`, and the prefix `mvm: ` is what `cli.ts` writes around a
 caught value (`package/mvm/cli/src/cli.ts:459`). The project identifier is masked by `mvm`, as the record says.
 */
const PROVIDER_500_LINE = 'mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error';

/**
 The answer a listing gives when the provider refused it: status 1, with the provider's line on standard error.
 */
const UNREADABLE_LISTING: StandInAnswer = {
  status: 1,
  stderr: `${PROVIDER_500_LINE}\n`,
};

/**
 A search path with no directory at all, so a program a case starts is never found: `execFile` answers `ENOENT`, which is
 the answer a command that never ran gives.
 */
const missingProgramSearchPath = '/nonexistent';

/**
 The program a case runs to ask one question of `makeTheMachineWhenNoneIsListed`: what it answered, and what it printed
 while answering.

 It hands the backend its own environment names, which is the record its caller resolved: the step is handed a backend and
 never reads one for itself (`bin/mvm-guest-backend.ts`, `guestBackend`).
 */
const makeTheMachineDriverProgram = `
const { guestBackend } = await import(new URL('./mvm-guest-backend.ts', process.env.RENTED_MODULE_URL))
const { makeTheMachineWhenNoneIsListed } = await import(process.env.RENTED_MODULE_URL)
const chosen = { name: process.env.CALL_NAME, logDir: process.env.LOG_DIR }
try {
  const made = await makeTheMachineWhenNoneIsListed({ chosen, backend: guestBackend() })
  process.stderr.write('made: ' + String(made) + String.fromCharCode(10))
} catch (error) {
  process.stderr.write('refusal ' + String(error.name) + ': ' + String(error.message) + String.fromCharCode(10))
  process.exitCode = 1
}
`;

/**
 The program a case runs to ask one question of `machineListing`, which prints the whole answer as JSON.

 It hands the backend its own environment names, for the reason the program above gives.
 */
const machineListingDriverProgram = `
const { guestBackend } = await import(new URL('./mvm-guest-backend.ts', process.env.LISTING_MODULE_URL))
const { machineListing } = await import(process.env.LISTING_MODULE_URL)
const listing = await machineListing({ chosen: { name: process.env.CALL_NAME, logDir: process.env.LOG_DIR }, backend: guestBackend() })
process.stdout.write(JSON.stringify(listing))
`;

/**
 The program a case runs to make one whole call of the rented-machine command, as `pants --no-pantsd run
 //package/git-policy/cli:native.rented.<action>` makes it.
 */
const rentedCallDriverProgram = `
const { main } = await import(process.env.RENTED_MODULE_URL)
try {
  process.exitCode = await main({
    argv: process.env.CALL_WORDS.split(' '),
    commitSource: { kind: 'push', reason: 'this fixture names its own commit source' },
  })
} catch (error) {
  process.stderr.write('refusal ' + String(error.name) + ': ' + String(error.message) + String.fromCharCode(10))
  process.exitCode = 1
}
`;

/**
 The module a case's child imports, taken from this file's own folder so a case never depends on the directory it started
 in.

 @returns the URL of the driver under test

 @example
 ```ts
 rentedMachineModuleUrl();
 ```
 */
function rentedMachineModuleUrl(): string {
  return `file://${join(import.meta.dirname, 'native-rented-machine.ts')}`;
}

/**
 The module a case's child imports to ask one listing a question, taken from this file's own folder.

 @returns the URL of the listing's own module

 @example
 ```ts
 listingModuleUrl();
 ```
 */
function listingModuleUrl(): string {
  return `file://${join(import.meta.dirname, 'native-rented-machine-listing.ts')}`;
}

/**
 What one listing answered, asked from a child so the stand-in `mvm` is first on that child's own `PATH`.

 @param scratch - the folder this case owns, which the call's log folder is made inside

 @param answers - one list of answers per verb the stand-in gives

 @param searchPath - what the child's `PATH` is, which the stand-in's own directory is on unless a case names another

 @returns the answer `machineListing` gave

 @example
 ```ts
 const listing = await listingAnswer({ scratch, answers: { list: [{ status: 1 }] } });
 ```
 */
async function listingAnswer({
  scratch,
  answers,
  searchPath,
}: {
  readonly scratch: string;
  readonly answers: Readonly<Record<string, readonly StandInAnswer[]>>;
  readonly searchPath?: string;
},): Promise<MachineListing> {
  await using standIn = await createMvmStandIn({ answers });
  /**
   What the child wrote, which is the answer as JSON.
   */
  const run = await runAStandInDriver({
    program: machineListingDriverProgram,
    standIn,
    variables: {
      LISTING_MODULE_URL: listingModuleUrl(),
      CALL_NAME: LISTED_MACHINE,
      LOG_DIR: scratch,
      ...(searchPath === undefined ? {} : { PATH: searchPath }),
    },
  });
  if (run.status !== 0)
    throw new Error(`the listing case's driver ended ${String(run.status,)}: ${run.stderr}`);
  return JSON.parse(run.stdout) as MachineListing;
}

/**
 What a listing that could not be read said about its own failure.

 A case that asserts on that sentence has to narrow the answer first, so this is the narrowing: an answer of another
 kind is a fixture that did not make the listing fail, and the case fails here rather than on a missing property.

 @param listing - the answer one listing gave

 @returns the last lines the failed listing wrote, or the sentence saying it wrote none and why

 @throws Error when the listing was read, which is no fixture this case made

 @example
 ```ts
 saidOfAnUnreadableListing({ listing });
 ```
 */
function saidOfAnUnreadableListing({ listing }: { readonly listing: MachineListing; }): string {
  if (listing.kind !== 'unreadable')
    throw new Error(`this case's listing answered ${listing.kind}, which is not a listing that failed`);
  return listing.said;
}

/**
 The verb of every call one stand-in `mvm` recorded, in the order the calls were made.

 @param path - the record's path

 @returns each call's verb, empty text for a call whose words name none of them

 @example
 ```ts
 expect(await recordedVerbs({ path: standIn.callsPath })).toEqual(['list']);
 ```
 */
async function recordedVerbs({ path }: { readonly path: string; }): Promise<readonly string[]> {
  return (await standInCalls({ path })).map(function verbOf(line: string): string {
    return (JSON.parse(line) as { readonly verb: string }).verb;
  });
}

/**
 The machine each recorded recipe step was given, in the order the steps ran.

 The recipe's own driver reads the machine from `--name` (`bin/mvm-guest-recipe-step.ts`), so the word after that flag is
 the machine a step ended, and a case about which machines a call reached reads no other word.

 @param calls - the entries one stand-in `node` recorded, one JSON array of words per step

 @returns each step's machine, empty text for a step that named none

 @example
 ```ts
expect(recipeStepNames({ calls: await standInCalls({ path: standIn.recipeCallsPath }) })).toEqual(['zh-r1']);
 ```
 */
function recipeStepNames({ calls, }: { readonly calls: readonly string[]; },): readonly string[] {
  return calls.map(function nameOf(line: string,): string {
    const words = JSON.parse(line,) as readonly string[];
    const at = words.indexOf('--name',);
    return (at === (-1)) ? '' : (words[at + 1] ?? '');
  },);
}

/**
 One row of `mvm list`, built the way `mvm list` builds a row.

 `package/mvm/cli/src/cli.ts:313` writes `${name.padEnd(NAME_COL_WIDTH)} ${state}${size}${region}`, which is the name
 padded to `LISTING_NAME_COLUMN_WIDTH` columns, a space, the state, the size as `  (N vCPUs, M GiB)` where the backend
 names one, and the place as `  in <region>` where the backend stands in more than one. The identifier a row carries
 where another row of the listing holds the same name is on no row here, because no fixture in this file lists one
 name twice.

 @param name - the machine whose name the row carries first

 @returns the row, without its newline

 @example
 ```ts
 listingRowOf({ name: 'zh-r1' }); // 'zh-r1                    active  (8 vCPUs, 16 GiB)  in GRA9'
 ```
 */
function listingRowOf({ name, provider }: { readonly name: string; readonly provider?: string; }): string {
  return `${name.padEnd(LISTING_NAME_COLUMN_WIDTH,)} ${A_LISTED_STATE}${provider === undefined ? '' : ` ${provider}`}  (${A_LISTED_SIZE})${A_LISTED_PLACE}`;
}

/**
 What `mvm list` prints for a listing of these rows: one row per machine, each ended by its newline.

 @param rows - the rows the listing holds, in the order the backend prints them

 @returns the listing's whole text

 @example
 ```ts
 listingOf({ rows: [listingRowOf({ name: 'zh-r1' })] }); // 'zh-r1                    active  (8 vCPUs, 16 GiB)  in GRA9\n'
 ```
 */
function listingOf({ rows }: { readonly rows: readonly string[]; }): string {
  return `${rows.join('\n',)}\n`;
}

/**
 The part of the ZFS guest recipe that builds the Rust installer commands and owns the pins.
 */
const zfsGuestRustToolsPath = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  'zfs',
  'request-to-openzfs-kernel-device',
  'e2e',
  'fixture.rust-tools-for-guest-builds.ts',
);

/**
 The two releases a case's preparation installs, read from this repository's own lock by every call.
 */
const FIXTURE_PINS = {
  rust: 'nightly-2026-11-30',
  nextest: '0.9.152',
  pnpm: {
    release: '12.23.0',
    tarballUrl:
      'https://github.com/pnpm/pnpm/releases/download/v12.23.0/pnpm-linux-x64.tar.gz',
    tarballSha256: 'b515e29f2ac1adc0fbe63173414a6682827baff24f17e7ad3476821bdef236ac',
  },
  node: {
    release: '26.13.1',
    tarballUrl: 'https://nodejs.org/dist/v26.13.1/node-v26.13.1-linux-x64.tar.gz',
    tarballSha256: '518674de2b621728a5e4486f5fb3b7d2900bb3cc4aa97969edaa463db99f9778',
  },
  lint: {
    release: '0.5.2-alpha.31',
    tarballUrl:
      'https://github.com/Aquaticats/Monochromatic/releases/download/monochromatic-lint-v0.5.2-alpha.31/monochromatic-lint-0.5.2-alpha.31-x86_64-unknown-linux-gnu.tar.gz',
    tarballSha256: '5aeb06f82056800ac23cd2d30c5172d23d33640923a1b8664b62bb2c1f845784',
  },
  pants: {
    release: '2.33.2',
    tarballUrl:
      'https://github.com/pantsbuild/pants/releases/download/release_2.33.2/pants.2.33.2-cp314-linux_x86_64',
    tarballSha256: '07621034273e2f61a1c532dd7d7124da32596a096ae3b794582bd87e3ceba112',
  },
} as const;

await describe({
  name: '',
  children: [
    //region The command line

    describe({
      name: rentedOptionsOf.name,
      children: [
        it({
          name: 'reads the action and the machine\'s name',
          fn: async () => {
            expect(rentedOptionsOf({ argv: ['check', 'zh-r1',], },),).toEqual({
              step: 'check',
              name: 'zh-r1',
              filterWords: [],
            },);
          },
        },),
        it({
          name: 'takes the backend word out wherever it stands',
          fn: async () => {
            expect(rentedOptionsOf({ argv: ['test', '--backend', 'ovh', 'zh-r1',], },),).toEqual({
              step: 'test',
              name: 'zh-r1',
              filterWords: [],
            },);
            expect(rentedOptionsOf({ argv: ['test', 'zh-r1', '--backend', 'ovh',], },),).toEqual({
              step: 'test',
              name: 'zh-r1',
              filterWords: [],
            },);
          },
        },),
        it({
          name: 'keeps every word after a test\'s name as a filter',
          fn: async () => {
            expect(rentedOptionsOf({ argv: ['test', 'zh-r1', 'worktree_clone', 'a b',], },),).toEqual({
              step: 'test',
              name: 'zh-r1',
              filterWords: [
                'worktree_clone',
                'a b',
              ],
            },);
          },
        },),
        it({
          name: 'keeps every word after a binary test\'s name as a filter',
          fn: async () => {
            expect(rentedOptionsOf({ argv: ['test-binary', 'zh-r1', 'worktree_removal', 'a b',], },),).toEqual({
              step: 'test-binary',
              name: 'zh-r1',
              filterWords: [
                'worktree_removal',
                'a b',
              ],
            },);
          },
        },),
        it({
          name: 'reads a word that only looks like the backend flag as a filter',
          fn: async () => {
            expect(rentedOptionsOf({ argv: ['test', 'zh-r1', '--setminus',], },),).toEqual({
              step: 'test',
              name: 'zh-r1',
              filterWords: ['--setminus',],
            },);
          },
        },),
        ...(['nonsense', '',]).map(function mapped(word,) {
          return it({
            name: `refuses '${word}' as an action`,
            fn: async () => {
              expect(function reads(): void {
                rentedOptionsOf({ argv: [word, 'zh-r1',], },);
              },).toThrow(RentedMachineError,);
            },
          },);
        },),
        it({
          name: 'refuses a call that names no machine',
          fn: async () => {
            /**
             The refusal this case reads, absent when the line was read.
             */
            let caught: unknown;
            try {
              rentedOptionsOf({ argv: ['check',], },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(RentedMachineError,);
            expect((caught as Error).message,).toContain('no machine named',);
            expect((caught as Error).message,).toContain('native:rented:check',);
          },
        },),
        it({
          name: 'refuses a word after an action that takes none',
          fn: async () => {
            /**
             The refusal this case reads, absent when the line was read.
             */
            let caught: unknown;
            try {
              rentedOptionsOf({ argv: ['clippy', 'zh-r1', 'stray',], },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(RentedMachineError,);
            expect((caught as Error).message,).toContain("takes no words after the machine's name",);
          },
        },),
        it({
          name: 'refuses a destroy that names its machine and then a word',
          fn: async () => {
            /**
             The refusal this case reads, absent when the line was read.
             */
            let caught: unknown;
            try {
              rentedOptionsOf({ argv: ['destroy', 'zh-r1', 'stray',], },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(RentedMachineError,);
            expect((caught as Error).message,).toContain("takes no words after the machine's name",);
          },
        },),
        it({
          name: 'names every step it runs, and nothing else',
          fn: async () => {
            expect(RENTED_STEPS,).toEqual([
              'check',
              'clippy',
              'test',
              'test-binary',
              'destroy',
            ],);
          },
        },),
      ],
    },),

    //endregion The command line

    //region Where the machine stands

    describe({
      name: deleteRequestOf.name,
      children: [
        it({
          name: 'spells the deletion with the machine\'s own backend words',
          fn: async () => {
            expect(deleteRequestOf({
              name: 'zh-r1',
              removeWords: [
                '--backend',
                'ovh',
              ],
            },),).toBe('mvm --backend ovh destroy zh-r1',);
          },
        },),
        it({
          name: 'leaves out no word the backend was named by',
          fn: async () => {
            expect(deleteRequestOf({
              name: 'zh-r1',
              removeWords: [
                '--backend',
                'libvirt',
              ],
            },),).toBe('mvm --backend libvirt destroy zh-r1',);
          },
        },),
      ],
    },),

    describe({
      name: announceTheMachineOnInterrupt.name,
      children: [
        it({
          name: 'takes its watch away when the call has ended',
          fn: async () => {
            /**
             The signal listeners this case counts, before and after the watch is asked for.
             */
            const before = process.listenerCount('SIGINT',);

            /**
             One scope that keeps the watch and ends it as the scope ends.
             */
            function withinTheWatch(): void {
              using _watch = announceTheMachineOnInterrupt({
                name: 'zh-r1',
                removeWords: [
                  '--backend',
                  'ovh',
                ],
              },);
              expect(process.listenerCount('SIGINT',),).toBe(before + 1,);
            }

            withinTheWatch();
            expect(process.listenerCount('SIGINT',),).toBe(before,);
          },
        },),
      ],
    },),

    //endregion Where the machine stands

    //region The worktree's snapshot

    describe({
      name: snapshotEntryNames.name,
      children: [
        it({
          name: 'names each entry below the worktree it sits in',
          fn: async () => {
            expect(snapshotEntryNames({
              root: '/work',
              entries: [
                {
                  from: '/work/package/git-policy/cli/Cargo.toml',
                  to: '/work/package/git-policy/cli/Cargo.toml',
                },
                {
                  from: '/work/package/zfs/request-to-openzfs-kernel-device/src',
                  to: '/work/package/zfs/request-to-openzfs-kernel-device/src',
                },
              ],
            },),).toEqual([
              'package/git-policy/cli/Cargo.toml',
              'package/zfs/request-to-openzfs-kernel-device/src',
            ],);
          },
        },),
        it({
          name: 'refuses an entry outside the worktree',
          fn: async () => {
            /**
             The refusal this case reads, absent when the names were made.
             */
            let caught: unknown;
            try {
              snapshotEntryNames({
                root: '/work',
                entries: [{
                  from: '/other/package/git-policy/cli/Cargo.toml',
                  to: '/work/package/git-policy/cli/Cargo.toml',
                },],
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(RentedMachineError,);
            expect((caught as Error).message,).toContain('is not inside the worktree',);
          },
        },),
      ],
    },),

    describe({
      name: repositoryRootEntries.name,
      children: [
        it({
          name: 'copies the settings file the crate\'s configuration controls read, the root clippy.toml and rustfmt.toml, and the planning data the placement control reads',
          fn: async () => {
            /**
             The root the entries are named below, which is this worktree.
             */
            const root = join(
              import.meta.dirname,
              '..',
              '..',
              '..',
              '..',
            );
            /**
             The names the entries give, which the archive is written from.
             */
            const names = snapshotEntryNames({
              root,
              entries: await repositoryRootEntries({ root, },),
            },);
            expect(names,).toEqual([
              'clippy.toml',
              'doc/planning/cli-git-source-layout-groups.json',
              'rustfmt.toml',
              'monochromatic-git-policy-cli.config.jsonc',
            ],);
          },
        },),
      ],
    },),

    describe({
      name: snapshotTarWordsOf.name,
      children: [
        it({
          name: 'reads the names out of the worktree itself, which keeps every modification time',
          fn: async () => {
            expect(snapshotTarWordsOf({
              archivePath: '/logs/subject.tar.gz',
              listPath: '/logs/snapshot-files.txt',
              root: '/work',
            },),).toEqual([
              '--create',
              '--gzip',
              '--file',
              '/logs/subject.tar.gz',
              '--directory',
              '/work',
              '--files-from',
              '/logs/snapshot-files.txt',
            ],);
          },
        },),
      ],
    },),

    //endregion The worktree's snapshot

    //region The preparation

    describe({
      name: prepareScriptOf.name,
      children: [
        it({
          name: 'names the SSH programs a real SSH question needs',
          fn: async () => {
            // A throwaway `sshd` is what the terminal controls ask a real SSH question of, and its own release comes
            // from the packages below; a machine without it fails those controls, naming the program.
            expect(RENTED_MACHINE_PACKAGES,).toContain('openssh-client',);
            expect(RENTED_MACHINE_PACKAGES,).toContain('openssh-server',);
          },
        },),
        it({
          name: 'asks for every package the crate\'s build and its controls need',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(`for package in ${RENTED_MACHINE_PACKAGES.join(' ',)}; do`,);
            expect(script,).toContain('dpkg-query --list "$package"',);
            expect(script,).toContain("grep --quiet '^ii'",);
          },
        },),
        it({
          name: 'installs the toolchain and the runner this repository pins',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(`rustup toolchain install ${FIXTURE_PINS.rust} --profile minimal --component clippy`,);
            expect(script,).toContain(`rustup default ${FIXTURE_PINS.rust}`,);
            expect(script,).toContain(`${NEXTEST_DOWNLOAD_URL}/${FIXTURE_PINS.nextest}/linux`,);
          },
        },),
        it({
          name: 'installs the formatter the source-move suites format the files a move wrote with',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain('--component rustfmt',);
          },
        },),
        it({
          name: 'checks the install program against the digest the recipe checks it against',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(`printf '%s  %s\\n' ${RUSTUP_INIT_SHA256} /root/rustup-init | sha256sum --check --strict -`,);
            expect(script,).toContain(RUSTUP_INIT_URL,);
          },
        },),
        it({
          name: 'builds the Git release the crate\'s fixtures need, checked against its published digest',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(RENTED_GIT_TARBALL_URL,);
            expect(RENTED_GIT_TARBALL_URL.endsWith(`${RENTED_GIT_RELEASE}.tar.xz`,),).toBe(true,);
            expect(script,).toContain(`printf '%s  %s\\n' ${RENTED_GIT_TARBALL_SHA256} /root/git.tar.xz | sha256sum --check --strict -`,);
            expect(script,).toContain(`prefix=${RENTED_GIT_PREFIX}`,);
            expect(script,).toContain('NO_GETTEXT=1',);
            expect(script,).toContain(`export PATH=${RENTED_GIT_PREFIX}/bin:$PATH`,);
          },
        },),
        it({
          name: 'gives /usr/bin/git the built release as one file, so the executable a command runs is the path the fixtures name',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(`if test -L /usr/bin/git || ! test /usr/bin/git -ef ${RENTED_GIT_PREFIX}/bin/git; then`,);
            expect(script,).toContain(`  ln --force ${RENTED_GIT_PREFIX}/bin/git /usr/bin/git`,);
            // A link would leave `/proc/<pid>/exe` naming the release under `/opt`, which is not the path a fixture
            // compares the running Git with; the hard link makes the two one file.
            expect(script,).not.toContain(`ln --force --symbolic ${RENTED_GIT_PREFIX}/bin/git /usr/bin/git`,);
          },
        },),
        it({
          name: 'installs the git-lfs release the gate image carries, checked against the digest its own release publishes',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(RENTED_GIT_LFS_TARBALL_URL,);
            expect(RENTED_GIT_LFS_TARBALL_URL.endsWith(`v${RENTED_GIT_LFS_RELEASE}/git-lfs-linux-amd64-v${RENTED_GIT_LFS_RELEASE}.tar.gz`,),).toBe(true,);
            expect(script,).toContain(`printf '%s  %s\\n' ${RENTED_GIT_LFS_TARBALL_SHA256} /root/git-lfs.tar.gz | sha256sum --check --strict -`,);
            expect(script,).toContain(`if test ! -x ${RENTED_GIT_LFS_PREFIX}/git-lfs; then`,);
            expect(script,).toContain(`install --mode=0755 /root/git-lfs-${RENTED_GIT_LFS_RELEASE}/git-lfs ${RENTED_GIT_LFS_PREFIX}/git-lfs`,);
            expect(script,).toContain(`ln --force --symbolic ${RENTED_GIT_LFS_PREFIX}/git-lfs /usr/bin/git-lfs`,);
            expect(script,).toContain('git-lfs --version',);
          },
        },),
        it({
          name: 'installs the locked Pants release, checked against its digest, and links it where a task and a fixture find it',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(FIXTURE_PINS.pants.tarballUrl,);
            expect(script,).toContain(`printf '%s  %s\\n' ${FIXTURE_PINS.pants.tarballSha256} /root/pants | sha256sum --check --strict -`,);
            expect(script,).toContain(`if test ! -x ${RENTED_PANTS_PREFIX}/pants; then`,);
            expect(script,).toContain(`ln --force --symbolic ${RENTED_PANTS_PREFIX}/pants /usr/local/bin/pants`,);
            expect(script,).toContain('cd /root/pants-version-check',);
            expect(script,).toContain(': > /root/pants-version-check/pants.toml',);
            expect(script,).toContain('pants --version',);
            expect(script,).toContain(RENTED_LAUNCHER_PATH,);
          },
        },),
        it({
          name: 'installs the manual pages of the Git release it builds and restores the man-db program the minimised image diverts',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(RENTED_GIT_MANPAGES_TARBALL_URL,);
            expect(RENTED_GIT_MANPAGES_TARBALL_URL.endsWith(`git-manpages-${RENTED_GIT_RELEASE}.tar.xz`,),).toBe(true,);
            expect(script,).toContain(`printf '%s  %s\\n' ${RENTED_GIT_MANPAGES_TARBALL_SHA256} /root/git-manpages.tar.xz | sha256sum --check --strict -`,);
            expect(script,).toContain(`tar --extract --xz --file /root/git-manpages.tar.xz --directory ${RENTED_GIT_MANPAGES_DIRECTORY}`,);
            expect(script,).toContain('if test -f /usr/bin/man.REAL; then',);
            expect(script,).toContain('dpkg-divert --quiet --remove --rename /usr/bin/man',);
            expect(script,).toContain('mandb --quiet',);
          },
        },),
        it({
          name: 'installs the pnpm release this repository\'s lock names, checked against the digest that lock records',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(FIXTURE_PINS.pnpm.tarballUrl,);
            expect(script,).toContain(`printf '%s  %s\\n' ${FIXTURE_PINS.pnpm.tarballSha256} /root/pnpm.tar.gz | sha256sum --check --strict -`,);
            expect(script,).toContain(`if test ! -x ${RENTED_PNPM_PREFIX}/pnpm; then`,);
            expect(script,).toContain(`ln --force --symbolic ${RENTED_PNPM_PREFIX}/pnpm /usr/local/bin/pnpm`,);
            expect(script,).toContain('pnpm --version',);
          },
        },),
        it({
          name: 'builds the SSH release the terminal controls outgrow, into a prefix of its own, checked against its published digest',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(RENTED_OPENSSH_TARBALL_URL,);
            expect(RENTED_OPENSSH_TARBALL_URL.endsWith(`${RENTED_OPENSSH_RELEASE}.tar.gz`,),).toBe(true,);
            expect(script,).toContain(`printf '%s  %s\\n' ${RENTED_OPENSSH_TARBALL_SHA256} /root/openssh.tar.gz | sha256sum --check --strict -`,);
            expect(script,).toContain(`if test ! -x ${RENTED_OPENSSH_PREFIX}/sbin/sshd; then`,);
            expect(script,).toContain(`prefix=${RENTED_OPENSSH_PREFIX}`,);
            // The privilege separation directory is inside the prefix, so the install writes nothing of the machine's own.
            expect(script,).toContain(`--with-privsep-path=${RENTED_OPENSSH_PRIVSEP_PATH}`,);
            expect(RENTED_OPENSSH_PRIVSEP_PATH.startsWith(`${RENTED_OPENSSH_PREFIX}/`,),).toBe(true,);
            // The release's own target without `host-key` and `check-config`: the controls make their own host key.
            expect(script,).toContain('make install-nokeys',);
          },
        },),
        it({
          name: 'never writes the machine\'s own sshd, its configuration, its host keys or its unit',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            /**
             The script's lines that name the path the machine's own SSH starts for every connection.
             */
            const linesNamingIt = script.split('\n',)
              .filter(function namesThePath(line: string,): boolean {
                return line.includes('/usr/sbin/sshd',);
              },);
            // The one line that names it only prints its version: a link or a copy over it is what left two machines
            // answering no SSH, because `ssh.socket` starts that path for every connection rather than keeping a
            // listener of its own.
            expect(linesNamingIt,).toEqual(['/usr/sbin/sshd -V',],);
            expect(script,).not.toContain('/etc/ssh',);
            expect(script,).not.toContain('ssh-keygen',);
            expect(script,).not.toContain('ssh.socket',);
            expect(script,).not.toContain('ssh.service',);
          },
        },),
        it({
          name: 'writes every deletion and every folder it makes as a literal path',
          fn: async () => {
            /**
             The script's lines that delete or make something.
             */
            const lines = prepareScriptOf({ pins: FIXTURE_PINS, },)
              .split('\n',)
              .filter(function deletesOrMakes(line: string,): boolean {
                return line.startsWith('rm ',) || line.startsWith('mkdir ',);
              },);
            expect(lines.length,).toBeGreaterThan(0,);
            for (const line of lines)
              expect(line,).not.toContain('$',);
          },
        },),
        it({
          name: 'gives the crate a btrfs fixture root and the user namespace its controls ask for',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain('grep --quiet --word-regexp btrfs /proc/filesystems',);
            expect(script,).toContain(`if ! mountpoint --quiet ${RENTED_BTRFS_ROOT}; then`,);
            expect(script,).toContain(`truncate --size=${RENTED_BTRFS_IMAGE_SIZE} ${RENTED_BTRFS_IMAGE}`,);
            expect(script,).toContain(`mkfs.btrfs --quiet ${RENTED_BTRFS_IMAGE}`,);
            expect(script,).toContain(`mount --options=loop,user_subvol_rm_allowed ${RENTED_BTRFS_IMAGE} ${RENTED_BTRFS_ROOT}`,);
            expect(script,).toContain(RENTED_MACHINE_PACKAGES.includes('btrfs-progs',),);
            expect(script,).toContain('sysctl --quiet --write kernel.apparmor_restrict_unprivileged_userns=0',);
            expect(script,).toContain('ln --force --symbolic /bin/bash /bin/sh',);
          },
        },),
        it({
          name: 'builds btrfs for a running kernel without it from kernel.org source for that release and checks its digest',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain('KERNEL_RELEASE=$(uname -r)',);
            expect(script,).toContain(`BTRFS_MODULE_DIR=${RENTED_BTRFS_MODULES_ROOT}/$KERNEL_RELEASE`,);
            expect(script,).toContain(`${RENTED_KERNEL_SOURCE_SITE}/v$KERNEL_SERIES.x/linux-$KERNEL_RELEASE.tar.xz`,);
            expect(script,).toContain(`${RENTED_KERNEL_SOURCE_SITE}/v$KERNEL_SERIES.x/sha256sums.asc`,);
            expect(script,).toContain(String.raw`printf '%s  %s\n' "$KERNEL_SHA256" /root/linux-btrfs.tar.xz | sha256sum --check --strict -`,);
            expect(script,).toContain('scripts/config --module BTRFS_FS',);
            expect(script,).toContain('scripts/config --enable BTRFS_FS_POSIX_ACL',);
            expect(script,).toContain('make --jobs="$(nproc)" KBUILD_MODPOST_WARN=1 M=fs/btrfs modules',);
            expect(script,).toContain('make --jobs="$(nproc)" KBUILD_MODPOST_WARN=1 M=crypto modules',);
            expect(script,).toContain('CONFIG_MODVERSIONS=y',);
            expect(script,).toContain('CONFIG_MODULE_SIG_FORCE=y',);
            expect(script,).toContain('insmod $BTRFS_MODULE_DIR/btrfs.ko',);
            expect(script,).toContain('blkcg_punt_bio_submit',);
            // No release is written as a fixed number: the kernel answers `uname -r`.
            expect(script,).not.toContain('6.18.64',);
            expect(script,).not.toContain('linux-6.',);
            expect(script,).not.toContain('plain directory',);
          },
        },),
        it({
          name: 'loads the btrfs module a kernel ships before it looks for source to build one from',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            /**
             Where the kernel's own module is loaded.
             */
            const loadsItsOwn = script.indexOf('modprobe btrfs',);
            expect(script,).toContain('test -d /lib/modules/$(uname -r)/kernel/fs/btrfs',);
            expect(loadsItsOwn,).toBeGreaterThan(-1,);
            expect(loadsItsOwn,).toBeLessThan(script.indexOf('building btrfs modules for kernel',),);
          },
        },),
        it({
          name: 'names the kernel build packages the btrfs module build needs',
          fn: async () => {
            for (const packageName of ['bc', 'bison', 'flex', 'kmod', 'libelf-dev', 'python3',])
              expect(RENTED_MACHINE_PACKAGES,).toContain(packageName,);
          },
        },),
        it({
          name: 'stops nonzero and names the release and source when a kernel has no btrfs source it can build from',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain('kernel.org has no source tarball linux-$KERNEL_RELEASE.tar.xz',);
            expect(script,).toContain('still answers no btrfs after loading the modules in $BTRFS_MODULE_DIR',);
            expect(script,).toContain('the btrfs tests did not run; run them on a machine whose kernel has btrfs',);
          },
        },),
        it({
          name: 'does the whole preparation only where it is missing',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(`if test ! -x ${RENTED_ACCOUNT_HOME}/.cargo/bin/rustup; then`,);
            expect(script,).toContain(`if test ! -x ${RENTED_ACCOUNT_HOME}/.cargo/bin/cargo-nextest; then`,);
            expect(script,).toContain(`--directory ${RENTED_ACCOUNT_HOME}/.cargo/bin`,);
            expect(script,).toContain('if test "$missing_packages" != \'\'; then',);
          },
        },),
        it({
          name: 'hands the whole home of the account over after the last program root started there',
          fn: async () => {
            /**
             The preparation's lines, in the order the machine runs them.
             */
            const lines = prepareScriptOf({ pins: FIXTURE_PINS, },).split('\n',);
            /**
             Where the home is handed over. The line names the home itself, so a folder a program makes by merely
             starting is the account's too.
             */
            const handsOver = lines.indexOf(
              `chown --recursive ${RENTED_MACHINE_ACCOUNT}:${RENTED_MACHINE_ACCOUNT} ${RENTED_ACCOUNT_HOME}`,
            );
            expect(handsOver,).toBeGreaterThan(-1,);
            for (const started of ['pants --version', 'rustup default',])
              expect(lines.findLastIndex((line,) => line.trim().startsWith(started,)),).toBeLessThan(handsOver,);
            for (const started of ['pants --version', 'rustup default',])
              expect(lines.findLastIndex((line,) => line.trim().startsWith(started,)),).toBeGreaterThan(-1,);
          },
        },),
      ],
    },),

    describe({
      name: 'the rustup release this preparation installs',
      children: [
        it({
          name: 'is the release the ZFS guest recipe downloads',
          fn: async () => {
            /**
             The recipe's own text.
             */
            const recipe = await readFile(
              zfsGuestRustToolsPath,
              'utf8',
            );
            expect(recipe,).toContain(`const RUSTUP_VERSION = '${RUSTUP_INIT_RELEASE}';`,);
            expect(recipe,).toContain(`const RUSTUP_INIT_SHA256 = '${RUSTUP_INIT_SHA256}';`,);
            expect(recipe,).toContain(`\`https://static.rust-lang.org/rustup/archive/\${RUSTUP_VERSION}/x86_64-unknown-linux-gnu/rustup-init\``,);
          },
        },),
      ],
    },),

    //endregion The preparation

    //region What a call keeps

    describe({
      name: 'a call\'s own bounds and folders',
      children: [
        it({
          name: 'keeps the crate\'s build folder beside the tree it replaces',
          fn: async () => {
            expect(RENTED_REPOSITORY_DIR,).not.toBe(RENTED_MEMORY_SAMPLES_FILE,);
            expect(RENTED_REPOSITORY_DIR,).toContain('/repository',);
            expect(RENTED_MEMORY_SAMPLES_FILE,).toContain('/meminfo-used-mib',);
          },
        },),
        it({
          name: 'gives one action the bound this crate\'s guest build is given',
          fn: async () => {
            expect(ACTION_TIMEOUT_MS,).toBe(2_400_000,);
          },
        },),
      ],
    },),

    //endregion What a call keeps

    //region A call reads its backend before anything else

    describe({
      name: main.name,
      children: [
        it({
          name: 'refuses a backend it cannot drive before anything reaches a provider',
          fn: async () => {
            /**
             The refusal this case reads, absent when the call went on.
             */
            let caught: unknown;
            try {
              await main({ argv: ['destroy', '--backend', 'nonsense', 'zh-r1',], },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain("unknown backend 'nonsense'",);
          },
        },),
      ],
    },),

    //endregion A call reads its backend before anything else

    //region A listing that failed is not a listing that names no machine

    describe({
      name: machineListing.name,
      children: [
        it({
          name: 'answers listed when the listing names the machine, and makes nothing',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'rented-listing-listed-', });
            await using standIn = await createMvmStandIn({
              answers: { list: [{ status: 0, stdout: listingOf({ rows: [listingRowOf({ name: LISTED_MACHINE, }),], }), }], },
            });
            /**
             What the case read of one call's answer.
             */
            const run = await runAStandInDriver({
              program: makeTheMachineDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_NAME: LISTED_MACHINE,
                LOG_DIR: scratch.path,
              },
            });
            expect(run.status).toBe(0);
            expect(run.stderr).toContain(`'${LISTED_MACHINE}' is listed already on the ovh backend, so this call uses it`);
            // The recipe's own `create` is what makes a machine, and the record of its words is where a case reads
            // whether a call tried to make one.
            expect(await standInCalls({ path: standIn.recipeCallsPath })).toEqual([]);
            expect(await recordedVerbs({ path: standIn.callsPath })).toEqual(['list']);
          },
        }),
        it({
          name: 'answers not-listed when the listing was read and names no machine of the prefix, and makes one',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'rented-listing-absent-', });
            // A listing asked by the round's prefix holds only that round's machines, so the state this case means is a
            // listing the prefix answers with nothing at all. A listing that holds another machine of the prefix is the
            // refusal the region "The machines of one round's prefix" holds.
            await using standIn = await createMvmStandIn({
              answers: { list: [{ status: 0, stdout: '', }], },
            });
            /**
             What the case read of one call's answer.
             */
            const run = await runAStandInDriver({
              program: makeTheMachineDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_NAME: LISTED_MACHINE,
                LOG_DIR: scratch.path,
              },
            });
            expect(run.status).toBe(0);
            expect(run.stderr).toContain(`making '${LISTED_MACHINE}' on the ovh backend`);
            expect(run.stderr).toContain('made: true');
            /**
             The words the recipe's step was started with, one recorded entry per step.
             */
            const created = await standInCalls({ path: standIn.recipeCallsPath });
            expect(created).toHaveLength(1);
            expect(created[0]).toContain(`"${LISTED_MACHINE}"`);
            expect(await recordedVerbs({ path: standIn.callsPath })).toEqual(['list']);
          },
        }),
        it({
          name: 'asks Beam for the size the build needs when the call names none',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'rented-size-', });
            await using standIn = await createMvmStandIn({
              answers: { list: [{ status: 0, stdout: '', }], },
            });
            /**
             What the case read of one call's answer.
             */
            const run = await runAStandInDriver({
              program: makeTheMachineDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_NAME: LISTED_MACHINE,
                LOG_DIR: scratch.path,
                MVM_BACKEND: GUEST_BACKENDS.beam.kind,
              },
            });
            expect(run.status).toBe(0);
            /**
             The words the recipe's step was started with, one recorded entry per step.
             */
            const created = await standInCalls({ path: standIn.recipeCallsPath });
            expect(created).toHaveLength(1);
            for (const word of gateMachineSizeWords({ backend: GUEST_BACKENDS.beam, }))
              expect(created[0]).toContain(`"${word}"`);
          },
        }),
        it({
          name: 'refuses and names what the provider said when the listing could not be read, and creates nothing',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'rented-listing-unreadable-', });
            await using standIn = await createMvmStandIn({
              answers: { list: [UNREADABLE_LISTING] },
            });
            /**
             What the case read of one call's answer.
             */
            const run = await runAStandInDriver({
              program: makeTheMachineDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_NAME: LISTED_MACHINE,
                LOG_DIR: scratch.path,
              },
            });
            expect(run.status).toBe(1);
            expect(run.stderr).toContain(`could not read whether '${LISTED_MACHINE}' stands`);
            expect(run.stderr).toContain('could not read whether');
            expect(run.stderr,).toContain(`mvm --backend ovh list --prefix ${THE_ROUNDS_PREFIX} failed and said`,);
            // The provider's line is the reason a person needs, and it is the line the real `mvm` writes.
            expect(run.stderr).toContain(PROVIDER_500_LINE);
            // Nothing was made: the recipe's own `create` was never started.
            expect(await standInCalls({ path: standIn.recipeCallsPath })).toEqual([]);
            expect(await recordedVerbs({ path: standIn.callsPath })).toEqual(['list']);
          },
        }),
        it({
          name: 'says a listing that exited writing nothing exited writing nothing, and still creates nothing',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'rented-listing-silent-', });
            /**
             What the listing answered, read from a child so the stand-in is first on that child's own `PATH`.
             */
            const listing = await listingAnswer({
              scratch: scratch.path,
              answers: { list: [{ status: 1 }] },
            });
            expect(listing.kind).toBe('unreadable');
            expect(saidOfAnUnreadableListing({ listing })).toBe('it exited 1 and wrote nothing');
          },
        }),
        it({
          name: 'quotes what a failed listing wrote on standard output when it wrote nothing on standard error',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'rented-listing-stdout-', });
            /**
             What the listing answered, read from a child so the stand-in is first on that child's own `PATH`.
             */
            const listing = await listingAnswer({
              scratch: scratch.path,
              answers: { list: [{ status: 4, stdout: `${ANOTHER_MACHINE}   active\n` }] },
            });
            expect(listing.kind).toBe('unreadable');
            expect(saidOfAnUnreadableListing({ listing })).toContain(ANOTHER_MACHINE);
          },
        }),
        it({
          name: 'says a listing that never ran never ran, rather than reading it as no machine',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'rented-listing-missing-', });
            /**
             What the listing answered where no `mvm` can be found at all.
             */
            const listing = await listingAnswer({
              scratch: scratch.path,
              answers: {},
              searchPath: missingProgramSearchPath,
            });
            expect(listing.kind).toBe('unreadable');
            expect(saidOfAnUnreadableListing({ listing })).toContain('it never ran');
          },
        }),
        it({
          name: 'ends the whole call, and names the provider, when the listing the call asks first could not be read',
          fn: async () => {
            await using standIn = await createMvmStandIn({
              answers: { list: [UNREADABLE_LISTING] },
            });
            /**
             What the case read of one whole call.
             */
            const run = await runAStandInDriver({
              program: rentedCallDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_WORDS: `check --backend ovh ${LISTED_MACHINE}`,
              },
            });
            expect(run.status).toBe(1);
            expect(run.stderr).toContain('RentedMachineError');
            expect(run.stderr).toContain(PROVIDER_500_LINE);
            expect(await standInCalls({ path: standIn.recipeCallsPath })).toEqual([]);
            // The call ends at the listing, so nothing reaches the machine: no push, no script, no action.
            expect(await recordedVerbs({ path: standIn.callsPath })).toEqual(['list']);
          },
        }),
      ],
    }),
    //endregion A listing that failed is not a listing that names no machine

    //region The machines of one round's prefix

    describe({
      name: 'the machines of one round\'s prefix',
      children: [
        it({
          name: 'ends every machine of the round\'s prefix, one recipe step per name, and reads the listing again',
          fn: async () => {
            await using standIn = await createMvmStandIn({
              answers: {
                list: [
                  {
                    status: 0,
                    stdout: listingOf({
                      rows: [
                        listingRowOf({ name: LISTED_MACHINE, }),
                        listingRowOf({ name: ANOTHER_MACHINE, }),
                      ],
                    }),
                  },
                  { status: 0, stdout: '', },
                ],
              },
            });
            /**
             What the case read of one whole destroy call.
             */
            const run = await runAStandInDriver({
              program: rentedCallDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_WORDS: `destroy --backend ovh ${LISTED_MACHINE}`,
              },
            });
            expect(run.status).toBe(0,);
            /**
             The words the recipe's own destroy step was started with, one recorded entry per machine.
             */
            const destroyed = await standInCalls({ path: standIn.recipeCallsPath, });
            expect(destroyed,).toHaveLength(2,);
            expect(destroyed[0],).toContain('"destroy"',);
            expect(destroyed[0],).toContain(`"${LISTED_MACHINE}"`,);
            expect(destroyed[1],).toContain('"destroy"',);
            expect(destroyed[1],).toContain(`"${ANOTHER_MACHINE}"`,);
            // The listing is read before the destroys and again after them, so a name that survived one is seen.
            expect(await recordedVerbs({ path: standIn.callsPath, }),).toEqual(['list', 'list',],);
            expect(run.stderr,).toContain(`nothing of the prefix '${THE_ROUNDS_PREFIX}' is left standing`,);
          },
        }),
        it({
          name: 'ends exactly the machines of the round\'s prefix when the listing also holds rows of other rounds and other shapes',
          fn: async () => {
            await using standIn = await createMvmStandIn({
              answers: {
                list: [
                  {
                    status: 0,
                    stdout: listingOf({
                      rows: [
                        listingRowOf({ name: LISTED_MACHINE, }),
                        ...ROWS_UNDER_OTHER_PREFIXES_AND_SHAPES,
                        listingRowOf({ name: ANOTHER_MACHINE, }),
                      ],
                    }),
                  },
                  { status: 0, stdout: '', },
                ],
              },
            });
            /**
             What the case read of one whole destroy call whose listing holds rows of other rounds beside this one's.
             */
            const run = await runAStandInDriver({
              program: rentedCallDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_WORDS: `destroy --backend ovh ${LISTED_MACHINE}`,
              },
            });
            expect(run.status,).toBe(0,);
            // The stand-in `mvm` answers this `list` with the rows above whatever `--prefix` word it was given, so exactly
            // two names survive only if the tool's own cut of the listing dropped every other row.
            expect(recipeStepNames({ calls: await standInCalls({ path: standIn.recipeCallsPath, }), }),).toEqual([
              LISTED_MACHINE,
              ANOTHER_MACHINE,
            ],);
            expect(await recordedVerbs({ path: standIn.callsPath, }),).toEqual(['list', 'list',],);
          },
        }),
        it({
          name: 'ends every other machine of the prefix when the listing names none of the call\'s own name',
          fn: async () => {
            await using standIn = await createMvmStandIn({
              answers: {
                list: [
                  {
                    status: 0,
                    stdout: listingOf({
                      rows: [
                        listingRowOf({ name: ANOTHER_MACHINE, }),
                        listingRowOf({ name: A_THIRD_MACHINE, }),
                      ],
                    }),
                  },
                  { status: 0, stdout: '', },
                ],
              },
            });
            /**
             What the case read of one whole destroy call whose own machine the listing does not name.
             */
            const run = await runAStandInDriver({
              program: rentedCallDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_WORDS: `destroy --backend ovh ${LISTED_MACHINE}`,
              },
            });
            expect(run.status,).toBe(0,);
            // The call's own name is not listed, so no destroy names it, and the two names that are listed are ended.
            expect(recipeStepNames({ calls: await standInCalls({ path: standIn.recipeCallsPath, }), }),).toEqual([
              ANOTHER_MACHINE,
              A_THIRD_MACHINE,
            ],);
            expect(run.stderr,).toContain(`nothing of the prefix '${THE_ROUNDS_PREFIX}' is left standing on the ovh backend: 2 ended`,);
            expect(run.stderr,).not.toContain(`ending '${LISTED_MACHINE}'`,);
          },
        }),
        it({
          name: 'names the machine that still stands, and the command that ends it, when the second name\'s destroy step failed',
          fn: async () => {
            await using standIn = await createMvmStandIn({
              answers: {
                list: [
                  {
                    status: 0,
                    stdout: listingOf({
                      rows: [
                        listingRowOf({ name: LISTED_MACHINE, }),
                        listingRowOf({ name: ANOTHER_MACHINE, }),
                      ],
                    }),
                  },
                  { status: 0, stdout: listingOf({ rows: [listingRowOf({ name: ANOTHER_MACHINE, }),], }), },
                ],
              },
              recipeFailures: { [`destroy ${ANOTHER_MACHINE}`]: 1, },
            });
            /**
             What the case read of one whole destroy call.
             */
            const run = await runAStandInDriver({
              program: rentedCallDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_WORDS: `destroy --backend ovh ${LISTED_MACHINE}`,
              },
            });
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(`the round's prefix '${THE_ROUNDS_PREFIX}'`,);
            expect(run.stderr,).toContain('still holds 1 machine after 1 ended',);
            // The survivor's own command, and never the machine the call was given: a destroy of that name ends nothing
            // the listing still holds, so the person running it would leave the survivor billing.
            expect(run.stderr,).toContain(`end it with: mvm --backend ovh destroy ${ANOTHER_MACHINE}`,);
            expect(run.stderr,).not.toContain(`destroy ${LISTED_MACHINE}`,);
            // The last line a person reads may claim nothing of the prefix is left only after a second listing that
            // named none. This call's second listing named one, so that claim is nowhere in the call's output.
            expect(run.stderr,).not.toContain(`nothing of the prefix '${THE_ROUNDS_PREFIX}' is left standing`,);
          },
        }),
        it({
          name: 'names both machines that still stand, each with its own command, when two survive their destroys',
          fn: async () => {
            await using standIn = await createMvmStandIn({
              answers: {
                list: [
                  {
                    status: 0,
                    stdout: listingOf({
                      rows: [
                        listingRowOf({ name: LISTED_MACHINE, }),
                        listingRowOf({ name: ANOTHER_MACHINE, }),
                      ],
                    }),
                  },
                  {
                    status: 0,
                    stdout: listingOf({
                      rows: [
                        listingRowOf({ name: LISTED_MACHINE, }),
                        listingRowOf({ name: ANOTHER_MACHINE, }),
                      ],
                    }),
                  },
                ],
              },
              // Both destroy steps fail, so the line a person reads has to name two machines and give each its own
              // command: `mvm destroy` ends one name and reaches no other.
              recipeFailures: {
                [`destroy ${LISTED_MACHINE}`]: 1,
                [`destroy ${ANOTHER_MACHINE}`]: 1,
              },
            });
            /**
             What the case read of one whole destroy call that ended neither of two machines.
             */
            const run = await runAStandInDriver({
              program: rentedCallDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_WORDS: `destroy --backend ovh ${LISTED_MACHINE}`,
              },
            });
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('still holds 2 machines after 0 ended',);
            expect(run.stderr,).toContain(
              `end them with: mvm --backend ovh destroy ${LISTED_MACHINE}, mvm --backend ovh destroy ${ANOTHER_MACHINE}`,
            );
          },
        }),
        it({
          name: 'goes on to the names after a destroy step that failed, and ends nonzero naming the machine that failed',
          fn: async () => {
            await using standIn = await createMvmStandIn({
              answers: {
                list: [
                  {
                    status: 0,
                    stdout: listingOf({
                      rows: [
                        listingRowOf({ name: LISTED_MACHINE, }),
                        listingRowOf({ name: ANOTHER_MACHINE, }),
                      ],
                    }),
                  },
                  { status: 0, stdout: '', },
                ],
              },
              // The first name's own destroy step fails, which is the state a person meets when the provider refuses one
              // removal: the stand-in `node` answers the recipe's step with this status and the second step still runs.
              recipeFailures: { [`destroy ${LISTED_MACHINE}`]: 1, },
            });
            /**
             What the case read of one whole destroy call whose first destroy step failed.
             */
            const run = await runAStandInDriver({
              program: rentedCallDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_WORDS: `destroy --backend ovh ${LISTED_MACHINE}`,
              },
            });
            expect(run.status,).toBe(1,);
            // Both steps ran, so the name after the one that failed was not left standing by a stop.
            expect(recipeStepNames({ calls: await standInCalls({ path: standIn.recipeCallsPath, }), }),).toEqual([
              LISTED_MACHINE,
              ANOTHER_MACHINE,
            ],);
            expect(run.stderr,).toContain(
              `ending '${LISTED_MACHINE}' on the ovh backend failed and said: the guest recipe's destroy step exited 1`,
            );
            // The failure line gives no command of its own: the listing read after the steps says which machines stand and
            // prints the one line a round acts on, so a machine the listing no longer names is never given an end command.
            expect(run.stderr,).toContain(
              'the listing it reads after them says which machines of the prefix stand and the command that ends each',
            );
            expect(run.stderr,).not.toContain(`end it with: mvm --backend ovh destroy ${LISTED_MACHINE}`,);
            // The listing read again named none, so the last line says the machine whose step failed is gone.
            expect(run.stderr,).toContain(`nothing of the prefix '${THE_ROUNDS_PREFIX}' is left standing`,);
          },
        }),
        it({
          name: 'says a machine whose step failed is gone, and no reason to run the call again, when the listing reads none after it',
          fn: async () => {
            await using standIn = await createMvmStandIn({
              answers: {
                list: [
                  {
                    status: 0,
                    stdout: listingOf({
                      rows: [
                        listingRowOf({ name: LISTED_MACHINE, }),
                        listingRowOf({ name: ANOTHER_MACHINE, }),
                      ],
                    }),
                  },
                  { status: 0, stdout: '', },
                ],
              },
              // The recipe's own listing, read after the first machine's destroy, answered an error: the machine went,
              // and the step that failed is no step to run again. This is the state a whole call met on a stand-in, whose
              // call ended 1 with the failure line and no last line at all.
              recipeFailures: { [`destroy ${LISTED_MACHINE}`]: 1, },
            });
            /**
             What the case read of one whole destroy call whose failed step left no machine behind.
             */
            const run = await runAStandInDriver({
              program: rentedCallDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_WORDS: `destroy --backend ovh ${LISTED_MACHINE}`,
              },
            });
            expect(run.status,).toBe(1,);
            // Both steps ran, and the listing read after them named no machine of the prefix.
            expect(recipeStepNames({ calls: await standInCalls({ path: standIn.recipeCallsPath, }), }),).toEqual([
              LISTED_MACHINE,
              ANOTHER_MACHINE,
            ],);
            /**
             The call's last line, which is the one a round reads and acts on.
             */
            const lastLine = run.stderr.trimEnd().split('\n').at(-1,) ?? '';
            expect(lastLine,).toContain(`nothing of the prefix '${THE_ROUNDS_PREFIX}' is left standing`,);
            expect(lastLine,).toContain('the listing read again named none',);
            expect(lastLine,).toContain(`'${LISTED_MACHINE}'`,);
            expect(lastLine,).toContain('is gone',);
            expect(lastLine,).toContain('no reason to run this call again',);
            // No machine stands, so no line of this call tells a person to end one.
            expect(run.stderr,).not.toContain('still holds',);
          },
        }),
        it({
          name: 'refuses in a destroy\'s own words when the listing it reads first could not be read',
          fn: async () => {
            await using standIn = await createMvmStandIn({
              answers: { list: [UNREADABLE_LISTING,], },
            });
            /**
             What the case read of one whole destroy call whose first listing failed.
             */
            const run = await runAStandInDriver({
              program: rentedCallDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_WORDS: `destroy --backend ovh ${LISTED_MACHINE}`,
              },
            });
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(`could not read the machines of the round's prefix '${THE_ROUNDS_PREFIX}'`,);
            expect(run.stderr,).toContain('nothing is known about which of them stand',);
            expect(run.stderr,).toContain(PROVIDER_500_LINE,);
            expect(run.stderr,).toContain('Run the same call again when that listing answers',);
            // A create's wording is no destroy's: this call made nothing and says so nowhere.
            expect(run.stderr,).not.toContain('could not read whether',);
            expect(run.stderr,).not.toContain('created nothing',);
            expect(run.stderr,).not.toContain(`nothing of the prefix '${THE_ROUNDS_PREFIX}' is left standing`,);
            expect(await standInCalls({ path: standIn.recipeCallsPath, }),).toEqual([],);
          },
        }),
        it({
          name: 'refuses in a destroy\'s own words when the listing it reads after the destroys could not be read',
          fn: async () => {
            await using standIn = await createMvmStandIn({
              answers: {
                list: [
                  { status: 0, stdout: listingOf({ rows: [listingRowOf({ name: LISTED_MACHINE, }),], }), },
                  UNREADABLE_LISTING,
                ],
              },
            });
            /**
             What the case read of one whole destroy call.
             */
            const run = await runAStandInDriver({
              program: rentedCallDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_WORDS: `destroy --backend ovh ${LISTED_MACHINE}`,
              },
            });
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(`could not read the machines of the round's prefix '${THE_ROUNDS_PREFIX}'`,);
            expect(run.stderr,).toContain('nothing is known about which of them stand',);
            expect(run.stderr,).toContain(PROVIDER_500_LINE,);
            expect(run.stderr,).toContain('Run the same call again when that listing answers',);
            expect(run.stderr,).not.toContain('created nothing',);
            // A listing that failed is no listing that named none, so this call claims nothing is left.
            expect(run.stderr,).not.toContain(`nothing of the prefix '${THE_ROUNDS_PREFIX}' is left standing`,);
            // The machine the first listing named was ended before the second listing was asked.
            expect(await standInCalls({ path: standIn.recipeCallsPath, }),).toHaveLength(1,);
          },
        }),
        it({
          name: 'refuses an uppercase prefix, reaching no provider',
          fn: async () => {
            await using standIn = await createMvmStandIn({ answers: {}, });
            /**
             What the case read of one whole destroy call that named a machine whose prefix is in another case.
             */
            const destroyRun = await runAStandInDriver({
              program: rentedCallDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_WORDS: `destroy --backend ovh ${AN_UPPERCASE_PREFIX_MACHINE}`,
              },
              programName: 'destroy-uppercase.mts',
            });
            expect(destroyRun.status,).toBe(1,);
            expect(destroyRun.stderr,).toContain(
              `'${AN_UPPERCASE_PREFIX_MACHINE}' does not begin with two lowercase Latin letters and a hyphen`,
            );
            /**
             What the case read of one whole create question about such a machine.
             */
            const createRun = await runAStandInDriver({
              program: makeTheMachineDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_NAME: AN_UPPERCASE_PREFIX_MACHINE,
                LOG_DIR: standIn.directory,
              },
              programName: 'create-uppercase.mts',
            });
            expect(createRun.status,).toBe(1,);
            expect(createRun.stderr,).toContain(
              `'${AN_UPPERCASE_PREFIX_MACHINE}' does not begin with two lowercase Latin letters and a hyphen`,
            );
            // The name is judged before anything is asked of a backend: no listing and no recipe step.
            expect(await recordedVerbs({ path: standIn.callsPath, }),).toEqual([],);
            expect(await standInCalls({ path: standIn.recipeCallsPath, }),).toEqual([],);
          },
        }),
        it({
          name: 'refuses to make a machine beside another machine of the round\'s prefix, and makes none',
          fn: async () => {
            await using standIn = await createMvmStandIn({
              answers: {
                list: [{ status: 0, stdout: listingOf({ rows: [listingRowOf({ name: ANOTHER_MACHINE, }),], }), }],
              },
            });
            /**
             What the case read of one whole create question.
             */
            const run = await runAStandInDriver({
              program: makeTheMachineDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_NAME: LISTED_MACHINE,
                LOG_DIR: standIn.directory,
              },
            });
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('refusal RentedMachineError',);
            expect(run.stderr,).toContain(`the round's prefix '${THE_ROUNDS_PREFIX}'`,);
            expect(run.stderr,).toContain(`'${ANOTHER_MACHINE}'`,);
            expect(run.stderr,).toContain(`mvm --backend ovh destroy ${ANOTHER_MACHINE}`,);
            // The recipe's own `create` is what makes a machine, and it was never started.
            expect(await standInCalls({ path: standIn.recipeCallsPath, }),).toEqual([],);
            expect(await recordedVerbs({ path: standIn.callsPath, }),).toEqual(['list',],);
          },
        }),
        it({
          name: 'uses the machine its own name is listed as, and asks for no create',
          fn: async () => {
            await using standIn = await createMvmStandIn({
              answers: {
                list: [{ status: 0, stdout: listingOf({ rows: [listingRowOf({ name: LISTED_MACHINE, }),], }), }],
              },
            });
            /**
             What the case read of one whole create question.
             */
            const run = await runAStandInDriver({
              program: makeTheMachineDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_NAME: LISTED_MACHINE,
                LOG_DIR: standIn.directory,
              },
            });
            expect(run.status,).toBe(0,);
            expect(run.stderr,).toContain(`'${LISTED_MACHINE}' is listed already on the ovh backend, so this call uses it`,);
            expect(run.stderr,).toContain('made: false',);
            expect(await standInCalls({ path: standIn.recipeCallsPath, }),).toEqual([],);
            expect(await recordedVerbs({ path: standIn.callsPath, }),).toEqual(['list',],);
          },
        }),
        it({
          name: 'lists the round\'s prefix and ends its machines through the virtual provider, naming the provider it used',
          fn: async () => {
            await using standIn = await createMvmStandIn({
              answers: {
                list: [
                  {
                    status: 0,
                    stdout: listingOf({
                      rows: [
                        listingRowOf({ name: LISTED_MACHINE, provider: 'libvirt', }),
                        listingRowOf({ name: ANOTHER_MACHINE, provider: 'gcloud', }),
                      ],
                    }),
                  },
                  { status: 0, stdout: '', },
                ],
              },
            },);
            /**
             What the case read of one whole destroy call through the virtual provider.
             */
            const run = await runAStandInDriver({
              program: rentedCallDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_WORDS: `destroy --backend local-beam-gcloud ${LISTED_MACHINE}`,
              },
            },);
            expect(run.status,).toBe(0,);
            // Both listing rows name their provider after the state, and the name parser still reads the machine's name as
            // the row's first word, so both machines of the prefix are ended.
            expect(recipeStepNames({ calls: await standInCalls({ path: standIn.recipeCallsPath, }), }),).toEqual([
              LISTED_MACHINE,
              ANOTHER_MACHINE,
            ],);
            // Every destroy step is handed the virtual provider's own words, and the recipe names `--backend` so its own
            // `mvm destroy` sweeps all three providers.
            for (const words of await standInCalls({ path: standIn.recipeCallsPath, }))
              expect(words,).toContain('"--backend","local-beam-gcloud"',);
            expect(run.stderr,).toContain(`ending '${LISTED_MACHINE}' on the local-beam-gcloud backend`,);
            expect(run.stderr,).toContain(
              `nothing of the prefix '${THE_ROUNDS_PREFIX}' is left standing on the local-beam-gcloud backend: 2 ended`,
            );
            expect(await recordedVerbs({ path: standIn.callsPath, }),).toEqual(['list', 'list',],);
            expect(await standInCalls({ path: standIn.callsPath, }),).toEqual([
              JSON.stringify({ verb: 'list', args: ['--backend', 'local-beam-gcloud', 'list', '--prefix', THE_ROUNDS_PREFIX,], },),
              JSON.stringify({ verb: 'list', args: ['--backend', 'local-beam-gcloud', 'list', '--prefix', THE_ROUNDS_PREFIX,], },),
            ],);
          },
        },),
        it({
          name: 'refuses to make a machine beside another through the virtual provider, asking for the virtual destroy that sweeps all three',
          fn: async () => {
            await using standIn = await createMvmStandIn({
              answers: {
                list: [{ status: 0, stdout: listingOf({ rows: [listingRowOf({ name: ANOTHER_MACHINE, provider: 'beam', }),], }), }],
              },
            },);
            /**
             What the case read of one whole create question through the virtual provider.
             */
            const run = await runAStandInDriver({
              program: makeTheMachineDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_NAME: LISTED_MACHINE,
                LOG_DIR: standIn.directory,
                MVM_BACKEND: 'local-beam-gcloud',
              },
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(`the round's prefix '${THE_ROUNDS_PREFIX}' on the local-beam-gcloud backend already holds '${ANOTHER_MACHINE}'`,);
            expect(run.stderr,).toContain(`mvm --backend local-beam-gcloud destroy ${ANOTHER_MACHINE}`,);
            expect(await standInCalls({ path: standIn.callsPath, }),).toEqual([
              JSON.stringify({ verb: 'list', args: ['--backend', 'local-beam-gcloud', 'list', '--prefix', THE_ROUNDS_PREFIX,], },),
            ],);
            expect(await standInCalls({ path: standIn.recipeCallsPath, }),).toEqual([],);
          },
        },),
        it({
          name: 'refuses a name that begins with no two lowercase Latin letters and a hyphen, reaching no provider',
          fn: async () => {
            await using standIn = await createMvmStandIn({ answers: {}, });
            /**
             What the case read of one whole destroy call that named such a machine.
             */
            const destroyRun = await runAStandInDriver({
              program: rentedCallDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_WORDS: `destroy --backend ovh ${A_NAME_OUTSIDE_A_ROUND}`,
              },
              programName: 'destroy.mts',
            });
            expect(destroyRun.status,).toBe(1,);
            expect(destroyRun.stderr,).toContain(
              `'${A_NAME_OUTSIDE_A_ROUND}' does not begin with two lowercase Latin letters and a hyphen`,
            );
            /**
             What the case read of one whole create question about such a machine.
             */
            const createRun = await runAStandInDriver({
              program: makeTheMachineDriverProgram,
              standIn,
              variables: {
                RENTED_MODULE_URL: rentedMachineModuleUrl(),
                CALL_NAME: A_NAME_OUTSIDE_A_ROUND,
                LOG_DIR: standIn.directory,
              },
              programName: 'create.mts',
            });
            expect(createRun.status,).toBe(1,);
            expect(createRun.stderr,).toContain(
              `'${A_NAME_OUTSIDE_A_ROUND}' does not begin with two lowercase Latin letters and a hyphen`,
            );
            // Nothing reached a provider and no recipe step ran: neither a listing nor a create was asked for.
            expect(await recordedVerbs({ path: standIn.callsPath, }),).toEqual([],);
            expect(await standInCalls({ path: standIn.recipeCallsPath, }),).toEqual([],);
          },
        }),
      ],
    }),
    //endregion The machines of one round's prefix

    //region The sample names the pages show

    describe({
      name: 'the sample machine names the pages show',
      children: [
        it({
          name: 'are refused by the tool\'s own prefix check, so a pasted example reaches no provider',
          fn: async () => {
            /**
             What each page of this package holds, read in one go so no page waits on the one before it.
             */
            const texts = await Promise.all(PAGES_A_PERSON_TYPES_FROM.map(function readOnePage(page: string,): Promise<string> {
              return readFile(
                join(
                  REPOSITORY_ROOT,
                  page,
                ),
                'utf8',
              );
            },),);
            /**
             The names the pages of this package show, each of which a person could paste into a command line.
             */
            const shown = new Set<string>();
            /**
             What each page's own extraction found, which every page reads against its own text below.
             */
            const namesOfEachPage = texts.map(function namesOfPage(text: string,): readonly string[] {
              return machineNamesInAPage({ text, },);
            },);
            namesOfEachPage.forEach(function collect(namesOfPage: readonly string[],): void {
              // A page whose extraction found nothing would pass the check below by saying nothing, so every page has to
              // show the sample its command lines use.
              expect(namesOfPage,).toContain(SAMPLE_MACHINE,);
              for (const name of namesOfPage)
                shown.add(name);
            },);
            // The one name the pages show is the sample, and no page keeps an older example beside it.
            expect([...shown,].toSorted(),).toEqual([SAMPLE_MACHINE,],);
            /**
             The names the tool's own check would let reach a provider, which have to be none of them.
             */
            const accepted = [...shown,].filter(function acceptedName(name: string,): boolean {
              try {
                prefixOfTheMachinesName({ name, },);
                return true;
              }
              catch (error) {
                // The refusal the check throws is the answer this case wants, and any other error is no refusal at all.
                expect(error,).toBeInstanceOf(RentedMachineError,);
                return false;
              }
            },);
            expect(accepted,).toEqual([],);
          },
        }),
      ],
    }),

    //endregion The sample names the pages show
  ],
},);

await describe({
  name: asTheAccount.name,
  children: [
    it({
      name: 'keeps a root-command backend\'s launcher root and drops only the action to the account',
      fn: async () => {
        /** The Beam backend, whose mvm exec commands already run as root. */
        const account = asTheAccount({ backend: GUEST_BACKENDS.beam, },);
        expect(account.rootWords,).toEqual([],);
        expect(account.actionWords,).toEqual([
          'runuser',
          '--user',
          'ubuntu',
          '--',
        ],);
      },
    },),
    it({
      name: 'keeps the one root-word list for the other backends',
      fn: async () => {
        /** The OVHcloud backend, whose mvm exec commands need sudo to reach root. */
        const account = asTheAccount({ backend: GUEST_BACKENDS.ovh, },);
        expect(account.rootWords,).toEqual([
          'sudo',
          '--non-interactive',
          '--',
          'runuser',
          '--user',
          'ubuntu',
          '--',
        ],);
        expect(account.actionWords,).toBeUndefined();
      },
    },),
    it({
      name: 'runs the virtual provider\'s launcher through sudo as root and drops only the action to the account',
      fn: async () => {
        /** The virtual provider, which may land on a root backend or on an SSH account one. */
        const account = asTheAccount({ backend: GUEST_BACKENDS['local-beam-gcloud'], },);
        expect(account.rootWords,).toEqual([
          'sudo',
          '--non-interactive',
          '--',
        ],);
        expect(account.actionWords,).toEqual([
          'sudo',
          '--non-interactive',
          '--',
          'runuser',
          '--user',
          'ubuntu',
          '--',
        ],);
      },
    },),
  ],
},);
