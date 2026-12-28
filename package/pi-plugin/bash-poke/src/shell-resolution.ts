/**
 Shell resolution owned by this package.

 @module
 */

import {
  access,
  constants,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  basename,
  delimiter,
  isAbsolute,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  ABSOLUTE_BASH_PATH,
  BASH_COMMAND_NAME,
  POWERSHELL_ARGS,
  POWERSHELL_COMMAND_NAME,
  SHELL_COMMAND_FLAG,
  SH_COMMAND_NAME,
} from './constants.ts';
import { bashPokeLogger, } from './logger.ts';

//region Types

/**
 Shell command and the flag that carries a command string.
 */
type ShellInvocation = {
  /**
   Executable path or bare name resolved through `PATH`.
   */
  readonly command: string;

  /**
   Flags preceding the command text, so the text is never read as a filename.
   */
  readonly args: readonly string[];
};

/**
 Replacement executability probe, so tests resolve shells without touching disk.
 */
type ExistsProbe = (path: string) => Promise<boolean>;

/**
 One `PATH` candidate paired with its probe result.
 */
type CandidateProbe = {
  /**
   Absolute path the probe examined.
   */
  readonly candidate: string;

  /**
   Whether that path is executable by this process.
   */
  readonly executable: boolean;
};

//endregion Types

//region Probing

/**
 Reports whether a path exists and is executable by this process.
 
 @param path - filesystem path to probe
 
 @returns whether the path can be executed
 
 @example
 ```ts
 await executableExists('/bin/bash');
 ```
 */
async function executableExists(path: string, ): Promise<boolean> {
  /**
   Function-scoped logger naming this boundary in every record.
   */
  const l = tagged({
    tag: executableExists.name,
    l: bashPokeLogger,
  }, );
  try {
    await access(
      path,
      constants.X_OK,
    );
    return true;
  }
  catch (error: unknown) {
    // An absent or non-executable candidate is the expected outcome of probing,
    // not a fault, so resolution continues with the next candidate. The value is
    // logged rather than discarded so a permission surprise stays visible.
    l.debug(`shell candidate ${path} is not executable: ${caughtValueText(error, )}`, );
    return false;
  }
}

/**
 Lists every `PATH` directory holding an executable with the given name.
 
 @param name - executable name to search for
 
 @param pathValue - `PATH` content, split on the platform delimiter
 
 @param exists - executability probe
 
 @returns executable candidate paths in `PATH` order
 
 @example
 ```ts
 await executablesOnPath({ name: 'bash', pathValue: '/usr/bin', exists: executableExists, },);
 ```
 */
async function executablesOnPath(
  {
    name,
    pathValue,
    exists,
  }: {
    readonly name: string;
    readonly pathValue: string;
    readonly exists: ExistsProbe;
  },
): Promise<readonly string[]> {
  /**
   Absolute candidates, one per non-empty `PATH` entry.
   */
  const candidates: string[] = pathValue
    .split(delimiter, )
    .filter(function isUsableDirectory(entry: string, ): boolean {
      return entry.length > 0;
    }, )
    .map(function toCandidate(entry: string, ): string {
      return join(
        entry,
        name,
      );
    }, );

  /**
   Probe results, gathered concurrently because each is an independent syscall.
   */
  const probes: readonly CandidateProbe[] = await Promise.all(
    candidates.map(async function probeCandidate(candidate: string, ): Promise<CandidateProbe> {
      return {
        candidate,
        executable: await exists(candidate, ),
      };
    }, ),
  );

  return probes
    .filter(function isExecutable(probe: CandidateProbe, ): boolean {
      return probe.executable;
    }, )
    .map(function toPath(probe: CandidateProbe, ): string {
      return probe.candidate;
    }, );
}

//endregion Probing

//region Invocation

/**
 Expands a configured Pi shell path the way Pi's shell setting does.
 
 Pi normalizes `~`, `~/` and `file://` values before checking the executable,
 so the same value reaches the same shell here.
 
 @param path - raw `shellPath` value from Pi settings
 
 @param home - home directory used for a leading tilde
 
 @returns executable path ready to probe
 
 @example
 ```ts
 normalizeConfiguredShellPath({ path: '~/bin/fish', home: '/home/user', });
 ```
 */
function normalizeConfiguredShellPath(
  {
    path,
    home,
  }: {
    readonly path: string;
    readonly home: string;
  },
): string {
  if (path === '~')
    return home;
  if (path.startsWith('~/', )) {
    return join(
      home,
      path.slice(
        '~/'.length,
      ),
    );
  }
  if (path.startsWith('file://', ))
    return fileURLToPath(path, );
  return path;
}

/**
 Reports whether an executable is PowerShell 7, which takes its own command flags.
 
 @param command - executable path or bare name
 
 @returns whether the command is `pwsh`
 
 @example
 ```ts
 isPowerShellCommand('/usr/bin/pwsh'); // true
 ```
 */
function isPowerShellCommand(command: string, ): boolean {
  /**
   Executable's own name without its directory, lower-cased for comparison.
   */
  const name = basename(command, )
    .toLowerCase();
  return (name === POWERSHELL_COMMAND_NAME)
    || (name === `${POWERSHELL_COMMAND_NAME}.exe`);
}

/**
 Builds the invocation for a resolved shell executable.
 
 @param command - executable path or bare name
 
 @returns command plus the flags that carry command text
 
 @example
 ```ts
 shellInvocationFor('/usr/bin/pwsh');
 ```
 */
function shellInvocationFor(command: string, ): ShellInvocation {
  if (isPowerShellCommand(command, )) {
    return {
      command,
      args: POWERSHELL_ARGS,
    };
  }
  return {
    command,
    args: [SHELL_COMMAND_FLAG, ],
  };
}

//endregion Invocation

//region Resolution

/**
 Resolves the shell used to run a background command.
 
 The Pi `shellPath` setting wins when present, matching the shell Pi's own bash
 tool would take. Without that setting, the person's `SHELL` wins when it names
 an executable, so a `!` line runs in their own shell. When neither resolves,
 Pi's documented order applies: `/bin/bash`, then `bash` on `PATH`, then `sh`.
 
 @param exists - executability probe
 
 @param pathValue - `PATH` content
 
 @param shellPath - Pi's configured `shellPath`, absent when unset
 
 @param userShellPath - value of the person's `SHELL` variable
 
 @param home - home directory used to expand a leading tilde in `shellPath`
 
 @returns shell command plus the flags that carry command text
 
 @throws Error when Pi's configured `shellPath` is not executable
 
 @example
 ```ts
 await resolveShell({ pathValue: process.env.PATH ?? '', },);
 ```
 */
async function resolveShell(
  {
    exists = executableExists,
    pathValue,
    shellPath,
    userShellPath,
    home = homedir(),
  }: {
    readonly exists?: ExistsProbe;
    readonly pathValue: string;
    readonly shellPath?: string;
    readonly userShellPath?: string;
    readonly home?: string;
  },
): Promise<ShellInvocation> {
  /**
   Function-scoped logger recording which candidate won.
   */
  const l = tagged({
    tag: resolveShell.name,
    l: bashPokeLogger,
  }, );

  if ((shellPath !== undefined) && (shellPath !== '')) {
    /**
     Configured shell path after Pi's own normalization.
     */
    const configured = normalizeConfiguredShellPath({
      path: shellPath,
      home,
    }, );
    if (!(await exists(configured, )))
      throw new Error(`Pi shellPath is not executable: ${configured}`, );
    l.debug(`resolved configured shell ${configured}`, );
    return shellInvocationFor(configured, );
  }

  /**
   Whether the person's shell variable names an executable.
   */
  const userShellIsExecutable = (userShellPath !== undefined)
    && (userShellPath !== '')
    && await exists(userShellPath, );
  if (userShellIsExecutable) {
    l.debug(`resolved person shell ${userShellPath}`, );
    return shellInvocationFor(userShellPath, );
  }

  if (isAbsolute(ABSOLUTE_BASH_PATH, ) && (await exists(ABSOLUTE_BASH_PATH, ))) {
    l.debug(`resolved shell ${ABSOLUTE_BASH_PATH}`, );
    return shellInvocationFor(ABSOLUTE_BASH_PATH, );
  }

  /**
   Bash candidates on `PATH`, which covers systems without `/bin/bash`.
   */
  const bashCandidates = await executablesOnPath({
    name: BASH_COMMAND_NAME,
    pathValue,
    exists,
  }, );
  /**
   First bash on `PATH`, absent when none is executable.
   */
  const [bashPath] = bashCandidates;
  if (bashPath !== undefined) {
    l.debug(`resolved shell ${bashPath}`, );
    return shellInvocationFor(bashPath, );
  }

  /**
   POSIX shell candidates, the last resolution step Pi documents.
   */
  const shCandidates = await executablesOnPath({
    name: SH_COMMAND_NAME,
    pathValue,
    exists,
  }, );
  /**
   First POSIX shell on `PATH`, absent when none is executable.
   */
  const [shPath] = shCandidates;
  if (shPath !== undefined) {
    l.debug(`resolved shell ${shPath}`, );
    return shellInvocationFor(shPath, );
  }

  // Nothing is executable on this machine, so the bare name is returned and the
  // spawn failure reaches the user as a poke instead of an extension crash.
  l.warn(`no executable shell found; falling back to bare ${SH_COMMAND_NAME}`, );
  return shellInvocationFor(SH_COMMAND_NAME, );
}

//endregion Resolution

export {
  executableExists,
  executablesOnPath,
  resolveShell,
};

export type {
  CandidateProbe,
  ExistsProbe,
  ShellInvocation,
};
