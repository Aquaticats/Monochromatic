#!/usr/bin/env node
/**
 `env-local-json edit <file>` runs `sops edit` with the identity resolved by
 the same precedence as the reader. `env-local-json exec --keys <names> -- <program>`
 adds only the named store keys to the child environment and masks their values
 in the child's output and failure messages. `env-local-json migrate-age-identity`
 copies the legacy mise age identity to the monochromatic-dev configuration
 directory, keeping the old copy.

 Exit codes follow sops for editing: the editor/sops status is passed through,
 argument errors exit 2, and identity or tooling failures exit 1. For `exec`,
 the child's exit status or terminating signal is passed through, argument
 errors exit 2, and launcher or identity failures exit 1. For
 `migrate-age-identity`, a copied or already-present identity exits 0, absent
 legacy identity or copy failures exit 1, and malformed usage exits 2.
 */

import { homedir, } from 'node:os';

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

import {
  parseCliArguments,
  type ExecInvocation,
} from '../cli-arguments.ts';
import {
  runChild,
  type ChildExitOutcome,
} from '../child-runner.ts';
import {
  EnvLocalJsonUsageError,
} from '../exec-errors.ts';
import {
  resolveExecEnvironment,
} from '../exec-environment.ts';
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
import {
  redactText,
  type SecretToRedact,
} from '../redaction.ts';
import { resolveSopsExecutable, } from '../sops-executable.ts';
import { runSopsEdit, } from '../sops.ts';

//region Constants

/**
 Usage text shown for malformed invocations.
 */
const USAGE = `usage: env-local-json edit <file>
       env-local-json exec --keys <names> -- <program> [<arguments>...]
       env-local-json migrate-age-identity

Commands:
  edit <file>
    Edit the sops/age-encrypted environment store in <file>.
    The decryption identity is resolved from SOPS_AGE_KEY_FILE,
    SOPS_AGE_KEY, then the monochromatic-dev configuration directory's
    age.txt, falling back to the legacy mise directory's age.txt when the
    new file is missing.

  exec --keys <names> -- <program> [<arguments>...]
    Decrypt the named keys, add them to the child environment without
    changing the parent, and replace their values with
    [masked secret value of <KEY>] in standard output, standard error and
    failure messages. <names> holds environment variable names, separated by
    commas or as separate words after --keys; --keys may repeat.
    Environment values already present take precedence over the store.

  migrate-age-identity
    Copy the legacy mise age identity to the monochromatic-dev
    configuration directory, preserving its mode and leaving the old file
    in place for rollback.`;

/**
 Exit status for malformed command-line usage.
 */
const USAGE_EXIT_CODE = 2;

/**
 Exit status for identity, tooling, or subprocess failures.
 */
const FAILURE_EXIT_CODE = 1;

//endregion Constants

//region Edit command

/**
 Runs the interactive editing command.

 @param file - encrypted store path to edit

 @returns exit status to pass through, or a terminating signal outcome

 @example
 ```ts
 const result = await runEdit({ file: '.env.local.json' });
 ```
 */
async function runEdit({
  file,
}: {
  readonly file: string;
},): Promise<ChildExitOutcome> {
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
      return {
        code: FAILURE_EXIT_CODE,
        kind: 'exited',
      };
    }
    return {
      code: outcome.code,
      kind: 'exited',
    };
  }
  catch (error) {
    if ((error instanceof EnvLocalJsonMissingIdentityError)
      || (error instanceof EnvLocalJsonSopsMissingError)) {
      console.error(error.message,);
      return {
        code: FAILURE_EXIT_CODE,
        kind: 'exited',
      };
    }
    console.error(caughtValueText(error,),);
    return {
      code: FAILURE_EXIT_CODE,
      kind: 'exited',
    };
  }
}

//endregion Edit command

//region Exec command

/**
 Runs the child launcher command with redacted failure diagnostics.

 @param invocation - parsed exec invocation

 @returns child exit status or terminating signal

 @example
 ```ts
 const outcome = await runExec({ invocation });
 ```
 */
async function runExec({
  invocation,
}: {
  readonly invocation: ExecInvocation;
},): Promise<ChildExitOutcome> {
  /**
   Secrets resolved before a failure, so a caught diagnostic can still be
   redacted.
   */
  const failureState: {
    secrets: readonly SecretToRedact[];
  } = {
    secrets: [],
  };

  try {
    /**
     Child environment and redaction arms for the requested keys.
     */
    const resolved = await resolveExecEnvironment({
      env: process.env,
      home: homedir(),
      keys: invocation.keys,
    },);
    failureState.secrets = resolved.secrets;
    return await runChild({
      args: invocation.args,
      env: resolved.env,
      program: invocation.program,
      secrets: resolved.secrets,
    },);
  }
  catch (error) {
    /**
     Diagnostic text with every armed secret value replaced.
     */
    const message = redactText({
      secrets: failureState.secrets,
      text: caughtValueText(error,),
    },);
    console.error(message,);
    return {
      code: FAILURE_EXIT_CODE,
      kind: 'exited',
    };
  }
}

//endregion Exec command

//region Identity migration command

/**
 Runs the age identity migration command.

 @returns exit status with paths reported to the terminal

 @example
 ```ts
 const outcome = await runMigrateAgeIdentity();
 ```
 */
async function runMigrateAgeIdentity(): Promise<ChildExitOutcome> {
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
      return {
        code: 0,
        kind: 'exited',
      };
    }
    if (outcome.status === 'destination-exists') {
      console.log(
        `the age identity is already at ${outcome.to}; left ${outcome.from} and ${outcome.to} unchanged`,
      );
      return {
        code: 0,
        kind: 'exited',
      };
    }
    console.error(
      `no legacy age identity found at ${outcome.from} to copy to ${outcome.to}`,
    );
    return {
      code: FAILURE_EXIT_CODE,
      kind: 'exited',
    };
  }
  catch (error) {
    if (error instanceof EnvLocalJsonAgeIdentityMigrationError) {
      console.error(error.message,);
      return {
        code: FAILURE_EXIT_CODE,
        kind: 'exited',
      };
    }
    console.error(caughtValueText(error,),);
    return {
      code: FAILURE_EXIT_CODE,
      kind: 'exited',
    };
  }
}

//endregion Identity migration command

//region Entry point

/**
 Runs the CLI for one argument vector.

 @param argv - arguments after the executable and script name

 @returns process exit status or terminating signal to pass through

 @example
 ```ts
 await main({ argv: ['edit', '.env.local.json'] });
 ```
 */
async function main({
  argv,
}: {
  readonly argv: readonly string[];
},): Promise<ChildExitOutcome> {
  try {
    /**
     Parsed invocation of the requested subcommand.
     */
    const invocation = parseCliArguments({
      argv,
    },);
    if (invocation.kind === 'edit') {
      return await runEdit({ file: invocation.file, },);
    }
    if (invocation.kind === 'exec') {
      return await runExec({ invocation, },);
    }
    return await runMigrateAgeIdentity();
  }
  catch (error) {
    if (Error.isError(error,) && (error.name === EnvLocalJsonUsageError.name)) {
      console.error(error.message,);
      console.error(USAGE,);
      return {
        code: USAGE_EXIT_CODE,
        kind: 'exited',
      };
    }
    console.error(caughtValueText(error,),);
    return {
      code: FAILURE_EXIT_CODE,
      kind: 'exited',
    };
  }
}

//endregion Entry point

/**
 Exit status produced by this invocation.
 */
const result = await main({
  argv: process.argv
    .slice(2,),
},);
if (result.kind === 'exited') {
  process.exitCode = result.code;
}
else {
  process.kill(
    process.pid,
    result.signal,
  );
}
