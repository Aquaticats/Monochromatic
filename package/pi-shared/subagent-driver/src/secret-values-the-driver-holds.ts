/**
 The values the driver's own process holds: its credential-named environment, and the age identity that decrypts everything else.

 Pi's environment has the credential-named variables taken from it (`environment-without-credentials.ts`), so a command cannot
 inherit one; an ancestor process still holds them, which is exactly what a read of `/proc/<pid>/environ` from inside a run gets
 back. The identity is read for the same reason one step further: it is the one key that opens every value of the store.

 @module
 */

import { readOrdinaryFile, } from './read-ordinary-file.ts';
import { presenceOfPath, } from './what-the-operating-system-answered.ts';
import {
  defaultAgeIdentityLocations,
  resolveSopsIdentity,
  type SopsIdentity,
} from '@monochromatic-dev/env-local-json-core/ts/identity.ts';
import { carriesCredentialName, } from './environment-without-credentials.ts';
import {
  isMaskableValue,
  type SecretValue,
} from './secret-value-masking.ts';
import {
  type EnvironmentOfThisMachine,
  isKeptDespiteItsName,
  plainCauseOf,
} from './secret-values-in-the-files-of-this-machine.ts';

//region Constants

/**
 The shape an age secret key has, which is what an identity file holds.

 A regular expression is what finds a key in an identity file, whose only other lines are comments and blank ones. The pattern is
 one run of characters with no alternative and no nested quantifier, so matching a file is linear in its length.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- finding a key in an identity file needs a pattern; see the comment above.
const AGE_SECRET_KEY_PATTERN = /AGE-SECRET-KEY-1[A-Z0-9]+/gu;

/**
 The variables whose value names where a secret is kept rather than being the secret: a socket, an authority cookie or a
 configuration key's number. Masking one would hide an ordinary path or number from an agent and protect nothing, so the rule that
 arms a credential-named variable skips these by their names.

 The environment rule that keeps a variable from Pi altogether has its own allow list in `environment-without-credentials.ts`;
 this list is about masking only.
 */
const VARIABLES_WHOSE_VALUES_ARE_NOT_THE_SECRET: ReadonlySet<string> = new Set([
  'SSH_AUTH_SOCK',
  'ICEAUTHORITY',
  'XAUTHORITY',
  'GIT_AUTHOR_NAME',
  'STARSHIP_SESSION_KEY',
]);

/**
 The name endings that say a variable names a place a secret is kept in rather than the secret: a file, a folder, a path or a
 socket. A variable called `SOPS_AGE_KEY_FILE` holds the path of a key, and masking that path would hide an ordinary file name from
 an agent while protecting nothing.

 A credential whose name ends one of these ways is read from the file it names, by the source that owns that file, which is where
 its value is armed.
 */
const NAME_ENDINGS_THAT_NAME_A_PLACE: readonly string[] = [
  '_FILE',
  '_PATH',
  '_DIR',
  '_SOCK',
];

/**
 The name beginnings that say a variable names a Git configuration key rather than a secret.
 */
const NAME_BEGINNINGS_THAT_ARE_NOT_THE_SECRET: readonly string[] = [
  'GIT_CONFIG_KEY_',
];

/**
 Says whether a variable's own name says its value is not a secret, which is what the rule above is about.

 @param name - the variable's name

 @returns whether the name says the value is a place, or a Git configuration key
 */
function nameSaysTheValueIsNotASecret(name: string,): boolean {
  return VARIABLES_WHOSE_VALUES_ARE_NOT_THE_SECRET.has(name,)
    || NAME_ENDINGS_THAT_NAME_A_PLACE.some(function endsThatWay(ending,) {
      return name.endsWith(ending,);
    },)
    || NAME_BEGINNINGS_THAT_ARE_NOT_THE_SECRET.some(function beginsThatWay(beginning,) {
      return name.startsWith(beginning,);
    },);
}

//endregion Constants

//region The driver's environment

/**
 Reads the credential-named variables of the driver's own environment.

 A store variable's name is read here too when the environment already supplies it: the store reader answers no value for a name
 the environment holds, so that value is the one a command could read back from an ancestor's environment.

 @param environment - the driver's environment

 @param alsoTheseNames - names to include whatever they are spelled like, which is what a store declares

 @returns the values, named by their variable

 @example
 ```ts
 const values = valuesInTheEnvironment({ environment: process.env, alsoTheseNames: new Set(['DEEPSEEK_API_KEY']), },);
 ```
 */
export function valuesInTheEnvironment({
  environment,
  alsoTheseNames,
}: {
  readonly environment: EnvironmentOfThisMachine;
  readonly alsoTheseNames: ReadonlySet<string>;
},): readonly SecretValue[] {
  /**
   The values found.
   */
  const values: SecretValue[] = [];
  for (const [name, value,] of Object.entries(environment,)) {
    if ((typeof value) !== 'string') {
      continue;
    }
    if ((!carriesCredentialName({ name, },)) && (!alsoTheseNames.has(name,))) {
      continue;
    }
    if (!isMaskableValue(value,)) {
      continue;
    }
    // A name the store itself declares is a name whose value is a secret wherever it stands: the store says so, which is a stronger
    // statement than anything the name is spelled like. Only a name this code guesses at by its spelling is skipped by its spelling.
    if ((!alsoTheseNames.has(name,)) && ((isKeptDespiteItsName(name,)) || (nameSaysTheValueIsNotASecret(name,)))) {
      continue;
    }
    values.push({
      name,
      value,
    },);
  }
  return values;
}

//endregion The driver's environment

//region The age identity

/**
 What reading the decrypting key found.
 */
export type ValuesInTheAgeIdentity =
  | {
    readonly values: readonly SecretValue[];
    readonly source: string
  }
  // No identity is declared anywhere, which is a machine whose store this code would fail to read later, or none at all.
    | { readonly absent: true }
  // An identity was declared and cannot be read, which is a place a value stands that this code does not know.
    | {
      readonly unreadable: true;
      readonly cause: string
    };

/**
 Reads the key that decrypts the store, which is the one value that opens every other one.

 @param environment - the environment naming an identity

 @param home - the home folder the default identity file is in

 @returns the identity's keys, what the source is called, and why it could not be read when it could not

 @example
 ```ts
 const read = await valuesInTheAgeIdentity({ environment: process.env, home: '/home/a', },);
 ```
 */
export async function valuesInTheAgeIdentity({
  environment,
  home,
}: {
  readonly environment: EnvironmentOfThisMachine;
  readonly home: string;
},): Promise<ValuesInTheAgeIdentity> {
  /**
   The identity sops and the reader agree on, resolved by the reader that owns those rules.
   */
  const identity = await identityOfThisMachine({
    environment,
    home,
  },);
  if ('absent' in identity) {
    return { absent: true, };
  }
  if ('unreadable' in identity) {
    return {
      unreadable: true,
      cause: identity.cause,
    };
  }
  return valuesOfTheIdentity({ identity: identity.identity, },);
}

/**
 Resolves the identity sops and the reader agree on.

 @param environment - the environment naming an identity

 @param home - the home folder the default identity file is in

 @returns the identity, or why no candidate could be used
 */
async function identityOfThisMachine({
  environment,
  home,
}: {
  readonly environment: EnvironmentOfThisMachine;
  readonly home: string;
},): Promise<
  | { readonly identity: SopsIdentity }
    | { readonly absent: true }
    | {
      readonly unreadable: true;
      readonly cause: string
    }
  > {
  try {
    return { identity: await resolveSopsIdentity({
      env: environment,
      home,
    },), };
  }
  catch (error) {
    if (!Error.isError(error,)) {
      throw error;
    }
    /**
     Whether this machine declares an identity at all, by a variable or by its default file.
     */
    const declared = await identityIsDeclared({
      environment,
      home,
    },);
    // A machine that declares no identity has none to read: that is "not there", not "could not". One that declares an identity
    // this code cannot use, or whose default file could not be read, is a place a value stands that this code does not know.
    if ('couldNot' in declared) {
      return {
        unreadable: true,
        cause: declared.cause,
      };
    }
    return ('declared' in declared)
      ? {
        unreadable: true,
        cause: plainCauseOf(error,),
      }
      : { absent: true, };
  }
}

/**
 Says whether this machine declares an age identity, by one of the variables sops reads or by one of its default files.

 @param environment - the environment naming an identity

 @param home - the home folder the default files are in

 @returns whether an identity is declared at all

 @example
 ```ts
 const declared = identityIsDeclared({ environment: process.env, home: '/home/a', },);
 ```
 */
async function identityIsDeclared({
  environment,
  home,
}: {
  readonly environment: EnvironmentOfThisMachine;
  readonly home: string;
},): Promise<{ readonly declared: true } | { readonly absent: true } | {
  readonly couldNot: true;
  readonly cause: string
}> {
  /**
   Whether one of the variables an identity can be named by holds anything.
   */
  const named = [
    'SOPS_AGE_KEY_FILE',
    'SOPS_AGE_KEY',
  ].some(function isSet(name,) {
    /**
     The variable's value.
     */
    const value = environment[name];
    return ((typeof value) === 'string') && (value.trim() !== '');
  },);
  if (named) {
    return { declared: true, };
  }
  /**
   The preferred and legacy default identity files, in the order the reader tries them.
   */
  const {
    preferred: { path: preferredPath, },
    legacy: { path: legacyPath, },
  } = defaultAgeIdentityLocations({
    env: environment,
    home,
  },);
  /**
   Default identity paths in the order the reader tries them.
   */
  const identityPaths = [
    preferredPath,
    legacyPath,
  ];
  // The default file is the identity when it is there, even when it cannot be read: that is still a declaration, and one this code
  // could not read. It is asked about through the one place that tells absent from could-not.
  /* oxlint-disable eslint/no-await-in-loop -- one path at a time in the reader's own order, and the first identity found ends the search. */
  for (const path of identityPaths) {
    /**
     What the operating system answered about this default identity file.
     */
    const presence = await presenceOfPath({ path, },);
    if ('present' in presence) {
      return { declared: true, };
    }
    if ('couldNot' in presence) {
      return {
        couldNot: true,
        cause: presence.cause,
      };
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return { absent: true, };
}

/**
 Reads the keys an identity holds, which are the key material itself for an inline identity and the lines of an identity file for
 one that names a file.

 @param identity - the resolved identity

 @returns the keys, and what a marker names the source as
 */
async function valuesOfTheIdentity({ identity, }: { readonly identity: SopsIdentity },): Promise<
  | {
    readonly values: readonly SecretValue[];
    readonly source: string
  }
    | {
      readonly unreadable: true;
      readonly cause: string
    }
  > {
  /**
   What a marker names this identity as: the variable that named it, or the file it is kept in.
   */
  const source = (identity.kind === 'inline')
    ? `the age identity in ${identity.source}`
    : `the age identity in ${identity.value}`;
  if (identity.kind === 'inline') {
    return {
      source,
      values: isMaskableValue(identity.value,)
        ? [{
          name: source,
          value: identity.value,
        },]
        : [],
    };
  }
  try {
    /**
     The identity file's text.
     */
    const text = await readOrdinaryFile(identity.value,);
    return {
      source,
      values: [...text.matchAll(AGE_SECRET_KEY_PATTERN),].map(function toValue([key,],) {
        return {
          name: source,
          value: key,
        };
      },),
    };
  }
  catch (error) {
    return {
      unreadable: true,
      cause: plainCauseOf(error,),
    };
  }
}

//endregion The age identity
