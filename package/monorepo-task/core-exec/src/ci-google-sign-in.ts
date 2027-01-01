#!/usr/bin/env node

/**
 The step that signs a job in to Google without a stored key, so that `mvm` can rent machines there. The job needs
 `id-token: write`.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ci-google-sign-in.ts
 ```
 */

import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { googleSignInConfigurationOf, } from './ci-google-sign-in-configuration.ts';
import {
  requiredEnvironment,
  runProgramOrEnd,
  runStep,
  say,
} from './github-actions-step-support.ts';

/**
 Runs `gcloud`; the step ends with its status when it refuses.

 @param args - what `gcloud` is asked

 @example
 ```ts
 await gcloud(['config', 'set', 'project', 'p']);
 ```
 */
async function gcloud(args: readonly string[],): Promise<void> {
  await runProgramOrEnd({
    file: 'gcloud',
    args: [
      ...args,
      '--quiet',
    ],
    cwd: process.cwd(),
  },);
}

/**
 Runs `gcloud` and keeps its answer off the log, for the token check whose output is a credential.

 @param args - what `gcloud` is asked

 @example
 ```ts
 await gcloudWithHiddenOutput(['auth', 'print-access-token']);
 ```
 */
async function gcloudWithHiddenOutput(args: readonly string[],): Promise<void> {
  await runProgramOrEnd({
    file: 'gcloud',
    args: [
      ...args,
      '--quiet',
    ],
    cwd: process.cwd(),
    captureStdout: true,
  },);
}

/**
 Writes the configuration where only this account can read it and signs in with it.

 @example
 ```ts
 await signIn();
 ```
 */
async function signIn(): Promise<void> {
  /**
   The provider's full name at Google.
   */
  const provider = requiredEnvironment('GOOGLE_SIGN_IN_PROVIDER',);
  /**
   The project's number, the second part of that name.
   */
  const [
    ,
    projectNumber = '',
  ] = provider.split('/',);
  /**
   The names in the owner's Google account, which the public log of the job has no need to show.
   */
  const names = [
    provider,
    projectNumber,
    requiredEnvironment('GOOGLE_SIGN_IN_ACCOUNT',),
    requiredEnvironment('GOOGLE_PROJECT',),
  ].filter(Boolean,);
  for (const name of names)
    say(`::add-mask::${name}`,);
  /**
   The file `gcloud` reads now and whenever its access runs out.
   */
  const path = join(
    requiredEnvironment('RUNNER_TEMP',),
    'google-sign-in.json',
  );
  await writeFile(
    path,
    JSON.stringify(googleSignInConfigurationOf({
      provider,
      account: requiredEnvironment('GOOGLE_SIGN_IN_ACCOUNT',),
      requestUrl: requiredEnvironment('ACTIONS_ID_TOKEN_REQUEST_URL',),
      requestToken: requiredEnvironment('ACTIONS_ID_TOKEN_REQUEST_TOKEN',),
    },),),
    { mode: 0o600, },
  );
  await gcloud([
    'auth',
    'login',
    `--cred-file=${path}`,
  ],);
  await gcloud([
    'config',
    'set',
    'project',
    requiredEnvironment('GOOGLE_PROJECT',),
  ],);
  // `auth login --cred-file` stores the external-account file without exchanging a token; asking for one now makes
  // a refused Google condition fail this step rather than the first mvm command.
  await gcloudWithHiddenOutput([
    'auth',
    'print-access-token',
  ],);
  say('Signed in to Google for this job.',);
}

await runStep(signIn,);
