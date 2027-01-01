/**
 The image check of `.github/workflows/pnpr-publish.yml` before its publish: a digest-pinned pnpr image, and the disposable
 registry that runs it with a configuration that trusts this run's own ref. `image-publish-verification.ts` then publishes into it.

 Imports only `node:` modules and a sibling that does, because the job installs no dependency.

 @module
 */

import {
  appendFile,
  mkdir,
  mkdtemp,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  disposableRegistryWords,
  runDockerFromPath,
} from './disposable-registry.ts';

/**
 A pnpr image named with a SHA-256 digest, from one of the two repositories that may be checked.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- the whole accepted form of one input, anchored at both ends and linear, as the step it replaces spelled it.
const PINNED_PNPR_IMAGE: RegExp = /^ghcr\.io\/(?:pnpm|aquaticat)\/pnpr(?::[^@\s]+)?@sha256:[a-f0-9]{64}$/u;

/**
 The mode of the folder the check keeps its configuration in.
 */
const CHECK_FOLDER_MODE = 0o700;

/**
 Reads a variable the step cannot work without.

 @param environment - the step's variables

 @param name - the variable

 @returns its value

 @throws Error when it is unset or empty

 @example
 ```ts
 stepVariable({ environment: process.env, name: 'GITHUB_REF', },);
 ```
 */
function stepVariable({
  environment,
  name,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
  readonly name: string;
},): string {
  /**
   What the step was given.
   */
  const value = environment[name];
  if ((value === undefined) || (value === ''))
    throw new Error(`${name} is not set; .github/workflows/pnpr-publish.yml sets it for this step`,);
  return value;
}

/**
 Refuses an image that is not a digest-pinned pnpr image.

 @param environment - the step's variables

 @returns the image

 @throws Error when `PNPR_VERIFY_IMAGE` names anything else

 @example
 ```ts
 pinnedImageOf(process.env,);
 ```
 */
function pinnedImageOf(environment: Readonly<NodeJS.ProcessEnv>,): string {
  /**
   The image the person who started the run named.
   */
  const image = environment.PNPR_VERIFY_IMAGE ?? '';
  if (!PINNED_PNPR_IMAGE.test(image,)) throw new Error('verify_image must name a pnpr image pinned by its SHA-256 digest',);
  return image;
}

/**
 Writes the disposable registry's configuration, which trusts this run's ref in place of `main`, into a folder of its own under
 the home, and names it in the step's `config` output.

 A branch's check trusts that branch only inside this disposable server.

 @param environment - `PNPR_VERIFY_IMAGE`, `GITHUB_REF` and `GITHUB_OUTPUT`

 @param home - the home folder the check's folder is made under

 @param repository - the checkout's root

 @returns the configuration file

 @throws Error when the image is not pinned or a variable is missing

 @example
 ```ts
 await prepareImageCheckConfig({ environment: process.env, home: homedir(), repository: process.cwd(), },);
 ```
 */
export async function prepareImageCheckConfig({
  environment,
  home,
  repository,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
  readonly home: string;
  readonly repository: string;
},): Promise<string> {
  pinnedImageOf(environment,);
  /**
   The ref the disposable registry trusts.
   */
  const ref = stepVariable({
    environment,
    name: 'GITHUB_REF',
  },);
  /**
   The file the step's outputs are appended to.
   */
  const output = stepVariable({
    environment,
    name: 'GITHUB_OUTPUT',
  },);
  /**
   Where every check's folder is made.
   */
  const parent = join(
    home,
    'temp',
    'agent',
  );
  await mkdir(
    parent,
    {
      recursive: true,
      mode: CHECK_FOLDER_MODE,
    },
  );
  /**
   This check's own folder.
   */
  const directory = await mkdtemp(join(
    parent,
    'pnpr-image-check-',
  ),);
  /**
   The registry's configuration as it is deployed.
   */
  const deployed = await readFile(
    join(
      repository,
      'package/config/pnpr/config.yaml',
    ),
    'utf8',
  );
  /**
   The disposable registry's configuration file.
   */
  const config = join(
    directory,
    'config.yaml',
  );
  await writeFile(
    config,
    // A function, so no `$` of a ref's name is read as a pattern.
    deployed.replaceAll(
      'refs/heads/main',
      function theRef(): string {
        return ref;
      },
    ),
  );
  await appendFile(
    output,
    `config=${config}\n`,
  );
  return config;
}

/**
 Starts the image to check as a disposable registry.

 @param environment - `PNPR_VERIFY_IMAGE` and `PNPR_VERIFY_CONFIG`

 @param runDocker - how Docker is run

 @throws Error when the image is not pinned, the configuration is not named, or Docker fails

 @example
 ```ts
 await startImageCheckRegistry({ environment: process.env, },);
 ```
 */
export async function startImageCheckRegistry({
  environment,
  runDocker = runDockerFromPath,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
  readonly runDocker?: (words: readonly string[],) => Promise<void>;
},): Promise<void> {
  /**
   The image to check.
   */
  const image = pinnedImageOf(environment,);
  /**
   The configuration the step before prepared.
   */
  const configFile = stepVariable({
    environment,
    name: 'PNPR_VERIFY_CONFIG',
  },);
  await runDocker(disposableRegistryWords({
    name: 'pnpr-image-check',
    configFile,
    image,
  },),);
}
