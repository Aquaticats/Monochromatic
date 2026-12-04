/**
 The readers and the lines of the machines-standing count: the prefix a machine's name begins with, the count of the machines a
 listing holds by that prefix, the prefixes a round's prompt names, and the words each line of the command carries.

 Every input here is a stand-in written by hand: the rows are the listing row `package/mvm/cli/src/cli.ts` prints
 (`${name.padEnd(24)} ${state}  (${vcpus} vCPUs, ${memoryGiB} GiB)`), the prompt sentences are the shape a brief of this
 repository writes them in, and no claim about a real backend rests on any of them.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  MASKED_PROJECT,
  type RoundPrefixes,
  type StandingMachines,
  belongsToLineOf,
  failedListingLineOf,
  isARoundsPrompt,
  isRunningRound,
  lineCountOf,
  listingLineOf,
  maskedProjectIdentifier,
  prefixesInPrompt,
  prefixesOfRunningRounds,
  prefixesOfRoundsIn,
  prefixOfMachineName,
  promptsFailedLineOf,
  rentsNoMachineLineOf,
  roundsFailedLineOf,
  roundsLineOf,
  roundsNamingNoPrefixLineOf,
  roundsOfPrefix,
  runningPrefixesLineOf,
  standingIn,
  standingPrefixesNobodyNames,
  standingPrefixesNobodyNamesLineOf,
} from '../dist/final/node/index.mjs';
import { makeRunsFolder, } from './a-runs-folder-of-prompts-fixture.ts';

/**
 The prefix one stand-in machine of this file carries. No machine of a round carries it: a round's label is
 `<prefix>-r<n>`, and no line of this file writes that shape.
 */
const A_PREFIX = 'zz';

/**
 The other prefix a stand-in machine or prompt of this file carries, for the same reason.
 */
const OTHER_PREFIX = 'vv';

/**
 One row of a listing, as the listing program prints it.

 @param name - the name the row's machine carries

 @returns the row

 @example
 ```ts
 const row = rowOf({ name: 'mvm-zz-alpha' });
 ```
 */
function rowOf({ name, }: { readonly name: string },): string {
  return `${name
    .padEnd(
    24,
    )} running  (4 vCPUs, 12 GiB)`;
}

/**
 The machines one listing holds, as the reader counts them.

 @param shown - what the listing program printed

 @returns what the reader makes of it

 @example
 ```ts
 const standing = standingOf({ shown: rowOf({ name: 'mvm-zz-alpha' }) });
 ```
 */
function standingOf({ shown, }: { readonly shown: string },): StandingMachines {
  return standingIn({ shown, },);
}

/**
 A prefix map of rounds, as the prompt reader builds one.

 @param entries - each round's name and the prefixes its prompt names

 @returns the map

 @example
 ```ts
 const byRound = byRoundOf({ entries: [['zz-round', ['zz']]] });
 ```
 */
function byRoundOf({ entries, }: {
  readonly entries: readonly (readonly [string, readonly string[]])[];
}): ReadonlyMap<string, readonly string[]> {
  return new Map(entries,);
}

await describe({
  name: '',
  children: [
    //region The prefix a machine's name begins with

    describe({
      name: prefixOfMachineName.name,
      children: [
        it({
          name: 'reads the two letters of a name that carries the program\'s own prefix, and of one that carries none',
          fn: async () => {
            expect(prefixOfMachineName({ name: rowOf({ name: 'mvm-zz-alpha', },), },),).toEqual({ prefix: A_PREFIX, },);
            expect(prefixOfMachineName({ name: 'vv-gamma', },),).toEqual({ prefix: OTHER_PREFIX, },);
          },
        },),
        it({
          name: 'answers that a row of another shape names no prefix, which is a row this count does not know',
          fn: async () => {
            expect(prefixOfMachineName({ name: 'web-1   running  (4 vCPUs, 12 GiB)', },),).toEqual({},);
            expect(prefixOfMachineName({ name: `  ${A_PREFIX}  running`, },),).toEqual({},);
            expect(prefixOfMachineName({ name: `${A_PREFIX}-`, },),).toEqual({},);
            expect(prefixOfMachineName({ name: `${A_PREFIX.toUpperCase()}-alpha`, },),).toEqual({},);
          },
        },),
      ],
    },),

    //endregion The prefix a machine's name begins with

    //region What a listing holds

    describe({
      name: standingIn.name,
      children: [
        it({
          name: 'counts the machines of two prefixes, leaves a blank line and a row of another shape out, and counts the rows it did not know',
          fn: async () => {
            /**
             What a listing of three machines and one row of another shape printed.
             */
            const shown = [
              rowOf({ name: 'mvm-zz-alpha', },),
              rowOf({ name: 'mvm-zz-beta', },),
              rowOf({ name: 'mvm-vv-gamma', },),
              '',
              'web-1   running  (4 vCPUs, 12 GiB)',
            ].join('\n',);
            expect(standingOf({ shown, },),).toEqual({
              machines: 3,
              byPrefix: [
                { prefix: OTHER_PREFIX, count: 1 },
                { prefix: A_PREFIX, count: 2 },
              ],
              otherShapes: 1,
            },);
          },
        },),
        it({
          name: 'counts nothing of a listing that printed nothing, which is no machine of a round rather than a row of another shape',
          fn: async () => {
            expect(standingOf({ shown: '', },),).toEqual({
              machines: 0,
              byPrefix: [],
              otherShapes: 0,
            },);
            expect(standingOf({ shown: '\n\n', },),).toEqual({
              machines: 0,
              byPrefix: [],
              otherShapes: 0,
            },);
          },
        },),
      ],
    },),

    describe({
      name: lineCountOf.name,
      children: [
        it({
          name: 'counts the lines of a stream that hold anything, which a program\'s error stream is read by',
          fn: async () => {
            expect(lineCountOf({ stream: '', },),).toBe(0,);
            expect(lineCountOf({ stream: 'mvm: no answer\n\n', },),).toBe(1,);
            expect(lineCountOf({ stream: 'mvm: one\nmvm: two\n', },),).toBe(2,);
          },
        },),
      ],
    },),

    //endregion What a listing holds

    //region What a prompt says

    describe({
      name: prefixesInPrompt.name,
      children: [
        it({
          name: 'reads the prefix a brief writes as begins, as begin and as prefix, and names one prefix once',
          fn: async () => {
            expect(prefixesInPrompt({ prompt: `Give your machine a name that begins \`${A_PREFIX}-\` and that no machine of yours has had before.`, },),).toEqual([A_PREFIX,],);
            expect(prefixesInPrompt({ prompt: `from then on its machines begin \`${OTHER_PREFIX}-\`.`, },),).toEqual([OTHER_PREFIX,],);
            expect(prefixesInPrompt({ prompt: `(the listing reads this line: prefix \`${A_PREFIX}-\`).`, },),).toEqual([A_PREFIX,],);
            expect(prefixesInPrompt({ prompt: `begins \`${A_PREFIX}-\`, and begin \`${A_PREFIX}-\` again`, },),).toEqual([A_PREFIX,],);
          },
        },),
        it({
          name: 'answers no prefix for a prompt whose words name none, and for a word that puts a prefix nowhere near a backtick',
          fn: async () => {
            expect(prefixesInPrompt({ prompt: 'No machine is rented for this round.', },),).toEqual([],);
            expect(prefixesInPrompt({ prompt: `begins ${A_PREFIX}- and prefix \`${A_PREFIX.toUpperCase()}-\``, },),).toEqual([],);
          },
        },),
      ],
    },),

    describe({
      name: isARoundsPrompt.name,
      children: [
        it({
          name: 'takes a round\'s own prompt and leaves a resume\'s prompt of the same round out',
          fn: async () => {
            expect(isARoundsPrompt({ entry: `${A_PREFIX}-round-prompt.md`, },),).toBe(true,);
            expect(isARoundsPrompt({ entry: `${A_PREFIX}-round-resume-2-note-prompt.md`, },),).toBe(false,);
            expect(isARoundsPrompt({ entry: `${A_PREFIX}-round-summary.json`, },),).toBe(false,);
            expect(isARoundsPrompt({ entry: '-prompt.md', },),).toBe(false,);
          },
        },),
      ],
    },),

    describe({
      name: prefixesOfRoundsIn.name,
      children: [
        it({
          name: 'reads the prefix of every round\'s prompt under the runs folder, and names the rounds whose prompt names none',
          fn: async () => {
            await using folder = await makeRunsFolder({ prompts: {
              [`${A_PREFIX}-round`]: `Give your machine a name that begins \`${A_PREFIX}-\`.`,
              [`${OTHER_PREFIX}-other`]: `No machine is rented for this round.`,
            }, },);
            expect(await prefixesOfRoundsIn({ runsFolder: folder.path, },),).toEqual({
              byRound: byRoundOf({ entries: [[`${A_PREFIX}-round`, [A_PREFIX,]],], },),
              roundsNamingNone: [`${OTHER_PREFIX}-other`,],
            },);
          },
        },),
        it({
          name: 'reads a folder that is not there as no round naming a prefix, and stops on a prompt it cannot read',
          fn: async () => {
            expect(await prefixesOfRoundsIn({ runsFolder: '/no-such-runs-folder', },),).toEqual({
              byRound: new Map(),
              roundsNamingNone: [],
            },);
            await using folder = await makeRunsFolder({ prompts: {}, folderPrompt: `${A_PREFIX}-pipe`, },);
            /**
             What the read failed with.
             */
            let caught: unknown;
            try {
              await prefixesOfRoundsIn({ runsFolder: folder.path, },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).name,).toBe('NotAnOrdinaryFileError',);
          },
        },),
      ],
    },),

    describe({
      name: roundsOfPrefix.name,
      children: [
        it({
          name: 'names every round whose prompt names one prefix, in order, and none for a prefix no prompt names',
          fn: async () => {
            /**
             The prefixes four rounds' prompts name.
             */
            const byRound = byRoundOf({ entries: [
              ['b-round', [A_PREFIX,]],
              ['a-round', [A_PREFIX, OTHER_PREFIX,]],
              ['c-round', [OTHER_PREFIX,]],
            ], },);
            expect(roundsOfPrefix({
              byRound,
              prefix: A_PREFIX,
            },),).toEqual(['a-round', 'b-round',],);
            expect(roundsOfPrefix({
              byRound,
              prefix: 'yy',
            },),).toEqual([],);
          },
        },),
      ],
    },),

    describe({
      name: isRunningRound.name,
      children: [
        it({
          name: 'takes the unit named after the round and the unit of a round resumed from it, and leaves another round\'s unit out',
          fn: async () => {
            expect(isRunningRound({
              round: `${A_PREFIX}-round`,
              runningNames: [`${A_PREFIX}-round`,],
            },),).toBe(true,);
            expect(isRunningRound({
              round: `${A_PREFIX}-round`,
              runningNames: [`${A_PREFIX}-round-resume-2-note`,],
            },),).toBe(true,);
            expect(isRunningRound({
              round: `${A_PREFIX}-round`,
              runningNames: [`${A_PREFIX}-round-extra`, `${OTHER_PREFIX}-other`,],
            },),).toBe(true,);
            expect(isRunningRound({
              round: `${A_PREFIX}-round`,
              runningNames: [`${A_PREFIX}-roun`, `${OTHER_PREFIX}-other`,],
            },),).toBe(false,);
          },
        },),
      ],
    },),

    describe({
      name: prefixesOfRunningRounds.name,
      children: [
        it({
          name: 'names the prefixes of the rounds that are running, once each, and no prefix of a round that has ended',
          fn: async () => {
            /**
             The prefixes three rounds' prompts name.
             */
            const byRound: RoundPrefixes['byRound'] = byRoundOf({ entries: [
              ['a-round', [A_PREFIX,]],
              ['b-round', [OTHER_PREFIX,]],
              ['c-round', ['yy',]],
            ], },);
            expect(prefixesOfRunningRounds({
              byRound,
              runningNames: ['a-round', 'b-round',],
            },),).toEqual([OTHER_PREFIX, A_PREFIX,],);
            expect(prefixesOfRunningRounds({
              byRound,
              runningNames: [],
            },),).toEqual([],);
          },
        },),
      ],
    },),

    describe({
      name: standingPrefixesNobodyNames.name,
      children: [
        it({
          name: 'names every prefix that stands while no running round names it, and no prefix a running round does name',
          fn: async () => {
            expect(standingPrefixesNobodyNames({
              standing: standingOf({ shown: [
                rowOf({ name: `mvm-${A_PREFIX}-alpha`, },),
                rowOf({ name: `mvm-${OTHER_PREFIX}-gamma`, },),
                rowOf({ name: 'mvm-yy-delta', },),
              ].join('\n',), },),
              runningPrefixes: [A_PREFIX,],
            },),).toEqual([OTHER_PREFIX, 'yy',],);
          },
        },),
      ],
    },),

    //endregion What a prompt says

    //region Masking a provider's identifier

    describe({
      name: maskedProjectIdentifier.name,
      children: [
        it({
          name: 'masks the project identifier a provider\'s path carries, wherever the line carries it',
          fn: async () => {
            expect(maskedProjectIdentifier({ shown: 'OVHcloud GET /v1/cloud/project/ab12cd/instance answered 500', },),).toBe(`OVHcloud GET /v1/cloud${MASKED_PROJECT}/instance answered 500`,);
            expect(maskedProjectIdentifier({ shown: `GET /v1/cloud${MASKED_PROJECT}/instance`, },),).toBe(`GET /v1/cloud${MASKED_PROJECT}/instance`,);
            expect(maskedProjectIdentifier({ shown: 'mvm: no answer', },),).toBe('mvm: no answer',);
          },
        },),
      ],
    },),

    //endregion Masking a provider's identifier

    //region The lines the command prints

    describe({
      name: listingLineOf.name,
      children: [
        it({
          name: 'says the exit status, the machines standing, each prefix with its count, the rows of another shape and the lines the program wrote on its error stream',
          fn: async () => {
            expect(listingLineOf({
              status: 0,
              standing: standingOf({ shown: [
                rowOf({ name: `mvm-${A_PREFIX}-alpha`, },),
                rowOf({ name: `mvm-${A_PREFIX}-beta`, },),
                rowOf({ name: `mvm-${OTHER_PREFIX}-gamma`, },),
                'web-1   running  (4 vCPUs, 12 GiB)',
              ].join('\n',), },),
              errorStreamLines: 2,
            },),).toBe(`listing exit 0 | machines standing: 3 | by two-letter prefix: ${OTHER_PREFIX}:1 ${A_PREFIX}:2 | lines of another shape: 1 | lines on its error stream: 2`,);
          },
        },),
        it({
          name: 'says no prefix stands rather than printing an empty list, and prints no machine',
          fn: async () => {
            expect(listingLineOf({
              status: 0,
              standing: standingOf({ shown: '', },),
              errorStreamLines: 0,
            },),).toBe('listing exit 0 | machines standing: 0 | by two-letter prefix: none | lines of another shape: 0 | lines on its error stream: 0',);
          },
        },),
      ],
    },),

    describe({
      name: failedListingLineOf.name,
      children: [
        it({
          name: 'says the listing failed with no count, carries the program\'s own line masked of the project, and says so when it printed none',
          fn: async () => {
            expect(failedListingLineOf({
              status: 1,
              complaint: 'mvm: OVHcloud GET /v1/cloud/project/ab12cd/instance answered 500: Internal server error',
            },),).toBe(`LISTING FAILED, NO COUNT | listing exit 1 | mvm: OVHcloud GET /v1/cloud${MASKED_PROJECT}/instance answered 500: Internal server error`,);
            expect(failedListingLineOf({
              status: 2,
              complaint: '',
            },),).toBe('LISTING FAILED, NO COUNT | listing exit 2 | the program wrote no line on its error stream',);
          },
        },),
      ],
    },),

    describe({
      name: roundsFailedLineOf.name,
      children: [
        it({
          name: 'says the rounds could not be read with no count of them, and carries what the read gave',
          fn: async () => {
            expect(roundsFailedLineOf({ complaint: 'systemctl could not list the Pi units: Failed to connect to bus', },),).toBe('ROUNDS FAILED, NO COUNT | systemctl could not list the Pi units: Failed to connect to bus',);
          },
        },),
      ],
    },),

    describe({
      name: promptsFailedLineOf.name,
      children: [
        it({
          name: 'says the prompts could not be read with no count of prefixes, and carries what the read gave',
          fn: async () => {
            expect(promptsFailedLineOf({ complaint: '/runs/a-prompt.md is not an ordinary file', },),).toBe('PROMPTS FAILED, NO COUNT | /runs/a-prompt.md is not an ordinary file',);
          },
        },),
      ],
    },),

    describe({
      name: roundsLineOf.name,
      children: [
        it({
          name: 'says how many rounds are going now',
          fn: async () => {
            expect(roundsLineOf({ rounds: 4, },),).toBe('rounds running: 4',);
            expect(roundsLineOf({ rounds: 0, },),).toBe('rounds running: 0',);
          },
        },),
      ],
    },),

    describe({
      name: runningPrefixesLineOf.name,
      children: [
        it({
          name: 'says which prefixes the rounds going now name, and says none when no round going now names one',
          fn: async () => {
            expect(runningPrefixesLineOf({ prefixes: [A_PREFIX, OTHER_PREFIX,], },),).toBe(`prefixes of running rounds: ${A_PREFIX} ${OTHER_PREFIX}`,);
            expect(runningPrefixesLineOf({ prefixes: [], },),).toBe('prefixes of running rounds: none',);
          },
        },),
      ],
    },),

    describe({
      name: standingPrefixesNobodyNamesLineOf.name,
      children: [
        it({
          name: 'says which prefixes stand while no running round names them, and says none when every prefix standing is claimed',
          fn: async () => {
            expect(standingPrefixesNobodyNamesLineOf({ prefixes: [A_PREFIX,], },),).toBe(`machines whose prefix no running round names: ${A_PREFIX}`,);
            expect(standingPrefixesNobodyNamesLineOf({ prefixes: [], },),).toBe('machines whose prefix no running round names: none',);
          },
        },),
      ],
    },),

    describe({
      name: belongsToLineOf.name,
      children: [
        it({
          name: 'names the rounds whose prompt names one standing prefix, and says no prompt names it when none does',
          fn: async () => {
            expect(belongsToLineOf({
              prefix: A_PREFIX,
              rounds: ['a-round', 'b-round',],
            },),).toBe(`  ${A_PREFIX} belongs to: a-round; b-round`,);
            expect(belongsToLineOf({
              prefix: A_PREFIX,
              rounds: [],
            },),).toBe(`  ${A_PREFIX} belongs to: no prompt names it`,);
          },
        },),
      ],
    },),

    describe({
      name: roundsNamingNoPrefixLineOf.name,
      children: [
        it({
          name: 'counts the rounds whose prompt names no machine prefix, and says none is zero',
          fn: async () => {
            expect(roundsNamingNoPrefixLineOf({ rounds: ['a-round',], },),).toBe('rounds whose prompt names no machine prefix: 1',);
            expect(roundsNamingNoPrefixLineOf({ rounds: [], },),).toBe('rounds whose prompt names no machine prefix: 0',);
          },
        },),
      ],
    },),

    describe({
      name: rentsNoMachineLineOf.name,
      children: [
        it({
          name: 'names one round that rents no machine',
          fn: async () => {
            expect(rentsNoMachineLineOf({ round: 'a-round', },),).toBe('  a-round rents no machine: its prompt names no prefix',);
          },
        },),
      ],
    },),

    //endregion The lines the command prints
  ],
},);
