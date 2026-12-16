/**
 File, backup, and shell-profile helpers for the one-time credential migration.
 
 The migration is a sequential CLI: it reads old configs, writes the store,
 verifies, then edits the old files. Helpers here keep the orchestration in
 `migrate.ts` small and make every failure path value-free.
 
 @module
 */

import {
  chmod,
  copyFile,
  mkdir,
  rename,
  stat,
  writeFile,
} from 'node:fs/promises';
import { CONFIG_JSON_INDENT_SPACES, } from './config-constants.ts';
import {
  BACKUP_ROOT,
  FILE_MODE_MASK,
  isMissingFile,
  PRIVATE_DIRECTORY_MODE,
  SHELL_PROFILE_MODE,
  type BackupEntry,
} from './migrate-file-reads.ts';

export {
  BACKUP_ROOT,
  credentialValue,
  type BackupEntry,
  MigrationReadError,
  type Present,
  readJsonIfPresent,
  readTextIfPresent,
  requireFile,
} from './migrate-file-reads.ts';

//region Backups

/**
 Copy every existing path into the backup directory, preserving its mode.
 
 @param backupDir - backup directory
 
 @param paths - candidate source paths
 
 @returns backup entries in path order
  
 @example
 ```ts
 const entries = await backupFiles({ backupDir, paths: [storePath] });
 ```
 */
export async function backupFiles(
  {
    backupDir,
    paths,
  }: {
    readonly backupDir: string;
    readonly paths: readonly string[];
  },
): Promise<readonly BackupEntry[]> {
  await mkdir(
    backupDir,
    {
      recursive: true,
      mode: PRIVATE_DIRECTORY_MODE,
    },
  );
  /**
   Backup promises; each resolves to a presence-tagged entry.
   */
  const results = await Promise.all(paths.map(async function backupOne(source,) {
    try {
      /**
       Local value for metadata.
       */
      const metadata = await stat(source,);
      if (!metadata.isFile())
        return { present: false, } as const;
      /**
       Local value for name.
       */
      const name = `${String(
        paths.indexOf(source,),
      )}-${source.split('/',)
        .at(-1,)
        ?? 'file'}`;
      await copyFile(
        source,
        `${backupDir}/${name}`,
      );
      await chmod(
        `${backupDir}/${name}`,
        metadata.mode & FILE_MODE_MASK,
      );
      return {
        present: true,
        value: {
          name,
          source,
        },
      } as const;
    }
    catch (error: unknown) {
      if (isMissingFile(error,))
        return { present: false, } as const;
      throw error;
    }
  },),);
  /**
   Successfully backed-up entries in source order.
   */
  return results.flatMap(function presentEntry(result,) {
    return result.present ? [result.value,] : [];
  },);
}

/**
 Restore every backup after a failed migration.
 
 @param backupDir - backup directory
 
 @param backedUp - backup entries created earlier
  
 @example
 ```ts
 await restoreBackups({ backupDir, backedUp });
 ```
 */
export async function restoreBackups(
  {
    backupDir,
    backedUp,
  }: {
    readonly backupDir: string;
    readonly backedUp: readonly BackupEntry[];
  },
): Promise<void> {
  await Promise.all(backedUp.map(async function restoreOne({
    name,
    source,
  },) {
    try {
      await copyFile(
        `${backupDir}/${name}`,
        source,
      );
    }
    catch (error: unknown) {
      console.error(`migration: could not restore ${source}: ${String(error,)}`,);
    }
  },),);
  console.error(
    `migration: failed; original files restored from ${backupDir}`,
  );
}

//endregion Backups


//region Writes

/**
 Write JSON atomically with two-space indentation and a trailing newline.
 
 @param path - destination path
 
 @param value - JSON-serializable value
 
 @param mode - file mode
  
 @example
 ```ts
 await writeJsonAtomic({ path, value: {}, mode: 0o600 });
 ```
 */
export async function writeJsonAtomic(
  {
    path,
    value,
    mode,
  }: {
    readonly path: string;
    readonly value: unknown;
    readonly mode: number;
  },
): Promise<void> {
  await writeTextAtomic({
    path,
    text: `${JSON.stringify(
      value,
      null,
      CONFIG_JSON_INDENT_SPACES,
    )}\n`,
    mode,
  },);
}

/**
 Write text atomically in the destination directory.
 
 @param path - destination path
 
 @param text - text to write
 
 @param mode - file mode
  
 @example
 ```ts
 await writeTextAtomic({ path, text: '', mode: 0o600 });
 ```
 */
export async function writeTextAtomic(
  {
    path,
    text,
    mode,
  }: {
    readonly path: string;
    readonly text: string;
    readonly mode: number;
  },
): Promise<void> {
  /**
   Local value for temporaryPath.
   */
  const temporaryPath = `${path}.migration-${String(process.pid,)}`;
  await writeFile(
    temporaryPath,
    text,
    { mode, },
  );
  await chmod(
    temporaryPath,
    mode,
  );
  await rename(
    temporaryPath,
    path,
  );
}

/**
 Read an existing file mode, defaulting to the shell-profile mode when absent.
 
 @param path - file path
 
 @returns numeric mode bits
  
 @example
 ```ts
 const mode = await fileMode('/home/user/.bashrc');
 ```
 */
export async function fileMode(path: string,): Promise<number> {
  try {
    return (await stat(path,)).mode & FILE_MODE_MASK;
  }
  catch (error: unknown) {
    if (isMissingFile(error,))
      return SHELL_PROFILE_MODE;
    throw error;
  }
}

//endregion Writes


//region Helpers


/**
 Join a backup root under home.
 
 @param home - home directory
 
 @param name - backup directory name
 
 @returns absolute backup path
  
 @example
 ```ts
 const dir = backupPath({ home, name: 'backup' });
 ```
 */
export function backupPath(
  {
    home,
    name,
  }: {
    readonly home: string;
    readonly name: string;
  },
): string {
  return `${home}/${BACKUP_ROOT}/${name}`;
}

/**
 Directory name for a migration backup.
 
 @returns timestamped directory name
  
 @example
 ```ts
 const name = backupDirectoryName();
 ```
 */
export function backupDirectoryName(): string {
  return `env-local-json-migration-${new Date().toISOString()
    .replaceAll(
      ':',
      '-',
    )}`;
}

//endregion Helpers
