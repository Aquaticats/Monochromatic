/**
 Decides whether a Pants command line asks `export-codegen` to run targets whose BUILD kinds cannot generate codegen
 files, and words the refusal for the Pants command launcher.

 The installed Pants 2.34.0 `pants/backend/codegen/export_codegen_goal.py` logs `No codegen files/targets matched` and
 returns exit code 0 when every named target has no codegen source, and it exposes no option for that warning. A
 `run_shell_command` target is the common case: `run` runs it and `export-codegen` skips it.

 @module
 */

import {
  NO_TARGET_KIND,
  pantsTargetKindOfAddress,
} from './pants-target-kind-of-build.ts';

//region Constants

/**
 Pants goal that runs codegen sources and warns with exit 0 when every named target has none.
 */
const EXPORT_CODEGEN_GOAL = 'export-codegen';

/**
 Exit status of a command the launcher refuses.
 */
export const REFUSAL_EXIT_CODE = 2;

/**
 Answer of {@link pantsCommandRefusalOf} when Pants should receive the command unchanged.
 */
export const NO_REFUSAL: unique symbol = Symbol('the command reaches Pants unchanged',);

/**
 Target kinds the installed Pants 2.34.0 `export-codegen` goal accepts, taken from the target types its warning names:
 `adhoc_tool, experimental_wrap_as_resources, file, package_shell_command, resource, shell_command,
 test_shell_command`. A concrete target whose kind is outside this set has no codegen source for that goal.
 */
export const EXPORT_CODEGEN_KINDS: ReadonlySet<string> = new Set([
  'adhoc_tool',
  'experimental_wrap_as_resources',
  'file',
  'package_shell_command',
  'resource',
  'shell_command',
  'test_shell_command',
],);

/**
 Target kinds the installed Pants 2.34.0 `run` goal accepts, from its `NoApplicableTargetsException`.
 */
const RUN_KINDS: ReadonlySet<string> = new Set([
  'package_shell_command',
  'run_shell_command',
  'shell_command',
  'system_binary',
  'test_shell_command',
],);

/**
 Separator between Pants goals and words forwarded to the chosen target.
 */
const PASSTHROUGH_SEPARATOR = '--';

/**
 Environment variable naming the real Pants program when PATH search cannot tell it apart from the launcher.
 */
export const REAL_PANTS_PROGRAM_VARIABLE = 'PANTS_REAL_PROGRAM';

/**
 Characters allowed in a concrete Pants target address.
 */
const ADDRESS_CHARACTERS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_./:-';

//endregion Constants

//region Reading the command line

/**
 Position of the `export-codegen` goal in a Pants argument vector.

 @param words - arguments passed to Pants

 @returns the goal's index, or -1 when no `export-codegen` goal stands before the passthrough separator
 */
function exportCodegenGoalIndex(words: readonly string[],): number {
  for (let index = 0; index < words.length; index += 1) {
    /**
     Word at the current position.
     */
    const word = words[index] ?? '';
    if (word === PASSTHROUGH_SEPARATOR) return -1;
    if (word === EXPORT_CODEGEN_GOAL) return index;
  }
  return -1;
}

/**
 Whether one word is a concrete Pants target address.

 @param word - candidate word

 @returns true when the word names one target and no glob or override
 */
function isConcreteAddress(word: string,): boolean {
  if ((!word.startsWith('//',)) || word.includes('...',)) return false;
  /**
   Position of the colon between package path and target name.
   */
  const colonAt = word.indexOf(
    ':',
    2,
  );
  if ((colonAt === (-1)) || (colonAt === (word.length - 1))) return false;
  for (const character of word) {
    if (!ADDRESS_CHARACTERS.includes(character,)) return false;
  }
  return true;
}

/**
 Concrete target addresses named after the `export-codegen` goal.

 @param words - arguments passed to Pants

 @param goalIndex - index of the `export-codegen` goal

 @returns every concrete address before the passthrough separator
 */
function concreteTargetAddressesOf({
  goalIndex,
  words,
}: {
  readonly goalIndex: number;
  readonly words: readonly string[];
},): readonly string[] {
  /**
   Addresses found after the goal.
   */
  const addresses: string[] = [];
  for (let index = goalIndex + 1; index < words.length; index += 1) {
    /**
     Word at the current position.
     */
    const word = words[index] ?? '';
    if (word === PASSTHROUGH_SEPARATOR) break;
    if (isConcreteAddress(word,)) addresses.push(word,);
  }
  return addresses;
}

/**
 Words forwarded to the target after the passthrough separator.

 @param words - arguments passed to Pants

 @returns words after the first `--`, empty when there is none
 */
function passthroughWordsOf(words: readonly string[],): readonly string[] {
  /**
   Index of the passthrough separator.
   */
  const separatorIndex = words.indexOf(PASSTHROUGH_SEPARATOR,);
  return separatorIndex === (-1) ? [] : words.slice(separatorIndex + 1,);
}

//endregion Reading the command line

//region Refusing an unmatched goal

/**
 Working command that runs one target the `run` goal accepts.

 @param address - target address the caller named

 @param passthrough - words the caller forwarded after `--`

 @returns `pants run` command with the repository's usual daemon-free option and any forwarded words
 */
function runnableCommandOf({
  address,
  passthrough,
}: {
  readonly address: string;
  readonly passthrough: readonly string[];
},): string {
  /**
   Command with the `run` goal and the repository's usual daemon-free option.
   */
  const base = `pants --no-pantsd run ${address}`;
  return passthrough.length === 0 ? base : `${base} -- ${passthrough.join(' ',)}`;
}

/**
 Diagnosis for one target whose kind `export-codegen` does not run.

 @param address - target address the caller named

 @param kind - target kind its BUILD file declares

 @param passthrough - words the caller forwarded after `--`

 @returns the refusal lines for that target
 */
function refusalOfTarget({
  address,
  kind,
  passthrough,
}: {
  readonly address: string;
  readonly kind: string;
  readonly passthrough: readonly string[];
},): string {
  /**
   Lines of the diagnosis.
   */
  const lines = [
    `pants: \`export-codegen\` would run nothing for ${address}: its BUILD kind is \`${kind}\`, which has no codegen source, so Pants would print "[WARN] No codegen files/targets matched." and exit 0.`,
  ];
  if (RUN_KINDS.has(kind,)) {
    lines.push(`Run it with: ${runnableCommandOf({
      address,
      passthrough,
    },)}`);
  }
  else lines.push('Name a target whose BUILD kind generates codegen files, or run the target with the goal that accepts its kind.',);
  return lines.join('\n',);
}

/**
 Refusal message for a Pants command line that asks `export-codegen` to run targets whose kinds cannot generate
 codegen files, or {@link NO_REFUSAL} when the command should reach Pants unchanged.

 @param words - arguments passed to Pants

 @param repositoryRoot - repository root holding `pants.toml`

 @returns the refusal message, or {@link NO_REFUSAL} when Pants should receive the command

 @example
 ```ts
 pantsCommandRefusalOf({
   words: ['--no-pantsd', 'export-codegen', '//package/monorepo-task/core-exec:lint.oxlint'],
   repositoryRoot: '/repo',
 });
 // 'pants: `export-codegen` would run nothing for //package/monorepo-task/core-exec:lint.oxlint: ...
 ```
 */
export function pantsCommandRefusalOf({
  repositoryRoot,
  words,
}: {
  readonly repositoryRoot: string;
  readonly words: readonly string[];
},): string | typeof NO_REFUSAL {
  /**
   Position of the `export-codegen` goal.
   */
  const goalIndex = exportCodegenGoalIndex(words,);
  if (goalIndex === (-1)) return NO_REFUSAL;
  /**
   Concrete target addresses the command names.
   */
  const addresses = concreteTargetAddressesOf({
    goalIndex,
    words,
  },);
  if (addresses.length === 0) return NO_REFUSAL;
  /**
   Words forwarded after `--`.
   */
  const passthrough = passthroughWordsOf(words,);
  /**
   Diagnoses for the targets whose kind the goal cannot run.
   */
  const refusals: string[] = [];
  for (const address of addresses) {
    /**
     Kind the target's committed BUILD file declares.
     */
    const kind = pantsTargetKindOfAddress({
      address,
      repositoryRoot,
    },);
    if (kind === NO_TARGET_KIND) continue;
    if (EXPORT_CODEGEN_KINDS.has(kind,)) continue;
    refusals.push(refusalOfTarget({
      address,
      kind,
      passthrough,
    },),);
  }
  return refusals.length === 0 ? NO_REFUSAL : refusals.join('\n',);
}

//endregion Refusing an unmatched goal
