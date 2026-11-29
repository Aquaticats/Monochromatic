/**
 The one path the release smoke command was handed, and which way in named it.

 One and only one of the two ways in is given, because the checks are the same either way and a call that named both would
 not say which build it answered about. A call naming neither, both, an unknown option or a bare word is a misuse of the
 command and never an answer about a build, so it is refused before anything is started.
 */
import { parseArgs, } from 'node:util';

import { NativeReleaseSmokeUsageError, } from './native-release-smoke-error.ts';
import { caughtText, } from './native-release-smoke-run.ts';

//region The two ways in

/**
 Option naming the executable the build made, which is the release build's own way in.
 */
const binaryOption = 'binary';

/**
 Option naming a release archive to unpack and check, which is the evidence's way in.
 */
const archiveOption = 'archive';

/**
 Option naming the version this build must report, which is the release the job detected in `Cargo.toml`.
 */
const versionOption = 'version';

/**
 The two options, each naming one path.
 */
const inputOptions = {
  [binaryOption]: { type: 'string', },
  [archiveOption]: { type: 'string', },
  [versionOption]: { type: 'string', },
} as const;

/**
 How the command is called, printed by every refusal that reads the command line.
 */
const usage = `usage: native-release-smoke.ts (--${binaryOption} <path> | --${archiveOption} <path>) [--${versionOption} <release>]`;

/**
 One token the call was made of, read for the words that say which options it spelled.

 Node's own token type is not exported from `node:util`, so this is the part of it this command reads: the kind, the
 option's name and its value.
 */
type ParsedToken = {
  /**
   The token's kind: an option, a bare word, or the `--` that ends the options.
   */
  readonly kind: 'option' | 'positional' | 'option-terminator';
  /**
   The option's name, absent from the other kinds.
   */
  readonly name?: string;
  /**
   The option's value, absent from a boolean option and from the other kinds.
   */
  readonly value?: string | boolean;
};

/**
 Which of the two ways in the command was called by, and the path it named.
 */
export type SmokeInput =
  | {
    /**
     Marks the path of an executable the build made.
     */
    readonly kind: 'binary';
    /**
     The executable's path.
     */
    readonly path: string;
    /**
     The version this build must report, when the call named one.
     */
    readonly expectedVersion?: string;
  }
    | {
    /**
     Marks the path of a release archive to unpack.
     */
      readonly kind: 'archive';
    /**
     The archive's path.
     */
      readonly path: string;
    /**
     The version this build must report, when the call named one.
     */
      readonly expectedVersion?: string;
    };

//endregion

/**
 The words of one call, parsed, and every token the call was made of.

 @param argv - the words after the program's name

 @returns the value of each option, and every token

 @throws NativeReleaseSmokeUsageError when the call names an option this command does not know or a bare word

 @example
 ```ts
 parseWords({ argv: ['--binary', '/w/bin/monochromatic-git-policy-cli'] });
 ```
 */
function parseWords({ argv, }: { readonly argv: readonly string[]; },): {
  readonly values: Readonly<Record<string, unknown>>;
  readonly tokens: readonly ParsedToken[];
} {
  try {
    return parseArgs({
      args: [...argv,],
      options: inputOptions,
      allowPositionals: false,
      strict: true,
      tokens: true,
    },);
  }
  catch (error) {
    throw new NativeReleaseSmokeUsageError(
      `${caughtText({ caught: error, },)}\n${usage}`,
      { cause: error, },
    );
  }
}

/**
 The one path the command was handed, with the way in that named it.

 The words are read twice: `parseArgs` refuses an option this command does not know and holds the value of each one, and
 the tokens tell how many of the two ways in were named. A repeated option is a misuse as well, because `parseArgs` would
 otherwise keep the last one and silently answer about another build than the first path named.

 @param argv - the words after the program's name

 @returns the way in and its path

 @throws NativeReleaseSmokeUsageError when neither or both ways in were named, or an option this command does not know

 @example
 ```ts
 const input = commandLine(['--binary', '/w/bin/monochromatic-git-policy-cli']);
 ```
 */
export function commandLine(argv: readonly string[],): SmokeInput {
  /**
   The parsed words: the value of each option, and every token the call was made of.
   */
  const parsed = parseWords({ argv, },);
  /**
   Every option the call spelled.
   */
  const named = parsed.tokens
    .filter(function isOption(token: ParsedToken,) {
      return token.kind === 'option';
    },);
  /**
   The way in the call named, of the two it must name exactly one.
   */
  const waysIn = named.filter(function isWayIn(token: ParsedToken,) {
    return (token.name === binaryOption) || (token.name === archiveOption);
  },);
  /**
   The one way in the call named, when it named exactly one.
   */
  const [only,] = waysIn;
  if ((waysIn.length !== 1) || (only === undefined)) {
    throw new NativeReleaseSmokeUsageError(
      `name one of --${binaryOption} and --${archiveOption}, and one only\n${usage}`,
    );
  }
  /**
   Every version word the call spelled, which may be one at most.
   */
  const versions = named.filter(function isVersion(token: ParsedToken,) {
    return token.name === versionOption;
  },);
  if (versions.length > 1) {
    throw new NativeReleaseSmokeUsageError(
      `name --${versionOption} at most once\n${usage}`,
    );
  }
  /**
   The option's name, which a token of this kind always carries.
   */
  const optionName = only.name ?? '';
  /**
   The path the call gave the one way in it named.
   */
  const path = parsed.values[optionName];
  if ((typeof path) !== 'string') {
    throw new NativeReleaseSmokeUsageError(
      `--${optionName} needs a path, and this call named none\n${usage}`,
    );
  }
  /**
   The version the call named, when it named one.
   */
  const expectedVersion = parsed.values[versionOption];
  return {
    kind: optionName === binaryOption ? 'binary' : 'archive',
    path,
    ...((typeof expectedVersion) === 'string' ? { expectedVersion, } : {}),
  };
}
