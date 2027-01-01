/**
 The machine readings the daily update's mvm image backend checks use: which
 executables and credential stores this machine has.

 The command variables and store locations are the ones mvm's own backends read
 (`package/mvm/cli/src/backend/local-toolchain.ts`,
 `package/mvm/cli/src/backend/local-container-toolchain.ts`,
 `package/mvm/cli/src/backend/gcloud/config.ts`,
 `package/mvm/cli/src/backend/beam/config.ts`,
 `package/mvm/cli/src/backend/podman/config.ts`), without importing the mvm
 package.

 @module
 */

import {
  access,
  constants as fsConstants,
  readFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  delimiter,
  join,
} from 'node:path';

import {
  FILE_NOT_THERE,
  type FileText,
} from './daily-update-file-absence.ts';

//region Constants

/**
 Path of the KVM device a usable local hypervisor needs.
 Matches `KVM_DEVICE_PATH` in `package/mvm/cli/src/backend/local-resources-types.ts`.
 */
export const KVM_DEVICE_PATH = '/dev/kvm';

/**
 One backend whose `mvm update` keeps or removes an image.
 */
export type ImageKeepingBackend =
  | 'libvirt'
    | 'podman'
    | 'gcloud'
    | 'beam';

/**
 What the usability checks read, injectable so tests change no host state.
 */
export type ImageBackendProbe = {
  /**
   The platform the daily update runs on.
   */
  readonly platform: NodeJS.Platform;
  /**
   Process environment whose command variables and HOME are read.
   */
  readonly env: Readonly<NodeJS.ProcessEnv>;
  /**
   Whether an executable word can run, searched in directories when it has no `/`.
   */
  readonly executable: (word: string,) => Promise<boolean>;
  /**
   Whether a regular file exists.
   */
  readonly fileExists: (path: string,) => Promise<boolean>;
  /**
   Reads a text file, answering {@link FILE_NOT_THERE} when nothing is at the path.
   */
  readonly readText: (path: string,) => Promise<FileText>;
  /**
   Whether `/dev/kvm` is readable and writable by this user.
   */
  readonly kvmUsable: () => Promise<boolean>;
};

/**
 A command resolved from mvm's command variable or its default name.
 */
export type ResolvedCommand = {
  /**
   Whether the command names an executable on this machine.
   */
  readonly ok: boolean;
  /**
   Sentence naming what is wrong, empty when the command resolves.
   */
  readonly reason: string;
};

/**
 Whether a cloud backend's stored credentials are present.
 */
export type StoredCredentials = {
  /**
   Whether a credential store exists.
   */
  readonly ok: boolean;
  /**
   Why no store was found, empty when one was.
   */
  readonly reason: string;
};

//endregion Constants

//region Default readings

/**
 Whether `path` names an executable file.

 @param path - candidate path

 @returns whether the file exists and this user may run it

 @example
 ```ts
 await executableFile('/usr/bin/virsh');
 ```
 */
async function executableFile(path: string,): Promise<boolean> {
  try {
    await access(
      path,
      fsConstants.X_OK,
    );
    return true;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return false;
  }
}

/**
 Whether an executable word can run on `PATH`.

 @param word - executable name or path
 
 @param env - environment whose PATH is searched

 @returns whether an executable file of that name exists

 @example
 ```ts
 await executableOnPath({ env: process.env, word: 'virsh', },);
 ```
 */
export async function executableOnPath({
  word,
  env,
}: {
  readonly word: string;
  readonly env: Readonly<NodeJS.ProcessEnv>;
},): Promise<boolean> {
  if (word.includes('/',))
    return executableFile(word,);
  /**
   Directories on PATH that hold a name worth checking.
   */
  const directories = (env.PATH ?? '')
    .split(delimiter,)
    .filter(function hasName(directory,) {
      return directory !== '';
    },);
  /**
   One check per directory.
   */
  const found = await Promise.all(directories.map(function check(directory,) {
    return executableFile(join(
      directory,
      word,
    ),);
  },),);
  return found.includes(true,);
}

/**
 Whether a regular file exists at `path`.

 @param path - candidate path

 @returns whether a file is there

 @example
 ```ts
 await fileExists('/home/me/.beam/config.ini');
 ```
 */
async function fileExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return false;
  }
}

/**
 Reads a text file, treating a missing path as absent.

 @param path - file to read

 @returns its text, or {@link FILE_NOT_THERE} when nothing is there

 @example
 ```ts
 await readTextOrAbsent('/home/me/.beam/config.ini');
 ```
 */
async function readTextOrAbsent(path: string,): Promise<FileText> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return FILE_NOT_THERE;
    throw error;
  }
}

/**
 Whether `/dev/kvm` can be opened read-write.

 @returns whether the KVM device is usable

 @example
 ```ts
 await kvmUsable();
 ```
 */
async function kvmUsable(): Promise<boolean> {
  try {
    await access(
      KVM_DEVICE_PATH,
      fsConstants.R_OK | fsConstants.W_OK,
    );
    return true;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return false;
  }
}

/**
 Whether an executable word can run on this process's PATH.

 @param word - executable name or path

 @returns whether an executable file of that name exists

 @example
 ```ts
 await executableOnThisMachine('virsh');
 ```
 */
async function executableOnThisMachine(word: string,): Promise<boolean> {
  return await executableOnPath({
    env: process.env,
    word,
  },);
}

/**
 The real machine probe the daily update uses.

 @returns the probe reading this machine's filesystem and environment

 @example
 ```ts
 const probe = defaultImageBackendProbe();
 ```
 */
export function defaultImageBackendProbe(): ImageBackendProbe {
  return {
    env: process.env,
    executable: executableOnThisMachine,
    fileExists,
    kvmUsable,
    platform: process.platform,
    readText: readTextOrAbsent,
  };
}

//endregion Default readings

//region Commands and credentials

/**
 Parses a JSON array of non-empty command words.

 @param configured - variable text

 @returns the executable word, or why the text is not a command

 @example
 ```ts
 parseConfiguredCommand('["virsh"]');
 ```
 */
function parseConfiguredCommand(configured: string,): {
  readonly executable?: string;
  readonly reason?: string;
} {
  try {
    /**
     Parsed value of the variable.
     */
    const parsed: unknown = JSON.parse(configured,);
    if ((!Array.isArray(parsed,)) || (parsed.length === 0)
      || (!parsed.every(function isText(word,) {
        return ((typeof word) === 'string') && (word !== '');
      },))) {
      return { reason: 'expected a JSON array of non-empty strings', };
    }
    return { executable: String(parsed[0],), };
  }
  catch (error: unknown) {
    return { reason: String(error,), };
  }
}

/**
 Resolves one backend command the way mvm does: its JSON-array variable when
 set, otherwise its default executable name on PATH.

 @param name - default executable name
 
 @param variable - mvm's environment variable naming the command
 
 @param probe - machine probe

 @returns whether the command can run, and why it cannot

 @example
 ```ts
 await resolveBackendCommand({ name: 'virsh', probe, variable: 'MVM_VIRSH_COMMAND', },);
 ```
 */
export async function resolveBackendCommand({
  name,
  variable,
  probe,
}: {
  readonly name: string;
  readonly variable: string;
  readonly probe: ImageBackendProbe;
},): Promise<ResolvedCommand> {
  /**
   Configured JSON-array text, empty when the variable is unset or blank.
   */
  const configured = probe.env[variable] ?? '';
  if (configured === '') {
    return (await probe.executable(name,))
      ? {
        ok: true,
        reason: '',
      }
      : {
        ok: false,
        reason: `${name} is not found`,
      };
  }
  /**
   Parsed command words, or why the variable cannot be read.
   */
  const parsed = parseConfiguredCommand(configured,);
  if (parsed.reason !== undefined) {
    return {
      ok: false,
      reason: `${variable} is not a JSON array of non-empty strings: ${parsed.reason}`,
    };
  }
  /**
   Executable word of the configured command.
   */
  const executable = parsed.executable ?? '';
  return (await probe.executable(executable,))
    ? {
      ok: true,
      reason: '',
    }
    : {
      ok: false,
      reason: `${executable} is not found`,
    };
}

/**
 Reads the project from an active gcloud configuration file.

 @param text - configuration file text

 @returns project id, empty when none is configured

 @example
 ```ts
 gcloudProjectOf('[core]\nproject = example\n');
 ```
 */
function gcloudProjectOf(text: string,): string {
  for (const line of text.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (!trimmed.startsWith('project',))
      continue;
    /**
     Position of the assignment sign after the word.
     */
    const equals = trimmed.indexOf('=',);
    if (equals === (-1))
      continue;
    /**
     Project id after the assignment sign.
     */
    const value = trimmed.slice(equals + 1,)
      .trim();
    if (value !== '')
      return value;
  }
  return '';
}

/**
 Whether a cloud backend's stored CLI credentials are present, read only from
 the configuration folders the CLI itself uses.

 @param kind - backend whose credential store is checked
 
 @param probe - machine probe

 @returns whether a credential store exists, and why not when absent

 @example
 ```ts
 await hasStoredCredentials({ kind: 'beam', probe, },);
 ```
 */
export async function hasStoredCredentials({
  kind,
  probe,
}: {
  readonly kind: ImageKeepingBackend;
  readonly probe: ImageBackendProbe;
},): Promise<StoredCredentials> {
  /**
   Home folder credentials live under.
   */
  const home = probe.env
    .HOME
    ?? homedir();
  if (kind === 'beam') {
    /**
     Beam CLI configuration file, where Beam keeps its context and token.
     */
    const configPath = join(
      home,
      '.beam',
      'config.ini',
    );
    if (await probe.fileExists(configPath,))
      return {
        ok: true,
        reason: '',
      };
    return {
      ok: false,
      reason: 'no Beam credentials are configured in ~/.beam/config.ini',
    };
  }
  if (kind === 'gcloud') {
    /**
     Google Cloud CLI configuration folder: CLOUDSDK_CONFIG when set, otherwise ~/.config/gcloud.
     */
    const configDir = ((probe.env
      .CLOUDSDK_CONFIG
      ?? '') === '')
      ? join(
        home,
        '.config',
        'gcloud',
      )
      : probe.env
        .CLOUDSDK_CONFIG
        ?? '';
    /**
     Whether a credentials database is stored there.
     */
    const credentials = (await probe.fileExists(join(
      configDir,
      'credentials.db',
    ),))
      || (await probe.fileExists(join(
        configDir,
        'application_default_credentials.json',
      ),));
    if (!credentials) {
      return {
        ok: false,
        reason: 'no Google Cloud credentials are stored for gcloud',
      };
    }
    /**
     Project named by the environment, empty when none is named there.
     */
    const projectInEnvironment = (probe.env
      .MVM_GCLOUD_PROJECT
      ?? '').trim()
      || (probe.env
        .CLOUDSDK_CORE_PROJECT
        ?? '').trim();
    if (projectInEnvironment !== '')
      return {
        ok: true,
        reason: '',
      };
    /**
     Active gcloud configuration name, defaulting to `default`.
     */
    const activeText = await probe.readText(join(
      configDir,
      'active_config',
    ),);
    /**
     Configuration name gcloud selects.
     */
    const activeName = (activeText === FILE_NOT_THERE ? '' : activeText)
      .trim()
      || 'default';
    /**
     Active configuration file, where gcloud stores `project = ...`.
     */
    const configText = await probe.readText(join(
      configDir,
      'configurations',
      `config_${activeName}`,
    ),);
    /**
     Project line in the active configuration file.
     */
    const project = gcloudProjectOf(configText === FILE_NOT_THERE ? '' : configText,);
    if (project === '') {
      return {
        ok: false,
        reason: 'no Google Cloud project is configured',
      };
    }
    return {
      ok: true,
      reason: '',
    };
  }
  return {
    ok: true,
    reason: '',
  };
}

//endregion Commands and credentials
