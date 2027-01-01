/**
 What a shell command is refused for, and every command it is not: a redirect that writes the main checkout, the destination of
 `cp` or `mv`, an operand of `tee`, `sed --in-place` or `touch`, the folder a mutating `git -C` names, and any of those reached after
 a change into the checkout; and, allowed, a command that reads the checkout, a command that writes the worktree's own copy, the
 run's scratch folder, a sibling folder whose name begins with the main checkout's, and a command of a session that has no worktree.

 Every path here is a folder of the test's own under the harness's scratch root, so nothing reads or changes this repository.

 @module
 */

import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type MainCheckoutGuard,
  mainCheckoutGuardOfARun,
  type MainCheckoutRefusal,
  NOT_REFUSED,
  refusalOfAShellCommand,
  refusalWordsForAShellCommand,
} from '../dist/final/node/index.mjs';
import {
  A_FILE_NAME,
  makeThrowawayRepository,
  type ThrowawayRepository,
} from './throwaway-repository-fixture.ts';

/**
 The folders one test's repository holds, named for what a command of that test writes into.
 */
type TheFoldersOfATest = {
  /**
   The repository's main checkout, which a run may read and may not change.
   */
  readonly main: string;

  /**
   The one worktree of the repository, which the run works in.
   */
  readonly worktree: string;

  /**
   A run's scratch folder, outside the repository.
   */
  readonly scratch: string;

  /**
   A folder whose name begins with the main checkout's own.
   */
  readonly sibling: string;
};

/**
 One shell command, and what a test says about it.
 */
type ACommandCase = {
  /**
   The test's name, which says what the command does and what the guard answers it with.
   */
  readonly name: string;

  /**
   The command the call runs, built from the test's own folders.
   */
  readonly command: (folders: TheFoldersOfATest,) => string;

  /**
   The path the refusal must name, built from the test's own folders.
   */
  readonly names: (folders: TheFoldersOfATest,) => string;
};

/**
 Reads the guard a run started in this repository's worktree is armed with.

 @param repository - the throwaway repository

 @returns the folders the guard holds

 @example
 ```ts
 const guard = await guardOfTheRun({ repository });
 ```
 */
async function guardOfTheRun({ repository, }: {
  readonly repository: ThrowawayRepository;
},): Promise<MainCheckoutGuard> {
  return await mainCheckoutGuardOfARun({ workingFolder: repository.worktree, },);
}

/**
 Asks the guard about one shell command, the way Pi's own `tool_call` hook does.

 @param repository - the throwaway repository the command is made in

 @param command - the shell command

 @param cwd - the folder the session works in, the worktree unless a test says otherwise

 @param guard - the guard to ask, which is the run's own unless a test says otherwise

 @returns the refusal, or {@link NOT_REFUSED}

 @example
 ```ts
 const refusal = await refusalOf({ repository, command: 'cat /repo/a.ts' });
 ```
 */
async function refusalOf({
  repository,
  command,
  cwd = repository.worktree,
  guard,
}: {
  readonly repository: ThrowawayRepository;
  readonly command: string;
  readonly cwd?: string;
  readonly guard?: MainCheckoutGuard;
},): Promise<MainCheckoutRefusal | typeof NOT_REFUSED> {
  return await refusalOfAShellCommand({
    input: { command, },
    cwd,
    guard: guard ?? await guardOfTheRun({ repository, },),
    home: repository.home,
  },);
}

/**
 Reads the words of a refusal this test expects.

 @param refusal - what the guard answered

 @returns the refusal's words

 @throws Error when the command was allowed, which is a test that expected the wrong answer
 */
function refusedWords(refusal: MainCheckoutRefusal | typeof NOT_REFUSED,): string {
  if (refusal === NOT_REFUSED) {
    throw new Error('the command was allowed, and this test needs it refused',);
  }
  return refusal.reason;
}

/**
 The commands a test expects the guard to refuse, each naming the path the refusal must carry.

 Every one writes the main checkout, and each names it in a different shape: a redirect, a destination operand, a program that
 rewrites its operands, a Git command's own folder, a command substitution, a folder option, a relative path that climbs there, and a
 change into the checkout before a write.
 */
const REFUSED_COMMANDS: readonly ACommandCase[] = [
  {
    name: 'refuses a redirect whose target is a path of the main checkout',
    command: function aRedirect(folders,) {
      return `printf 'x\\n' > '${join(folders.main, 'package', A_FILE_NAME,)}'`;
    },
    names: function theTarget(folders,) {
      return join(folders.main, 'package', A_FILE_NAME,);
    },
  },
  {
    name: 'refuses an appending redirect whose target is a path of the main checkout',
    command: function anAppend(folders,) {
      return `printf 'x\\n' >> '${join(folders.main, 'package', A_FILE_NAME,)}'`;
    },
    names: function theTarget(folders,) {
      return join(folders.main, 'package', A_FILE_NAME,);
    },
  },
  {
    name: 'refuses a cp whose destination is a path of the main checkout',
    command: function aCopy(folders,) {
      return `cp '${join(folders.worktree, 'package', A_FILE_NAME,)}' '${join(folders.main, 'package', A_FILE_NAME,)}'`;
    },
    names: function theDestination(folders,) {
      return join(folders.main, 'package', A_FILE_NAME,);
    },
  },
  {
    name: 'refuses a cp whose target-folder option names a folder of the main checkout',
    command: function aCopyIntoAFolder(folders,) {
      return `cp --target-directory '${join(folders.main, 'package',)}' '${join(folders.worktree, 'package', A_FILE_NAME,)}'`;
    },
    names: function theFolder(folders,) {
      return join(folders.main, 'package',);
    },
  },
  {
    name: 'refuses an mv whose destination is a path of the main checkout',
    command: function aMove(folders,) {
      return `mv '${join(folders.worktree, 'package', A_FILE_NAME,)}' '${join(folders.main, 'package', A_FILE_NAME,)}'`;
    },
    names: function theDestination(folders,) {
      return join(folders.main, 'package', A_FILE_NAME,);
    },
  },
  {
    name: 'refuses an mv whose source is a path of the main checkout, which the move removes there',
    command: function aMoveOut(folders,) {
      return `mv '${join(folders.main, 'package', A_FILE_NAME,)}' '${join(folders.scratch, A_FILE_NAME,)}'`;
    },
    names: function theSource(folders,) {
      return join(folders.main, 'package', A_FILE_NAME,);
    },
  },
  {
    name: 'refuses a tee whose operand is a path of the main checkout',
    command: function aTee(folders,) {
      return `printf 'x\\n' | tee '${join(folders.main, 'package', A_FILE_NAME,)}'`;
    },
    names: function theOperand(folders,) {
      return join(folders.main, 'package', A_FILE_NAME,);
    },
  },
  {
    name: 'refuses a touch whose operand is a path of the main checkout',
    command: function aTouch(folders,) {
      return `touch '${join(folders.main, 'package', A_FILE_NAME,)}'`;
    },
    names: function theOperand(folders,) {
      return join(folders.main, 'package', A_FILE_NAME,);
    },
  },
  {
    name: 'refuses a sed that rewrites a file of the main checkout in place',
    command: function aSedInPlace(folders,) {
      return `sed --in-place 's/a/b/' '${join(folders.main, 'package', A_FILE_NAME,)}'`;
    },
    names: function theFile(folders,) {
      return join(folders.main, 'package', A_FILE_NAME,);
    },
  },
  {
    name: 'refuses a sed whose short in-place option carries a backup suffix',
    command: function aSedWithABackupSuffix(folders,) {
      return `sed -i.bak 's/a/b/' '${join(folders.main, 'package', A_FILE_NAME,)}'`;
    },
    names: function theFile(folders,) {
      return join(folders.main, 'package', A_FILE_NAME,);
    },
  },
  {
    name: 'refuses a git -C whose folder is the main checkout and whose subcommand changes it',
    command: function aGitCommit(folders,) {
      return `git -C '${folders.main}' commit --message 'a change of the checkout'`;
    },
    names: function theFolder(folders,) {
      return folders.main;
    },
  },
  {
    name: 'refuses a redirect the shell reaches after a change into the main checkout',
    command: function aChangeThenARedirect(folders,) {
      return `cd '${folders.main}' && printf 'x\\n' > '${A_FILE_NAME}'`;
    },
    names: function theWord(_folders,) {
      return A_FILE_NAME;
    },
  },
  {
    name: 'refuses a cp the shell reaches after a change into a folder of the main checkout',
    command: function aChangeThenACopy(folders,) {
      return `cd '${join(folders.main, 'package',)}' && cp '${join(folders.worktree, 'package', A_FILE_NAME,)}' '${A_FILE_NAME}'`;
    },
    names: function theWord(_folders,) {
      return A_FILE_NAME;
    },
  },
  {
    name: 'refuses a write the shell makes inside a command substitution',
    command: function aSubstitution(folders,) {
      return `printf '%s' "$(touch '${join(folders.main, 'package', A_FILE_NAME,)}')"`;
    },
    names: function theOperand(folders,) {
      return join(folders.main, 'package', A_FILE_NAME,);
    },
  },
  {
    name: 'refuses a relative path that climbs from the worktree into the main checkout',
    command: function aClimb(_folders,) {
      return `printf 'x\\n' > '../../../package/${A_FILE_NAME}'`;
    },
    names: function theWord(_folders,) {
      return `../../../package/${A_FILE_NAME}`;
    },
  },
];

/**
 The commands a test expects the guard to allow, each naming what it does instead.
 */
const ALLOWED_COMMANDS: readonly ACommandCase[] = [
  {
    name: 'allows a command that reads a file of the main checkout',
    command: function aRead(folders,) {
      return `cat '${join(folders.main, 'package', A_FILE_NAME,)}'`;
    },
    names: function theFile(folders,) {
      return join(folders.main, 'package', A_FILE_NAME,);
    },
  },
  {
    name: 'allows a command that reads the main checkout for a text',
    command: function aSearch(folders,) {
      return `grep --recursive need '${join(folders.main, 'package',)}'`;
    },
    names: function theFolder(folders,) {
      return join(folders.main, 'package',);
    },
  },
  {
    name: 'allows a cp that reads the main checkout and writes the worktree',
    command: function aCopyOut(folders,) {
      return `cp '${join(folders.main, 'package', A_FILE_NAME,)}' '${join(folders.worktree, 'package', A_FILE_NAME,)}'`;
    },
    names: function theDestination(folders,) {
      return join(folders.worktree, 'package', A_FILE_NAME,);
    },
  },
  {
    name: 'allows a git -C whose folder is the main checkout and whose subcommand only reads it',
    command: function aGitStatus(folders,) {
      return `git -C '${folders.main}' status`;
    },
    names: function theFolder(folders,) {
      return folders.main;
    },
  },
  {
    name: 'allows a sed that reads a file of the main checkout without rewriting it',
    command: function aSedRead(folders,) {
      return `sed 's/a/b/' '${join(folders.main, 'package', A_FILE_NAME,)}'`;
    },
    names: function theFile(folders,) {
      return join(folders.main, 'package', A_FILE_NAME,);
    },
  },
  {
    name: 'allows an mv whose every operand lies outside the main checkout',
    command: function aMoveBesideTheCheckout(folders,) {
      return `mv '${join(folders.worktree, 'package', A_FILE_NAME,)}' '${join(folders.scratch, A_FILE_NAME,)}'`;
    },
    names: function theMovedFile(folders,) {
      return join(folders.scratch, A_FILE_NAME,);
    },
  },
  {
    name: "allows a redirect into the worktree's own copy of the same path",
    command: function aRedirectIntoTheWorktree(folders,) {
      return `printf 'x\\n' > '${join(folders.worktree, 'package', A_FILE_NAME,)}'`;
    },
    names: function theFile(folders,) {
      return join(folders.worktree, 'package', A_FILE_NAME,);
    },
  },
  {
    name: "allows a redirect into the run's scratch folder",
    command: function aRedirectIntoTheScratchFolder(folders,) {
      return `printf 'x\\n' > '${join(folders.scratch, 'notes.md',)}'`;
    },
    names: function theFile(folders,) {
      return join(folders.scratch, 'notes.md',);
    },
  },
  {
    name: "allows a redirect into a folder whose name begins with the main checkout's",
    command: function aRedirectIntoSibling(folders,) {
      return `printf 'x\\n' > '${join(folders.sibling, 'package', A_FILE_NAME,)}'`;
    },
    names: function theFile(folders,) {
      return join(folders.sibling, 'package', A_FILE_NAME,);
    },
  },
  {
    name: "allows a redirect into another worktree's own copy",
    command: function aRedirectIntoAWorktree(folders,) {
      return `printf 'x\\n' > '${join(folders.main, '.claude', 'worktrees', 'pi-b', A_FILE_NAME,)}'`;
    },
    names: function theFile(folders,) {
      return join(folders.main, '.claude', 'worktrees', 'pi-b', A_FILE_NAME,);
    },
  },
  {
    name: 'allows a redirect into the folder a command changed into inside the worktree',
    command: function aChangeInsideTheWorktree(folders,) {
      return `cd '${join(folders.worktree, 'package',)}' && printf 'x\\n' > '${A_FILE_NAME}'`;
    },
    names: function theWord(_folders,) {
      return A_FILE_NAME;
    },
  },
  {
    name: 'allows a write whose path the shell computes, which no guard can read',
    command: function aComputedPath(_folders,) {
      return String.raw`printf 'x\n' > "$HOME/a-file.ts"`;
    },
    names: function theWord(_folders,) {
      return '$HOME/a-file.ts';
    },
  },
  {
    name: 'allows a command whose words the parser could not read',
    command: function anUnreadableCommand(_folders,) {
      return `printf 'x\\n' > `;
    },
    names: function theNothing(_folders,) {
      return '';
    },
  },
];

await describe({
  name: '',
  children: [
    describe({
      name: refusalOfAShellCommand.name,
      children: [
        //region Refused

        ...REFUSED_COMMANDS.map(function refusedOne(one,) {
          return it({
            name: one.name,
            fn: async () => {
              await using repository = await makeThrowawayRepository();
              /**
               The folders this test's commands name.
               */
              const folders: TheFoldersOfATest = {
                main: repository.repository,
                worktree: repository.worktree,
                scratch: repository.scratchFolder,
                sibling: repository.sibling,
              };
              /**
               The refusal the command met.
               */
              const words = refusedWords(await refusalOf({
                repository,
                command: one.command(folders,),
              },),);

              expect(words,).toContain('may not change the main checkout',);
              expect(words,).toContain(one.names(folders,),);
              expect(words,).toContain(repository.worktree,);
              expect(words,).toContain('Nothing was written',);
            },
          },);
        },),

        it({
          name: 'names the worktree copy of the path the command writes',
          fn: async () => {
            await using repository = await makeThrowawayRepository();
            /**
             The refusal of a redirect into the main checkout's package folder.
             */
            const words = refusedWords(await refusalOf({
              repository,
              command: `printf 'x\\n' > '${join(repository.repository, 'package', A_FILE_NAME,)}'`,
            },),);

            expect(words,).toContain(join(
              repository.worktree,
              'package',
              A_FILE_NAME,
            ),);
          },
        }),

        it({
          name: 'refuses nothing of a call whose arguments hold no command',
          fn: async () => {
            await using repository = await makeThrowawayRepository();
            /**
             What the guard answered a call whose arguments hold no command.
             */
            const refusal = await refusalOfAShellCommand({
              input: { command: 42, },
              cwd: repository.worktree,
              guard: await guardOfTheRun({ repository, },),
              home: repository.home,
            },);

            expect(refusal,).toBe(NOT_REFUSED,);
          },
        }),

        it({
          name: 'refuses nothing of a call whose arguments are no record',
          fn: async () => {
            await using repository = await makeThrowawayRepository();
            /**
             What the guard answered a call that named no arguments at all.
             */
            const refusal = await refusalOfAShellCommand({
              input: 'printf x > /repo/a.ts',
              cwd: repository.worktree,
              guard: await guardOfTheRun({ repository, },),
              home: repository.home,
            },);

            expect(refusal,).toBe(NOT_REFUSED,);
          },
        }),

        it({
          name: 'refuses nothing of a run that guards no main checkout',
          fn: async () => {
            await using repository = await makeThrowawayRepository();
            /**
             What the guard answered a command that writes the main checkout, for a run armed with no guard.
             */
            const refusal = await refusalOf({
              repository,
              command: `printf 'x\\n' > '${join(repository.repository, 'package', A_FILE_NAME,)}'`,
              guard: {
                armed: false,
                why: 'this run was started in no worktree',
              },
            },);

            expect(refusal,).toBe(NOT_REFUSED,);
          },
        }),

        //endregion Refused

        //region Allowed

        ...ALLOWED_COMMANDS.map(function allowedOne(one,) {
          return it({
            name: one.name,
            fn: async () => {
              await using repository = await makeThrowawayRepository();
              /**
               The folders this test's commands name.
               */
              const folders: TheFoldersOfATest = {
                main: repository.repository,
                worktree: repository.worktree,
                scratch: repository.scratchFolder,
                sibling: repository.sibling,
              };
              /**
               What the guard answered the command.
               */
              const refusal = await refusalOf({
                repository,
                command: one.command(folders,),
              },);

              expect(refusal,).toBe(NOT_REFUSED,);
            },
          },);
        },),

        //endregion Allowed
      ],
    }),
    describe({
      name: refusalWordsForAShellCommand.name,
      children: [
        it({
          name: 'names the path, the main checkout, the worktree and the worktree copy',
          fn: async () => {
            /**
             The path as the analyzer reported the word.
             */
            const given = '/fixture/homedir/Monochromatic/package/a-file.ts';
            /**
             The refusal's words.
             */
            const words = refusalWordsForAShellCommand({
              given,
              guard: {
                armed: true,
                mainCheckout: '/fixture/homedir/Monochromatic',
                worktree: '/fixture/homedir/Monochromatic/.claude/worktrees/pi-a',
                worktreesFolder: '/fixture/homedir/Monochromatic/.claude/worktrees',
              },
              copy: '/fixture/homedir/Monochromatic/.claude/worktrees/pi-a/package/a-file.ts',
            },);

            expect(words,).toContain(`"${given}"`,);
            expect(words,).toContain('the main checkout',);
            expect(words,).toContain('/fixture/homedir/Monochromatic/.claude/worktrees/pi-a/package/a-file.ts',);
            expect(words,).toContain('Reading the main checkout',);
            expect(words,).toContain('Nothing was written',);
          },
        }),
      ],
    }),
  ],
},);
