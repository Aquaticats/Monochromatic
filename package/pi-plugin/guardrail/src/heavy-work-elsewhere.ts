/**
 Words where a heavy work can run instead of on this computer, as a command that can be copied.

 @module
 */

import { relative, } from 'node:path';

import { shellQuote, } from '@monochromatic-dev/shell-argument-core/ts';

import { optionValues, } from './heavy-work-arguments.ts';
import {
  NO_ROOT,
  rootHolding,
} from './heavy-work-paths.ts';
import { quotedWhereNeeded, } from './heavy-work-quoting.ts';
import type {
  HeavyWork,
  HeavyWorkFiles,
} from './heavy-work-types.ts';

//region Constants

/**
 Start of a command line that runs on a rented machine, in a checkout of the pushed commit.
 */
const RUN_COMMIT = 'mvm --backend beam run-commit --';

/**
 Words before a command that runs in a checkout on a rented machine.
 */
const ON_A_RENTED_MACHINE = 'to run it on a rented machine instead (it takes the pushed commit; `--backend gcloud` when Beam is full):';

/**
 Spellings that name an `mvm` backend on this computer, each with the rented one in its place.
 */
const LOCAL_BACKEND_SPELLINGS: ReadonlyMap<string, string> = new Map([
  [
    '--backend=libvirt',
    '--backend=beam',
  ],
  [
    '--backend=podman',
    '--backend=beam',
  ],
  [
    'MVM_BACKEND=libvirt',
    'MVM_BACKEND=beam',
  ],
  [
    'MVM_BACKEND=podman',
    'MVM_BACKEND=beam',
  ],
]);

/**
 What the note says of an emulator, which no rented machine of `mvm` can start.
 */
const EMULATOR_HAS_NO_OTHER_PLACE = 'Beam machines have no KVM; a Google `n1` machine has `/dev/kvm` with nested virtualization, so an emulator can run there';

/**
 What the note says of a second `git worktree add`.
 */
const WORKTREE_ADD_ELSEWHERE = `another \`git worktree add\` is running, and a checkout made only to build or test is not needed here: \`${RUN_COMMIT} '<the build or test command>'\``;

//endregion Constants

//region Elsewhere

/**
 Writes the call of `mvm run-commit` for a command, with the folders it needs.

 `mvm run-commit` checks out the commit of the checkout it is called in,
 and its command starts at the top of that checkout.

 @param work - heavy work to move

 @param line - command line to run on the rented machine, as the command spells it

 @param callCwd - folder the tool call starts in

 @param files - file system questions

 @returns the command in code quotes, or why there is none

 @example
 ```ts
 await runCommitOf({ work, line: 'cargo test', callCwd: '/repo', files });
 ```
 */
async function runCommitOf({
  work,
  line,
  callCwd,
  files,
}: {
  readonly work: HeavyWork;
  readonly line: string;
  readonly callCwd: string;
  readonly files: HeavyWorkFiles;
},): Promise<string> {
  if (!work.folderKnown)
    return `${ON_A_RENTED_MACHINE} \`${RUN_COMMIT} ${shellQuote(`cd <the folder your cd computes> && ${line}`,)}\``;
  /**
   Checkout the work runs in.
   */
  const root = await rootHolding({
    folder: work.cwd,
    marker: '.git',
    files,
  },);
  if (root === NO_ROOT)
    return `no rented machine can take it as it stands: \`mvm run-commit\` copies only a git checkout, and none holds ${work.cwd}`;
  /**
   Folder of the work within its checkout.
   */
  const below = relative(
    root,
    work.cwd,
  );
  /**
   Command line with the step into that folder.
   */
  const inner = (below === '') ? line : `cd ${quotedWhereNeeded(below,)} && ${line}`;
  /**
   Step into the work's checkout, when the call starts in another one.
   */
  const step = (await rootHolding({
    folder: callCwd,
    marker: '.git',
    files,
  },)) === root
    ? ''
    : `cd ${quotedWhereNeeded(root,)} && `;
  return `${ON_A_RENTED_MACHINE} \`${step}${RUN_COMMIT} ${shellQuote(inner,)}\``;
}

/**
 Words where an `mvm` call on a local backend can run instead.

 A command run in a local guest moves as a whole run;
 every other call keeps its words and names the rented backend.

 @param work - the local `mvm` call

 @param callCwd - folder the tool call starts in

 @param files - file system questions

 @returns the command in code quotes

 @example
 ```ts
 await rentedMvmOf({ work, callCwd: '/repo', files });
 ```
 */
async function rentedMvmOf({
  work,
  callCwd,
  files,
}: {
  readonly work: HeavyWork;
  readonly callCwd: string;
  readonly files: HeavyWorkFiles;
},): Promise<string> {
  /**
   Position of the guest's command in an `exec` call.
   */
  const end = work.words
    .indexOf('--',);
  /**
   Whether the call runs a command in a guest.
   */
  const runsInGuest = work.words
    .includes('exec',);
  if (runsInGuest && (end !== (-1))) {
    /**
     The guest's command: one word is a whole shell line, as `mvm` reads it.
     */
    const guest = work.words
      .slice(end + 1,);
    return await runCommitOf({
      work,
      line: (guest.length === 1)
        ? guest[0] ?? ''
        : guest.map(function quoted(word,) {
          return quotedWhereNeeded(word,);
        },)
          .join(' ',),
      callCwd,
      files,
    },);
  }
  /**
   The call's words, naming the rented backend.
   */
  const rented = work.spelled
    .map(function renamed(
      word,
      at,
    ) {
      return LOCAL_BACKEND_SPELLINGS.get(word,)
        ?? ((work.spelled[at - 1] === '--backend') ? 'beam' : word);
    },);
  return `to run it on a rented machine instead: \`${rented.join(' ',)}\``;
}

/**
 Words how to read the journal without a pattern in `--unit`, which makes it read everything.

 The journal is this computer's own, so there is no other machine to read it on.

 @param words - words of the `journalctl` call

 @returns the two commands

 @example
 ```ts
 wholeUnitNames(['journalctl', '--user', '--unit=a*']);
 ```
 */
function wholeUnitNames(words: readonly string[],): string {
  /**
   The pattern given.
   */
  const [pattern = '',] = optionValues({
    args: words,
    names: [
      '--unit',
      '--user-unit',
    ],
    letter: 'u',
  },);
  /**
   Option that selects the user's units.
   */
  const user = words.some(function selectsUserUnits(word,) {
    return (word === '--user') || word.startsWith('--user-unit',);
  },)
    ? ' --user'
    : '';
  return `name the units first: \`systemctl${user} list-units --all ${shellQuote(pattern,)}\`, then \`journalctl${user} --unit=<one whole name> --since=-1h\``;
}

/**
 Words where one heavy work can run instead.

 @param work - the heavy work

 @param callCwd - folder the tool call starts in

 @param files - file system questions

 @returns words holding a command in code quotes, or saying that there is no other place

 @example
 ```ts
 await elsewhereOf({ work, callCwd: '/repo', files });
 ```
 */
async function elsewhereOf({
  work,
  callCwd,
  files,
}: {
  readonly work: HeavyWork;
  readonly callCwd: string;
  readonly files: HeavyWorkFiles;
},): Promise<string> {
  if (work.kind === 'emulator')
    return EMULATOR_HAS_NO_OTHER_PLACE;
  if (work.kind === 'worktree-add')
    return WORKTREE_ADD_ELSEWHERE;
  if (work.kind === 'journal-pattern')
    return wholeUnitNames(work.words,);
  if (work.kind === 'local-virtual-machine') {
    return await rentedMvmOf({
      work,
      callCwd,
      files,
    },);
  }
  return await runCommitOf({
    work,
    line: work.spelled
      .join(' ',),
    callCwd,
    files,
  },);
}

//endregion Elsewhere

export {
  elsewhereOf,
  RUN_COMMIT,
};
