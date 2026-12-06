/**
 The verification runner: import a built extension, call its factory against one
 fake host, and answer for what it registered.

 Twelve packages carried their own `verifyBuiltExtension` on 2026-12-01, the same
 six steps each time: make a throwaway `HOME`, import the built file, check the
 module shape, build a fake api, call the factory, and compare the registrations
 against an expected list. The copies drifted in what they proved, so this file
 keeps the six steps and takes every difference as an option the caller states.

 @module
 */

import {
  isExtensionModule,
  missingRequiredExports,
  type RequiredExports,
} from './extension-module.ts';
import { createFakeExtensionHost, } from './fake-extension-host.ts';
import { installProcessState, } from './the-process-state-a-verification-changes.ts';
import type {
  FakeExtensionHost,
  FakeExtensionHostOptions,
} from './what-a-plugin-states-about-its-host.ts';
import type {
  ProcessStateHandling,
  UnexpectedRegistrationHandling,
} from './policy.ts';

//region What a verification states about itself

/**
 Everything one plugin's verification states about its own built extension.

 @example
 ```ts
 const options: VerifyBuiltExtensionOptions = {
   subject: 'Advisor extension',
   builtExtensionUrl: new URL('../dist/final/node/index.mjs', import.meta.url).href,
   expectedRegistrations: ['tool:advisor'],
   unexpectedRegistrations: 'accepted',
   processState: 'home-restored',
   host: { recordsProviderAs: 'name-or-provider-id', thinkingLevel: 'off' },
 };
 ```
 */
export type VerifyBuiltExtensionOptions = {
  /**
   What the built extension is, named by the answer and by every failure.
   */
  readonly subject: string;
  /**
   URL of the built file Pi loads, as the plugin's own build wrote it.
   */
  readonly builtExtensionUrl: string;
  /**
   Registration names the built extension must record.
   */
  readonly expectedRegistrations: readonly string[];
  /**
   What the verification does with a registration it did not expect.
   */
  readonly unexpectedRegistrations: UnexpectedRegistrationHandling;
  /**
   What the verification leaves of the process-wide state it changed.
   */
  readonly processState: ProcessStateHandling;
  /**
   What the fake host is told about points no shared behaviour can decide.
   */
  readonly host: FakeExtensionHostOptions;
  /**
   Named exports the built module must carry beside its factory.
   */
  readonly requires?: RequiredExports;
  /**
   Further checks the plugin runs once its factory returned, given the host it
   registered against and the module the build wrote.

   This is where a verification drives a handler it captured, reads a tool's
   parameter schema, or checks an artifact beside the built module; a rejection
   here fails the verification.
   */
  readonly afterRegistration?: (context: RegistrationOutcome,) => Promise<void>;
};

/**
 What a plugin's own further checks are given.

 @example
 ```ts
 const outcome: RegistrationOutcome = { host, module, registrations };
 ```
 */
export type RegistrationOutcome = {
  /**
   Host the built extension registered against.
   */
  readonly host: FakeExtensionHost;
  /**
   Namespace the built module was imported as.
   */
  readonly module: unknown;
  /**
   Registrations the built extension made, in the order it made them.
   */
  readonly registrations: readonly string[];
};

/**
 What one verification proved.

 @example
 ```ts
 const answer: VerifiedExtension = { message: 'Advisor extension verified: tool:advisor', registrations: ['tool:advisor'] };
 ```
 */
export type VerifiedExtension = {
  /**
   Line the task prints, naming every registration the built extension made.
   */
  readonly message: string;
  /**
   The registration list the verification compared against its expectation.
   */
  readonly registrations: readonly string[];
};

//endregion What a verification states about itself

//region What a verification can find wrong

/**
 Thrown when a built extension registers something its verification did not
 expect, or nothing it did.

 One error for the three directions, because a reader of a failed task wants them
 in one place, and because the packages of 2026-12-01 worded each as one line
 naming the names.

 The third direction is a count: a name the verification stated once and the
 extension registered twice is neither missing nor unexpected by name, so it is
 named in the `repeated` clause, once for each registration beyond the count the
 verification stated.

 @example
 ```ts
 throw new UnexpectedRegistrationError({ subject: 'Advisor extension', missing: [], unexpected: ['tool:extra'], repeated: [] });
 ```
 */
export class UnexpectedRegistrationError extends Error {
  /**
   Registrations the verification expected and the extension did not make.
   */
  readonly missing: readonly string[];
  /**
   Registrations the extension made and the verification did not expect.
   */
  readonly unexpected: readonly string[];
  /**
   Registrations the extension made more often than the verification stated, one
   entry for each registration beyond the count the verification stated.
   */
  readonly repeated: readonly string[];

  /**
   Builds the diagnostic a failed comparison throws.

   @param options - the subject, and the three lists the failure names
   */
  constructor(
    options: {
      /**
       What the built extension is, as the failure names it.
       */
      readonly subject: string;
      /**
       Registrations the verification expected and the extension did not make.
       */
      readonly missing: readonly string[];
      /**
       Registrations the extension made and the verification did not expect.
       */
      readonly unexpected: readonly string[];
      /**
       Registrations the extension made more often than the verification stated.
       */
      readonly repeated: readonly string[];
    },
  ) {
    /**
     One clause per failure, in the order a reader mends them.
     */
    const clauses = [
      ...options.missing
        .length
        === 0 ? [] : [`missing ${options.missing
          .join(', ',)}`,],
      ...options.unexpected
        .length
        === 0 ? [] : [`unexpected ${options.unexpected
          .join(', ',)}`,],
      ...options.repeated
        .length
        === 0 ? [] : [`repeated ${options.repeated
          .join(', ',)}`,],
    ];
    super(`${options.subject} ${clauses.join('; ',)}`,);
    this.name = 'UnexpectedRegistrationError';
    this.missing = options.missing;
    this.unexpected = options.unexpected;
    this.repeated = options.repeated;
  }
}

//endregion What a verification can find wrong

//region Comparing registrations as counts

/**
 Counts how many times each registration name occurs in a list.

 A verification's expectation and the extension's registrations are both
 counted, because asking whether a name is present answers nothing about a name
 registered twice: two handlers on one event, or a command registered again by a
 factory that ran its registration block twice.

 @param names - registration names, in the order they were stated or made

 @returns one count per name, in the order each name first appears

 @example
 ```ts
 occurrencesByName(['tool:a', 'tool:a', 'tool:b']).get('tool:a'); // 2
 ```
 */
function occurrencesByName(names: readonly string[],): ReadonlyMap<string, number> {
  /**
   Counts gathered so far, in first-appearance order.
   */
  const counts = new Map<string, number>();
  for (const name of names)
    counts.set(
      name,
      (counts.get(name,)
        ?? 0) + 1,
    );
  return counts;
}

/**
 Answers a registration name once for each occurrence a difference asks for.

 @param name - registration name to name

 @param times - how many occurrences the difference is, zero or less for none

 @returns the name repeated `times` times, or nothing when the difference is not
 a surplus

 @example
 ```ts
 namesRepeated({ name: 'tool:a', times: 2 }); // ['tool:a', 'tool:a']
 ```
 */
function namesRepeated(
  {
    name,
    times,
  }: {
    readonly name: string;
    readonly times: number;
  },
): readonly string[] {
  /**
   One entry per occurrence the difference names.
   */
  const entries: string[] = [];
  for (let occurrence = 0; occurrence < times; occurrence++)
    entries.push(name,);
  return entries;
}

//endregion Comparing registrations as counts

//region The runner

/**
 Runs one verification of a built extension and answers what it registered.

 @param options - what the verification states about its own extension

 @returns the line the task prints and the registrations behind it

 @throws when the built module is not an extension, when an export the plugin's
 package promises is missing, when an expected registration is missing, when the
 extension registers one the verification refuses, or when it registers a name
 more often than the verification states it

 @example
 ```ts
 const { message } = await verifyBuiltExtension({
   subject: 'Advisor extension',
   builtExtensionUrl: new URL('../dist/final/node/index.mjs', import.meta.url).href,
   expectedRegistrations: ['tool:advisor'],
   unexpectedRegistrations: 'accepted',
   processState: 'home-restored',
   host: { recordsProviderAs: 'name-or-provider-id', thinkingLevel: 'off' },
 });
 console.log(message);
 ```
 */
export async function verifyBuiltExtension(
  options: VerifyBuiltExtensionOptions,
): Promise<VerifiedExtension> {
  if (options.processState === 'unchanged')
    return runAgainstTheHost(options,);

  /**
   Throwaway `HOME` the verification runs under, disposed with what the plugin stated.
   */
  using _state = await installProcessState({
    prefix: `extension-verification-of-${options.subject
      .replaceAll(
        ' ',
        '-',
      )}-`,
    processState: options.processState,
  },);

  // Awaited here, so the throwaway `HOME` outlives the work this scope installs
  // it for: a `using` scope ends when an async function returns, and a promise
  // it only hands back would settle after the disposal.
  return await runAgainstTheHost(options,);
}

/**
 Imports the built extension, calls its factory against the fake host, and
 compares what it registered.

 @param options - what the verification states about its own extension

 @returns the line the task prints and the registrations behind it

 @throws when the built module is not an extension, when an export the plugin's
 package promises is missing, when an expected registration is missing, when the
 extension registers one the verification refuses, or when it registers a name
 more often than the verification states it

 @example
 ```ts
 await runAgainstTheHost(options);
 ```
 */
async function runAgainstTheHost(
  options: VerifyBuiltExtensionOptions,
): Promise<VerifiedExtension> {
  /**
   Namespace the built file Pi loads answers with.
   */
  const imported: unknown = await import(options.builtExtensionUrl);
  if (!isExtensionModule(imported,)) {
    throw new Error(
      `the built module of ${options.subject} does not export a default extension factory`,
    );
  }

  /**
   Exports the plugin's package promises that the built module does not answer.
   */
  const missingExports = missingRequiredExports({
    value: imported,
    requires: options.requires ?? [],
  },);
  if (missingExports.length > 0) {
    throw new Error(
      `the built module of ${options.subject} exports no function for ${missingExports.join(', ',)}`,
    );
  }

  /**
   Fake host the built extension registers against.
   */
  const host = createFakeExtensionHost(options.host,);
  await imported.default(host.api,);

  /**
   Registrations the built extension made, in the order it made them.
   */
  const registrations = host.registrations();
  /**
   How many times the verification states each registration name.
   */
  const expectedCounts = occurrencesByName(options.expectedRegistrations,);
  /**
   How many times the built extension registered each name.
   */
  const registeredCounts = occurrencesByName(registrations,);
  /**
   Registrations the verification expected and the extension did not make, once
   for each one it is short.
   */
  const missing: string[] = [];
  for (const [
    name,
    expectedCount,
  ] of expectedCounts) {
    missing.push(...namesRepeated({
      name,
      times: expectedCount - (registeredCounts.get(name,)
        ?? 0),
    },),);
  }
  /**
   Registrations the extension made and the verification did not expect, once for
   each one it made.
   */
  const unexpected: string[] = [];
  if (options.unexpectedRegistrations === 'refused') {
    for (const [
      name,
      registeredCount,
    ] of registeredCounts) {
      if (expectedCounts.has(name,))
        continue;
      unexpected.push(...namesRepeated({
        name,
        times: registeredCount,
      },),);
    }
  }
  /**
   Registrations the extension made more often than the verification states, once
   for each registration beyond the stated count.
   */
  const repeated: string[] = [];
  for (const [
    name,
    expectedCount,
  ] of expectedCounts) {
    repeated.push(...namesRepeated({
      name,
      times: (registeredCounts.get(name,)
        ?? 0) - expectedCount,
    },),);
  }
  /**
   Whether the comparison found anything the verification refuses.
   */
  const refused = (missing.length > 0)
    || (unexpected.length > 0)
    || (repeated.length > 0);
  if (refused) {
    throw new UnexpectedRegistrationError({
      subject: options.subject,
      missing,
      unexpected,
      repeated,
    },);
  }

  await options.afterRegistration?.({
    host,
    module: imported,
    registrations,
  },);

  return {
    message: `${options.subject} verified: ${registrations.join(', ',)}`,
    registrations,
  };
}

//endregion The runner
