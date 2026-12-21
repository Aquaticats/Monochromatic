/**
 The six steps one verification runs, what it refuses, and the two process-wide
 answers a plugin states to them.

 The fixtures this file imports are modules beside it, so the runner is exercised
 through the same dynamic import its callers use, and the process-wide cases run
 one at a time because they change what every other case in this file would read.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { withEnvironmentVariable, } from '@monochromatic-dev/test-harness-core/ts/process-state.ts';

import {
  PROCESS_STATE_HANDLINGS,
  UnexpectedRegistrationError,
  verifyBuiltExtension,
  type VerifyBuiltExtensionOptions,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 The one tool `modules-the-runner-imports/an-extension-that-registers-one-tool.ts`
 registers, which that module exports under the same name.
 */
const FIXTURE_TOOL_NAME = 'fixture_tool';

/**
 The extra tool `modules-the-runner-imports/an-extension-that-registers-two-tools.ts`
 registers beside the first.
 */
const FIXTURE_EXTRA_TOOL_NAME = 'fixture_extra_tool';

/**
 The command `modules-the-runner-imports/an-extension-that-registers-a-command-twice.ts`
 registers twice, which that module exports under the same name.
 */
const FIXTURE_TWICE_COMMAND_NAME = 'fixture_twice_command';

/**
 The named export the one-tool fixture carries beside its factory.
 */
const FIXTURE_HELPER_EXPORT = 'FIXTURE_HELPER';

/**
 One module's URL beside this test's own.
 */
function fixtureUrl(fileName: string,): string {
  return new URL(
    `modules-the-runner-imports/${fileName}`,
    import.meta.url,
  ).href;
}

/**
 What a verification states about the fixture that registers one tool.
 */
const ONE_TOOL_VERIFICATION: VerifyBuiltExtensionOptions = {
  subject: 'Fixture extension',
  builtExtensionUrl: fixtureUrl('an-extension-that-registers-one-tool.ts',),
  expectedRegistrations: [`tool:${FIXTURE_TOOL_NAME}`,],
  unexpectedRegistrations: 'accepted',
  processState: 'home-restored',
  host: {
    thinkingLevel: 'off',
  },
};

//endregion Fixtures

//region Reading a failure without a mutable local

/**
 What one verification threw, or nothing at all.

 @param run - the verification to run

 @returns the value it threw, or `NOTHING_THROWN`

 @example
 ```ts
 const thrown = await thrownBy(() => verifyBuiltExtension(options));
 ```
 */
async function thrownBy(run: () => Promise<unknown>,): Promise<unknown> {
  try {
    await run();
    return NOTHING_THROWN;
  }
  catch (error: unknown) {
    return error;
  }
}

/**
 The value `thrownBy()` answers when the run threw nothing.

 @example
 ```ts
 expect(thrown).toBe(NOTHING_THROWN);
 ```
 */
const NOTHING_THROWN = Symbol('the run threw nothing',);

//endregion Reading a failure without a mutable local

await describe({
  name: verifyBuiltExtension.name,
  // The runner installs a `HOME` and may change the working folder, which one case
  // here would otherwise change under another's run.
  concurrency: 1,
  children: [
    //region What an answered verification reports

    it({
      name: 'answers the subject and every registration the built extension made',
      fn: async function answersTheSubject() {
        /**
         What the verification proved.
         */
        const verified = await verifyBuiltExtension(ONE_TOOL_VERIFICATION,);

        expect(verified.message,).toBe(`Fixture extension verified: tool:${FIXTURE_TOOL_NAME}`,);
        expect(verified.registrations,).toEqual([`tool:${FIXTURE_TOOL_NAME}`,],);
      },
    },),

    it({
      name: 'names the exported helper a verification requires beside the factory',
      fn: async function answersARequiredExport() {
        /**
         What the verification proved with a named export required.
         */
        const verified = await verifyBuiltExtension({
          ...ONE_TOOL_VERIFICATION,
          requires: [FIXTURE_HELPER_EXPORT,],
        },);

        expect(verified.registrations,).toEqual([`tool:${FIXTURE_TOOL_NAME}`,],);
      },
    },),

    //endregion What an answered verification reports

    //region What it refuses

    it({
      name: 'refuses a registration the verification expected and the extension did not make',
      fn: async function refusesAMissingRegistration() {
        /**
         What the comparison threw.
         */
        const thrown = await thrownBy(() => verifyBuiltExtension({
          ...ONE_TOOL_VERIFICATION,
          expectedRegistrations: ['tool:a_tool_no_fixture_registers',],
        },),);

        expect(thrown,).toBeInstanceOf(UnexpectedRegistrationError,);
        expect((thrown as UnexpectedRegistrationError).missing,).toEqual(['tool:a_tool_no_fixture_registers',],);
        expect((thrown as UnexpectedRegistrationError).unexpected,).toEqual([],);
        expect((thrown as UnexpectedRegistrationError).message,).toBe(
          'Fixture extension missing tool:a_tool_no_fixture_registers',
        );
      },
    },),

    it({
      name: 'refuses a registration it did not expect when the plugin states that it refuses one',
      fn: async function refusesAnUnexpectedRegistration() {
        /**
         What the comparison threw.
         */
        const thrown = await thrownBy(() => verifyBuiltExtension({
          ...ONE_TOOL_VERIFICATION,
          builtExtensionUrl: fixtureUrl('an-extension-that-registers-two-tools.ts',),
          unexpectedRegistrations: 'refused',
        },),);

        expect(thrown,).toBeInstanceOf(UnexpectedRegistrationError,);
        expect((thrown as UnexpectedRegistrationError).missing,).toEqual([],);
        expect((thrown as UnexpectedRegistrationError).unexpected,).toEqual([`tool:${FIXTURE_EXTRA_TOOL_NAME}`,],);
        expect((thrown as UnexpectedRegistrationError).message,).toBe(
          `Fixture extension unexpected tool:${FIXTURE_EXTRA_TOOL_NAME}`,
        );
      },
    },),

    it({
      name: 'answers both lists in one failure when the extension registers something else than it should',
      fn: async function answersBothLists() {
        /**
         What the comparison threw.
         */
        const thrown = await thrownBy(() => verifyBuiltExtension({
          ...ONE_TOOL_VERIFICATION,
          builtExtensionUrl: fixtureUrl('an-extension-that-registers-two-tools.ts',),
          expectedRegistrations: ['tool:a_tool_no_fixture_registers',],
          unexpectedRegistrations: 'refused',
        },),);

        expect((thrown as UnexpectedRegistrationError).message,).toBe(
          'Fixture extension missing tool:a_tool_no_fixture_registers; '
            + `unexpected tool:${FIXTURE_TOOL_NAME}, tool:${FIXTURE_EXTRA_TOOL_NAME}`,
        );
      },
    },),

    it({
      name: 'refuses a name the extension registered twice when the verification expects it once',
      fn: async function refusesARegisteredTwiceName() {
        /**
         What the comparison threw.
         */
        const thrown = await thrownBy(() => verifyBuiltExtension({
          ...ONE_TOOL_VERIFICATION,
          builtExtensionUrl: fixtureUrl('an-extension-that-registers-a-command-twice.ts',),
          expectedRegistrations: [
            `tool:${FIXTURE_TOOL_NAME}`,
            `command:${FIXTURE_TWICE_COMMAND_NAME}`,
          ],
          unexpectedRegistrations: 'refused',
        },),);

        expect(thrown,).toBeInstanceOf(UnexpectedRegistrationError,);
        expect((thrown as UnexpectedRegistrationError).missing,).toEqual([],);
        expect((thrown as UnexpectedRegistrationError).unexpected,).toEqual([],);
        expect((thrown as UnexpectedRegistrationError).repeated,).toEqual([`command:${FIXTURE_TWICE_COMMAND_NAME}`,],);
        expect((thrown as UnexpectedRegistrationError).message,).toBe(
          `Fixture extension repeated command:${FIXTURE_TWICE_COMMAND_NAME}`,
        );
      },
    },),

    it({
      name: 'answers a name the verification expects twice when the extension registers it twice',
      fn: async function acceptsAnExpectedTwiceName() {
        /**
         What the verification proved, naming the command once per registration.
         */
        const verified = await verifyBuiltExtension({
          ...ONE_TOOL_VERIFICATION,
          builtExtensionUrl: fixtureUrl('an-extension-that-registers-a-command-twice.ts',),
          expectedRegistrations: [
            `tool:${FIXTURE_TOOL_NAME}`,
            `command:${FIXTURE_TWICE_COMMAND_NAME}`,
            `command:${FIXTURE_TWICE_COMMAND_NAME}`,
          ],
          unexpectedRegistrations: 'refused',
        },);

        expect(verified.registrations,).toEqual([
          `tool:${FIXTURE_TOOL_NAME}`,
          `command:${FIXTURE_TWICE_COMMAND_NAME}`,
          `command:${FIXTURE_TWICE_COMMAND_NAME}`,
        ],);
      },
    },),

    it({
      name: 'accepts a registration it did not expect when the plugin states that it accepts one',
      fn: async function acceptsAnUnexpectedRegistration() {
        /**
         What the verification proved, naming the extra registration.
         */
        const verified = await verifyBuiltExtension({
          ...ONE_TOOL_VERIFICATION,
          builtExtensionUrl: fixtureUrl('an-extension-that-registers-two-tools.ts',),
        },);

        expect(verified.registrations,).toEqual([
          `tool:${FIXTURE_TOOL_NAME}`,
          `tool:${FIXTURE_EXTRA_TOOL_NAME}`,
        ],);
      },
    },),

    it({
      name: 'refuses a built module that exports no extension factory',
      fn: async function refusesANonExtension() {
        /**
         What the import check threw.
         */
        const thrown = await thrownBy(() => verifyBuiltExtension({
          ...ONE_TOOL_VERIFICATION,
          builtExtensionUrl: fixtureUrl('a-module-that-is-no-extension.ts',),
        },),);

        expect((thrown as Error).message,).toBe(
          'the built module of Fixture extension does not export a default extension factory',
        );
      },
    },),

    it({
      name: 'refuses a built module that lacks a named export the plugin required',
      fn: async function refusesAMissingExport() {
        /**
         What the export check threw.
         */
        const thrown = await thrownBy(() => verifyBuiltExtension({
          ...ONE_TOOL_VERIFICATION,
          requires: ['registerNothingAtAll',],
        },),);

        expect((thrown as Error).message,).toBe(
          'the built module of Fixture extension exports no function for registerNothingAtAll',
        );
      },
    },),

    //endregion What it refuses

    //region What the plugin checks after its factory returned

    it({
      name: 'gives the plugin its own further checks the host, the module and the registrations',
      fn: async function givesTheOutcome() {
        /**
         Tool names the further check read from the host.
         */
        const read: string[] = [];

        await verifyBuiltExtension({
          ...ONE_TOOL_VERIFICATION,
          afterRegistration: async function readsTheHost(context,) {
            read.push(...context.host.tools().map(function nameOf(tool,) {
              return tool.name;
            },),);
            expect(context.registrations,).toEqual([`tool:${FIXTURE_TOOL_NAME}`,],);
            expect(context.module,).toHaveProperty('default',);
          },
        },);

        expect(read,).toEqual([FIXTURE_TOOL_NAME,],);
      },
    },),

    it({
      name: 'fails the verification when the further check of the plugin rejects',
      fn: async function failsOnARejectingCheck() {
        /**
         What the further check raised.
         */
        const thrown = await thrownBy(() => verifyBuiltExtension({
          ...ONE_TOOL_VERIFICATION,
          afterRegistration: async function refuses() {
            throw new Error('the tool schema carries no question parameter',);
          },
        },),);

        expect((thrown as Error).message,).toBe('the tool schema carries no question parameter',);
      },
    },),

    //endregion What the plugin checks after its factory returned

    //region What it leaves of the process-wide state it changed

    it({
      name: 'isolates HOME and the Pi profile and restores both after checking an extension',
      fn: async function restoresHome() {
        /**
         This synthetic override would lead an extension outside the temporary home.
         */
        const other = 'other-agent-directory';
        using _profile = withEnvironmentVariable({ name: 'PI_CODING_AGENT_DIR', value: other, },);
        /**
         `HOME` as this case found it.
         */
        const homeBefore = process.env.HOME;
        /**
         Working folder as this case found it.
         */
        const folderBefore = process.cwd();
        /**
         Folders the verification ran under.
         */
        const homesDuring: string[] = [];

        await verifyBuiltExtension({
          ...ONE_TOOL_VERIFICATION,
          afterRegistration: async function recordsHome() {
            expect(process.env.PI_CODING_AGENT_DIR,).toBeUndefined();
            homesDuring.push(process.env.HOME ?? 'HOME was unset',);
          },
        },);

        expect(process.env.PI_CODING_AGENT_DIR,).toBe(other,);
        expect(homesDuring,).toHaveLength(1,);
        expect(homesDuring[0],).not.toBe(homeBefore,);
        expect(process.env.HOME,).toBe(homeBefore,);
        expect(process.cwd(),).toBe(folderBefore,);
      },
    },),

    it({
      name: 'leaves HOME and the working folder alone when the plugin states that it changes neither',
      fn: async function leavesProcessStateAlone() {
        /**
         `HOME` as this case found it.
         */
        const homeBefore = process.env.HOME;
        /**
         Working folder as this case found it.
         */
        const folderBefore = process.cwd();
        /**
         `HOME` and the working folder the verification read while it ran.
         */
        const seen: string[] = [];

        await verifyBuiltExtension({
          ...ONE_TOOL_VERIFICATION,
          processState: 'unchanged',
          afterRegistration: async function recordsProcessState() {
            seen.push(
              process.env.HOME ?? 'HOME was unset',
              process.cwd(),
            );
          },
        },);

        expect(seen,).toEqual([
          homeBefore ?? 'HOME was unset',
          folderBefore,
        ],);
        expect(process.env.HOME,).toBe(homeBefore,);
        expect(process.cwd(),).toBe(folderBefore,);
      },
    },),

    it({
      name: 'leaves HOME and the working folder as it found them whatever state the plugin states',
      fn: async function leavesProcessStateAsFound() {
        /**
         `HOME` as this case found it, put back after every run.
         */
        const homeBefore = process.env.HOME;
        /**
         Working folder as this case found it, put back after every run.
         */
        const folderBefore = process.cwd();

        for (const processState of PROCESS_STATE_HANDLINGS) {
          // A run that fails must leave this suite where it found it: a value that
          // leaves the working folder in the throwaway folder would otherwise hand
          // every later case a folder this one made.
          using _putBack = {
            [Symbol.dispose]: function putBackProcessState(): void {
              process.chdir(folderBefore,);
              if (homeBefore === undefined)
                Reflect.deleteProperty(
                  process.env,
                  'HOME',
                );
              else
                process.env.HOME = homeBefore;
            },
          };

          // oxlint-disable-next-line no-await-in-loop -- Each run puts back the HOME it found, so a run started beside another would restore the other's state; `lint-boundaries.md` says why.
          await verifyBuiltExtension({
            ...ONE_TOOL_VERIFICATION,
            processState,
          },);

          /**
           `HOME` this run left, named by the state the run stated.
           */
          const homeLeft = `${processState}: HOME ${process.env.HOME ?? 'was unset'}`;
          /**
           Working folder this run left, named by the state the run stated.
           */
          const folderLeft = `${processState}: folder ${process.cwd()}`;

          // The state is part of each line, so a run that leaves the process
          // changed fails naming the value it stated.
          expect(homeLeft,).toBe(`${processState}: HOME ${homeBefore ?? 'was unset'}`,);
          expect(folderLeft,).toBe(`${processState}: folder ${folderBefore}`,);
        }
      },
    },),

    it({
      name: 'removes HOME again when the verification found none set',
      fn: async function removesHome() {
        /**
         `HOME` as this case found it, put back once the assertions ran.
         */
        const homeBefore = process.env.HOME;
        Reflect.deleteProperty(
          process.env,
          'HOME',
        );

        await verifyBuiltExtension(ONE_TOOL_VERIFICATION,);

        expect(process.env.HOME,).toBeUndefined();
        if (homeBefore !== undefined)
          process.env.HOME = homeBefore;
      },
    },),

    //endregion What it leaves of the process-wide state it changed
  ],
},);
