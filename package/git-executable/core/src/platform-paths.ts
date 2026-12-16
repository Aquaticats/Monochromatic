import { win32, } from 'node:path';

import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

//region Environment lookup

/**
 Sentinel marking an environment variable the object does not define.
 */
export const ENVIRONMENT_VALUE_MISSING: unique symbol = Symbol(
  'git-executable-core/platform-environment-value-missing',
);

/**
 Reads an environment variable for a platform.
 
 Windows variable names are case-insensitive, while a copied environment
 object can spell them in any case; other platforms read the exact key.
 
 @param platform - Runtime platform controlling key case sensitivity.
 
 @param environment - Environment object to read.
 
 @param name - Variable name in canonical spelling.
 
 @returns Matching value, or the missing-value sentinel when absent.
 
 @example
 ```ts
 environmentValue({
   platform: 'win32',
   environment: { Path: '/fixture/bin' },
   name: 'PATH',
 });
 // => '/fixture/bin'
 ```
 */
export function environmentValue({
  platform,
  environment,
  name,
}: {
  readonly platform: NodeJS.Platform;
  readonly environment: ForeignBorrowed<NodeJS.ProcessEnv>;
  readonly name: string;
},): string | typeof ENVIRONMENT_VALUE_MISSING {
  if (platform !== 'win32')
    return environment[name] ?? ENVIRONMENT_VALUE_MISSING;
  /**
   Value stored under the exact canonical key.
   */
  const direct = environment[name];
  if (direct !== undefined)
    return direct;
  /**
   Lowercased variable name compared against each environment key.
   */
  const normalizedName = name.toLowerCase();
  for (const [candidateName, value,] of Object.entries(environment,)) {
    if ((candidateName.toLowerCase() === normalizedName) && (value !== undefined))
      return value;
  }
  return ENVIRONMENT_VALUE_MISSING;
}

//endregion Environment lookup

//region Common platform paths

/**
 Common Unix Git locations in repository preference order.
 */
const COMMON_UNIX_GIT_PATHS: readonly string[] = [
  '/usr/bin/git',
  '/usr/local/bin/git',
];

/**
 Common macOS Git locations after standard Unix locations.
 */
const COMMON_MACOS_GIT_PATHS: readonly string[] = [
  ...COMMON_UNIX_GIT_PATHS,
  '/opt/homebrew/bin/git',
  '/opt/local/bin/git',
];

/**
 Fallback Program Files root when Windows omits environment metadata.
 */
const DEFAULT_WINDOWS_PROGRAM_FILES = String.raw`C:\Program Files`;

/**
 Returns common absolute Git paths for runtime platform.
 
 @param platform - Runtime platform selecting conventional installation locations.
 
 @param environment - Environment containing Windows installation roots.
 
 @returns Common Git executable paths in preferred lookup order.
 
 @example
 ```ts
 commonGitPathsForPlatform({ platform: 'linux' });
 // => ['/usr/bin/git', '/usr/local/bin/git']
 ```
 */
export function commonGitPathsForPlatform({
  platform,
  environment = process.env,
}: {
  readonly platform: NodeJS.Platform;
  readonly environment?: ForeignBorrowed<NodeJS.ProcessEnv>;
},): readonly string[] {
  if (platform === 'win32') {
    /**
     Program Files roots that can contain machine-wide Git installations.
     */
    const programFilesRoots = new Set([
      environmentValue({
        platform,
        environment,
        name: 'ProgramFiles',
      },),
      environmentValue({
        platform,
        environment,
        name: 'ProgramW6432',
      },),
      environmentValue({
        platform,
        environment,
        name: 'ProgramFiles(x86)',
      },),
      DEFAULT_WINDOWS_PROGRAM_FILES,
    ].filter(function definedRoot(root,): root is string {
      return (typeof root) === 'string';
    },),);
    /**
     Local application root that can contain per-user Git installation.
     */
    const localAppData = environmentValue({
      platform,
      environment,
      name: 'LOCALAPPDATA',
    },);
    /**
     Common Git paths under the local application root when one is defined.
     */
    const localGitRoots = (typeof localAppData) === 'symbol'
      ? []
      : [win32.join(
        localAppData,
        'Programs',
      ),];

    return [
      ...programFilesRoots,
      ...localGitRoots,
    ].flatMap(function commonWindowsGitPaths(root,) {
      return [
        win32.join(
          root,
          'Git',
          'cmd',
          'git.exe',
        ),
        win32.join(
          root,
          'Git',
          'bin',
          'git.exe',
        ),
      ];
    },);
  }

  if (platform === 'darwin')
    return COMMON_MACOS_GIT_PATHS;

  return COMMON_UNIX_GIT_PATHS;
}

//endregion Common platform paths
