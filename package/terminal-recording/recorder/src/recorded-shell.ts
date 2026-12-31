/**
 The shell entries a scenario can choose.

 Each shell is one entry with its executable inside the recording image, the
 command asciinema records, and the start files staged into
 `/recording/input`. Adding a shell means adding its name and one entry here,
 installing its executable in the recording image, and adding a scenario that
 records in it.
 */

import { ScenarioError, } from './errors.ts';
import { INVENTED_IDENTITY, } from './invented-recording-identity.ts';
import {
  afterSetup,
  bashStartupFileContent,
  fishStartupFileContent,
  pwshStartupFileContent,
  SETUP_FILE,
  zshStartupFileContent,
  type RecordedShellStartupFile,
} from './shell-start-files.ts';

export type { RecordedShellStartupFile, } from './shell-start-files.ts';

/**
 Names a scenario may give its `shell` field. A scenario without the field is
 recorded in each of them.
 */
export const RECORDED_SHELL_NAMES = [
  'bash',
  'fish',
  'zsh',
  'pwsh',
] as const;

/**
 One shell a scenario can name.
 */
export type RecordedShellName = (typeof RECORDED_SHELL_NAMES)[number];

/**
 One shell entry: its executable inside the image, the asciinema command
 string, the start files staged before the shell starts, and the text that
 ends its `async-prompt` prompt: the shell's short name and the prompt sign.
 */
export type RecordedShell = {
  readonly name: RecordedShellName;
  readonly promptText: string;
  readonly executable: string;
  readonly command: string;
  readonly startupFiles: readonly RecordedShellStartupFile[];
};

/**
 Every shell entry by the name a scenario writes in its `shell` field.
 */
export const RECORDED_SHELLS: Readonly<Record<RecordedShellName, RecordedShell>> = {
  bash: {
    name: 'bash',
    promptText: 'ba ❯',
    executable: INVENTED_IDENTITY.shell,
    command:
      '/bin/bash --noprofile --rcfile /recording/input/recording-bashrc -i',
    startupFiles: [
      {
        relativePath: 'recording-bashrc',
        content: bashStartupFileContent(),
      },
    ],
  },
  fish: {
    name: 'fish',
    promptText: 'fi ❯',
    executable: '/usr/bin/fish',
    // no-query-term keeps fish from waiting for terminal answers the
    // recording pseudo-terminal never sends, no-mark-prompt keeps OSC 133
    // prompt markers out of the cast, and --private keeps history out.
    command: afterSetup(
      "/usr/bin/fish --no-config --private --interactive --features=no-query-term,no-mark-prompt --init-command 'source /recording/input/recording-fish'",
    ),
    startupFiles: [
      SETUP_FILE,
      {
        relativePath: 'recording-fish',
        content: fishStartupFileContent(),
      },
    ],
  },
  zsh: {
    name: 'zsh',
    promptText: 'z ❯',
    executable: '/usr/bin/zsh',
    // ZDOTDIR points zsh at the staged start file, so zsh reads it and not a
    // person's files; a start file there also stops the new-user questions
    // of zsh-newuser-install. --no-globalrcs keeps the image's /etc/zshrc out.
    command: afterSetup(
      '/usr/bin/env ZDOTDIR=/recording/input/recording-zsh /usr/bin/zsh --no-globalrcs --interactive',
    ),
    startupFiles: [
      SETUP_FILE,
      {
        relativePath: 'recording-zsh/.zshrc',
        content: zshStartupFileContent(),
      },
    ],
  },
  pwsh: {
    name: 'pwsh',
    promptText: 'pw ❯',
    executable: '/usr/local/bin/pwsh',
    // XDG_CONFIG_HOME points PowerShell at the staged profile folder, so
    // PowerShell reads the staged profile and not a person's; the profile
    // restores the invented home config folder before sourcing the scenario's
    // own profile. -NoLogo keeps the banner out and -Interactive reads keys.
    command: afterSetup(
      '/usr/bin/env XDG_CONFIG_HOME=/recording/input/recording-pwsh /usr/local/bin/pwsh -NoLogo -Interactive',
    ),
    startupFiles: [
      SETUP_FILE,
      {
        relativePath: 'recording-pwsh/powershell/Microsoft.PowerShell_profile.ps1',
        content: pwshStartupFileContent(),
      },
    ],
  },
};

/**
 Whether a value names a shell entry the recorder has.

 @param value - unknown shell choice

 @returns whether the value is a {@link RecordedShellName}

 @example
 ```ts
 const known = isRecordedShellName('fish');
 ```
 */
export function isRecordedShellName(value: unknown,): value is RecordedShellName {
  /**
   The same list, typed so that any value can be looked up in it.
   */
  const known: readonly unknown[] = RECORDED_SHELL_NAMES;
  return known.includes(value,);
}

/**
 Finds the shell whose executable the container's `SHELL` names.

 @param executable - path of a shell inside the recording image

 @returns name of the shell

 @throws ScenarioError when no entry has this executable

 @example
 ```ts
 const name = shellNameOfExecutable('/usr/bin/zsh'); // 'zsh'
 ```
 */
export function shellNameOfExecutable(executable: string,): RecordedShellName {
  /**
   Shell with this executable.
   */
  const name = RECORDED_SHELL_NAMES.find(function hasExecutable(candidate,): boolean {
    return RECORDED_SHELLS[candidate].executable === executable;
  },);
  if (name === undefined)
    throw new ScenarioError(`the recorder does not know the shell "${executable}"`,);
  return name;
}

/**
 Looks up the shell entry a scenario names, or bash when it names none.

 @param name - validated shell name, or absent for the default

 @returns the shell entry with its command and start files

 @throws ScenarioError when no entry exists for the name

 @example
 ```ts
 const shell = recordedShellOf('fish');
 ```
 */
export function recordedShellOf(
  name: RecordedShellName = 'bash',
): RecordedShell {
  if (!isRecordedShellName(name,)) {
    throw new ScenarioError(
      `the recorder does not know shell "${String(name,)}"; supported shells are ${RECORDED_SHELL_NAMES.join(', ',)}`,
    );
  }
  return RECORDED_SHELLS[name];
}
