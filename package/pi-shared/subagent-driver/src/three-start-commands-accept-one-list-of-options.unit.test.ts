/**
 The worktree launcher, the pool gate and the retrying start read the option words they share from one list, and each keeps only
 the options it alone takes beside its own parser. A shared option added there reaches all three; one added to a single parser's
 accepted options is caught here.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  MINIMUM_CPU_PERCENT_OF_A_RUN,
  NAME_OPTION,
  POOL_GATE_ONLY_OPTION_SPECS,
  POOL_GATE_OPTION_SPECS,
  PoolGateOptionsError,
  RETRY_START_OPTION_SPECS,
  RETRY_START_OWN_OPTION_SPECS,
  RetryStartOptionsError,
  SESSION_OF_OPTION,
  SHARED_START_OPTION_SPECS,
  WORKTREE_LAUNCHER_OPTION_SPECS,
  parsePoolGateOptions,
  parseRetryStartOptions,
  parseWorktreeLauncherOptions,
  unitCommandOf,
} from '../dist/final/node/index.mjs';

/**
 What one parser accepts, as far as the test writes a word for it.
 */
type OptionSpecLike = {
  /**
   Whether the option takes a value or is a flag.
   */
  readonly type: 'string' | 'boolean';
};

/**
 One start parser with the option specs it composes and the options it alone takes.

 The options it alone takes are read from the command's own exported list, so this case fails exactly when a parser accepts
 something outside the shared list and its own list.
 */
type StartParser = {
  /**
   The command's name in a test failure.
   */
  readonly name: string;

  /**
   The full option specs the parser hands its command line parser.
   */
  readonly specs: Readonly<Record<string, OptionSpecLike>>;

  /**
   The option names the command alone takes, beside the shared list.
   */
  readonly ownOptionNames: readonly string[];

  /**
   The words that satisfy the command's own required options.
   */
  readonly ownWords: readonly string[];

  /**
   Runs the parser on one command line.
   */
  readonly parse: (words: readonly string[]) => unknown;
};

/**
 Builds one word per option in a spec list, giving every value option a valid positive number drawn from the one constant that
 satisfies every positive-number check a start makes.

 @param specs - the option specs to write as words

 @param options - the option whose value differs from the rest, so each option's own case writes its own line

 @returns one word per option, in the specs' order

 @example
 ```ts
 const words = wordsOfOptions(SHARED_START_OPTION_SPECS, { varied: 'wall', });
 ```
 */
function wordsOfOptions(
  specs: Readonly<Record<string, OptionSpecLike>>,
  {
    varied,
  }: {
    readonly varied?: string;
  } = {},
): readonly string[] {
  return Object.entries(specs,).map(function wordOf([name, spec], index,) {
    if (spec.type === 'boolean') {
      return `--${name}`;
    }
    /**
     Whether this option is the case's own, whose value is one above the shared one.
     */
    const bump = (name === varied) ? 1 : 0;
    /**
     The valid value for this option, drawn from the shared constant.
     */
    const value = String(MINIMUM_CPU_PERCENT_OF_A_RUN + index + bump,);
    if (name.endsWith('-folder',)) {
      return `--${name}=/${value}`;
    }
    return `--${name}=${value}`;
  },);
}

const PARSERS: readonly StartParser[] = [
  {
    name: 'worktree launcher',
    specs: WORKTREE_LAUNCHER_OPTION_SPECS,
    ownOptionNames: [],
    ownWords: [],
    parse: function parseLauncher(words,) {
      return parseWorktreeLauncherOptions({
        commandLine: words,
        checkoutFolder: '/repo',
      },);
    },
  },
  {
    name: 'pool gate',
    specs: POOL_GATE_OPTION_SPECS,
    ownOptionNames: Object.keys(POOL_GATE_ONLY_OPTION_SPECS,),
    ownWords: [],
    parse: parsePoolGateOptions,
  },
  {
    name: 'retrying start',
    specs: RETRY_START_OPTION_SPECS,
    ownOptionNames: [
      ...Object.keys(POOL_GATE_ONLY_OPTION_SPECS,),
      ...Object.keys(RETRY_START_OWN_OPTION_SPECS,),
    ],
    ownWords: wordsOfOptions(RETRY_START_OWN_OPTION_SPECS,),
    parse: parseRetryStartOptions,
  },
];

await describe({
  name: '',
  children: [
    describe({
      name: 'the shared start option list',
      children: PARSERS.map(function sharedAcceptance(parser,) {
        return it({
          name: `${parser.name} accepts every option in the shared start list`,
          fn: async () => {
            const refused: string[] = [];
            for (const optionName of Object.keys(SHARED_START_OPTION_SPECS,)) {
              try {
                parser.parse([
                  ...wordsOfOptions(SHARED_START_OPTION_SPECS, { varied: optionName, }),
                  ...parser.ownWords,
                ],);
              }
              catch (error) {
                refused.push(`--${optionName}: ${String(error,)}`,);
              }
            }
            expect(refused,).toEqual([],);
          },
        },);
      },),
    },),
    describe({
      name: 'the options each command alone takes',
      children: [
        ...PARSERS.map(function acceptedOptionList(parser,) {
          return it({
            name: `${parser.name} accepts the shared start list plus only the options it alone takes`,
            fn: async () => {
              const expected = [
                ...Object.keys(SHARED_START_OPTION_SPECS,),
                ...parser.ownOptionNames,
              ].toSorted();
              expect(Object.keys(parser.specs,).toSorted(),).toEqual(expected,);
            },
          },);
        },),
        it({
          name: 'reads the last-stretch options at the worktree launcher and writes them onto the driver unit',
          fn: async () => {
            const lastStretchSeconds = 90;
            const reportReserveSeconds = 30;
            const options = parseWorktreeLauncherOptions({
              commandLine: [
                '--name=a',
                '--branch=b',
                '--prompt=p',
                '--cpu-percent=100',
                '--memory=1G',
                '--tasks=256',
                '--wall=600',
                `--last-stretch-seconds=${String(lastStretchSeconds,)}`,
                `--report-reserve-seconds=${String(reportReserveSeconds,)}`,
              ],
              checkoutFolder: '/repo',
            },);
            expect(options.lastStretchSeconds,).toBe(lastStretchSeconds,);
            expect(options.reportReserveSeconds,).toBe(reportReserveSeconds,);
            const unit = unitCommandOf({
              runName: 'a',
              cpuPercent: 100,
              memory: '1G',
              taskCount: 256,
              wallSeconds: 600,
              pathOfSession: '/bin',
              home: '~',
              node: '/bin/node',
              driverEntry: '/pkg/src/drive-pi-subagent.ts',
              runFolder: '/runs/a-1',
              workingFolder: '/work/a',
              promptFile: '/runs/prompt.md',
              scratchFolder: '~/temp/agent/a-scratch',
              provider: 'stand-in',
              model: 'stand-in-model',
              idleSeconds: 0,
              lastStretchSeconds: options.lastStretchSeconds,
              reportReserveSeconds: options.reportReserveSeconds,
              turnCap: 100,
              fileSystem: {
                foldersAUnitCannotWrite: ['/repo',],
                foldersAUnitMustWrite: ['/work/a',],
              },
            },);
            expect(unit.words,).toContain(`--last-stretch-seconds=${String(lastStretchSeconds,)}`,);
            expect(unit.words,).toContain(`--report-reserve-seconds=${String(reportReserveSeconds,)}`,);
          },
        },),
        it({
          name: 'keeps the pool gate taking an empty --session-of for its own refusal while the retrying start refuses it at the parser',
          fn: async () => {
            const nameWord = `${NAME_OPTION}${String(MINIMUM_CPU_PERCENT_OF_A_RUN,)}`;
            let gateRefusal: unknown;
            try {
              parsePoolGateOptions([nameWord, SESSION_OF_OPTION,],);
            }
            catch (error) {
              gateRefusal = error;
            }
            expect(gateRefusal,).toBeInstanceOf(PoolGateOptionsError,);
            expect(String(gateRefusal,),).toContain('names no run folder',);
            let retryRefusal: unknown;
            try {
              parseRetryStartOptions([
                ...wordsOfOptions(RETRY_START_OWN_OPTION_SPECS,),
                nameWord,
                SESSION_OF_OPTION,
              ],);
            }
            catch (error) {
              retryRefusal = error;
            }
            expect(retryRefusal,).toBeInstanceOf(RetryStartOptionsError,);
            expect(String(retryRefusal,),).toContain('--session-of needs a value',);
          },
        },),
      ],
    },),
  ],
},);
