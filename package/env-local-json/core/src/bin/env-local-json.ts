#!/usr/bin/env node
/**
 `env-local-json edit <file>` runs `sops edit` with the identity resolved by
 the same precedence as the reader, instead of a hardcoded identity path.
 `env-local-json migrate-age-identity` copies the legacy mise age identity to
 the monochromatic-dev configuration directory, keeping the old copy.

 Exit codes follow sops for `edit`: the editor/sops status is passed through,
 argument errors exit 2, and identity or tooling failures exit 1.
 */

import { homedir, } from 'node:os';

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

import {
  EnvLocalJsonAgeIdentityMigrationError,
  EnvLocalJsonMissingIdentityError,
  EnvLocalJsonSopsMissingError,
} from '../errors.ts';
import {
  buildSopsChildEnv,
  resolveSopsIdentity,
} from '../identity.ts';
import { migrateAgeIdentity, } from '../migrate-age-identity.ts';
import { resolveSopsExecutable, } from '../sops-executable.ts';
import { runSopsEdit, } from '../sops.ts';

//region Constants

/**
 Usage text shown for malformed invocations.
 */
const USAGE = `usage: env-local-json edit <file>
       env-local-json migrate-age-identity

edit: edit the sops/age-encrypted environment store in <file>.
The decryption identity is resolved from SOPS_AGE_KEY_FILE, SOPS_AGE_KEY,
then the monochromatic-dev configuration directory's age.txt, falling back to
the legacy mise directory's age.txt when the new file is missing.

migrate-age-identity: copy the legacy mise age identity to the
monochromatic-dev configuration directory, preserving its mode and leaving
the old file in place for rollback.`;

/**
 Exit status for malformed command-line usage.
 */
const USAGE_EXIT_CODE = 2;

/**
 Exit status for identity, tooling, or subprocess failures.
 */
const FAILURE_EXIT_CODE = 1;

//endregion Constants

//region Entry point

/**
 Runs the CLI for one argument vector.

 @param argv - arguments after the executable and script name

 @returns process exit status to pass through

 @example
 ```ts
 await main({ argv: ['edit', '.env.local.json'] });
 ```
 */
async function main({ argv, }: { readonly argv: readonly string[]; },): Promise<number> {
  /**
   Subcommand name and following arguments from the argument vector.
   */
  const [command, ...rest] = argv;

  if (command === 'migrate-age-identity') {
    if (rest.length > 0) {
      console.error(USAGE,);
      return USAGE_EXIT_CODE;
    }
    try {
      /**
       What the identity migration did, naming paths only.
       */
      const outcome = await migrateAgeIdentity({
        env: process.env,
        home: homedir(),
      },);
      if (outcome.status === 'copied') {
        console.log(
          `copied the age identity from ${outcome.from} to ${outcome.to}; the old copy was left in place for rollback`,
        );
        return 0;
      }
      if (outcome.status === 'destination-exists') {
        console.log(
          `the age identity is already at ${outcome.to}; left ${outcome.from} and ${outcome.to} unchanged`,
        );
        return 0;
      }
      console.error(
        `no legacy age identity found at ${outcome.from} to copy to ${outcome.to}`,
      );
      return FAILURE_EXIT_CODE;
    }
    catch (error) {
      if (error instanceof EnvLocalJsonAgeIdentityMigrationError) {
        console.error(error.message,);
        return FAILURE_EXIT_CODE;
      }
      console.error(caughtValueText(error,),);
      return FAILURE_EXIT_CODE;
    }
  }

  /**
   Store path from the argument vector.
   */
  const [file,] = rest;
  if ((command !== 'edit') || (file === undefined)
    || (rest.length > 1)) {
    console.error(USAGE,);
    return USAGE_EXIT_CODE;
  }

  try {
    /**
     Decryption identity resolved before sops starts.
     */
    const identity = await resolveSopsIdentity({
      env: process.env,
      home: homedir(),
    },);
    /**
     Resolved sops executable.
     */
    const sopsPath = await resolveSopsExecutable({ env: process.env, },);
    /**
     Curated child environment that keeps the user's editor selection.
     */
    const childEnv = buildSopsChildEnv({
      env: process.env,
      home: homedir(),
      identity,
      interactive: true,
    },);
    /**
     Exit outcome of the interactive editor session.
     */
    const outcome = await runSopsEdit({
      childEnv,
      sopsPath,
      storePath: file,
    },);
    if (outcome.kind === 'signaled') {
      console.error(`sops edit was terminated by ${outcome.signal}`,);
      return FAILURE_EXIT_CODE;
    }
    return outcome.code;
  }
  catch (error) {
    if ((error instanceof EnvLocalJsonMissingIdentityError)
      || (error instanceof EnvLocalJsonSopsMissingError)) {
      console.error(error.message,);
      return FAILURE_EXIT_CODE;
    }
    console.error(caughtValueText(error,),);
    return FAILURE_EXIT_CODE;
  }
}

//endregion Entry point

/**
 Exit status produced by this invocation.
 */
const exitStatus = await main({ argv: process.argv
  .slice(2,), },);
process.exitCode = exitStatus;
