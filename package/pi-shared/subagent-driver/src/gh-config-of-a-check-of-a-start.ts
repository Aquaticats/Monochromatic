/**
 The account's `gh` configuration folder, which the check after a merge to this package's source links into the disposable home its
 run gets so that `gh` finds the account's hosts file while every file the check writes stays under its own folder.

 The hosts file names the account and no token: `gh` reads its token from the keyring, through the session bus, which the check
 hands to its stand-in Pi alone. An account that has no configuration folder is no error here: the check's own `gh` question then
 refuses the run with no login, which is what it is for.

 @module
 */

import {
  access,
  mkdir,
  symlink,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The mode of the configuration folder the check makes under its disposable home.
 */
const CHECK_FOLDER_MODE = 0o700;

/**
 Links the account's `gh` configuration folder into the disposable home of one check.

 @param checkHome - the disposable home the check's run gets

 @param environment - the check's own environment, whose `GH_CONFIG_DIR`, `XDG_CONFIG_HOME` and `HOME` name the account's folder

 @example
 ```ts
 await linkTheAccountsGhConfig({ checkHome: '/home/a/temp/agent/check/home', environment: process.env, });
 ```
 */
export async function linkTheAccountsGhConfig({
  checkHome,
  environment,
}: {
  readonly checkHome: string;
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): Promise<void> {
  /**
   The real folder `gh` reads its hosts file from, whose token stays in the keyring.
   */
  const accountConfig = environment.GH_CONFIG_DIR
    ?? join(
      environment.XDG_CONFIG_HOME ?? join(
        environment.HOME ?? homedir(),
        '.config',
      ),
      'gh',
    );
  /**
   The folder the check's disposable home gives `gh` its configuration at.
   */
  const checkConfig = join(
    checkHome,
    '.config',
    'gh',
  );
  await mkdir(
    join(
      checkHome,
      '.config',
    ),
    {
      recursive: true,
      mode: CHECK_FOLDER_MODE,
    },
  );
  try {
    await access(accountConfig,);
  }
  catch (error) {
    // An account with no gh configuration is the answer the gh question refuses with; the check still makes its run and reports it.
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return;
    }
    throw error;
  }
  await symlink(
    accountConfig,
    checkConfig,
  );
}
