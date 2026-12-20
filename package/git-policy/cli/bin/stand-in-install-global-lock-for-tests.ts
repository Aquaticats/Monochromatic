/**
 The machine-global lock fixture and the stand-in `chromapm` program the install tests use for it.

 The fixture keeps its home and config folders inside its own throwaway directory, so an install reads and moves no lock
 of the account. The stand-in `chromapm` records its call and moves the wrapper's version in that fixture lock, which
 stands in for chromapm's own one-row machine-global update.
 */
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

/**
 The stand-in `chromapm` program, written with the variable names the install fixture gives its children.

 @param directoryVariable - the environment variable naming the fixture directory calls are recorded in

 @param versionVariable - the environment variable naming the release the install is installing

 @returns the stand-in program's body

 @example
 ```ts
 standInChromapmProgram({ directoryVariable: 'INSTALL_STAND_IN_DIR', versionVariable: 'INSTALL_STAND_IN_VERSION' });
 ```
 */
export function standInChromapmProgram({
  directoryVariable,
  versionVariable,
}: {
  readonly directoryVariable: string;
  readonly versionVariable: string;
}): string {
  return `const fs = require('node:fs');
const path = require('node:path');
const directory = process.env.${directoryVariable};
const version = process.env.${versionVariable} ?? '';
const args = process.argv.slice(2);
fs.appendFileSync(path.join(directory, 'chromapm.jsonl'), JSON.stringify(args) + '\\n');
if ((args[0] === 'update') && (args[1] === '--global') && (args[2] === 'cargo:monochromatic-git-policy-cli')) {
  const configHome = ((process.env.XDG_CONFIG_HOME ?? '') !== '') ? process.env.XDG_CONFIG_HOME : path.join(process.env.HOME ?? '', '.config');
  const lockPath = path.join(configHome, 'monochromatic-dev', 'toolchain', 'chromapm.lock.json');
  const lock = JSON.parse(fs.readFileSync(lockPath, 'utf8'));
  const row = lock.tools['cargo:monochromatic-git-policy-cli'];
  if (row === undefined) {
    process.stderr.write('the stand-in chromapm found no cargo:monochromatic-git-policy-cli row in ' + lockPath + '\\n');
    process.exit(2);
  }
  const before = row.version;
  row.version = version;
  fs.writeFileSync(lockPath, JSON.stringify(lock, null, 2) + '\\n');
  process.stdout.write('moved cargo:monochromatic-git-policy-cli ' + before + ' -> ' + version + '\\n');
  process.exit(0);
}
process.stderr.write('the stand-in chromapm was asked something it does not answer: ' + args.join(' ') + '\\n');
process.exit(2);
`;
}

/**
 The three folders a fixture keeps its home and machine-global lock in.
 */
export type FixtureMachineGlobalLock = {
  /**
   The fixture's own home folder.
   */
  readonly home: string;
  /**
   The fixture's own config home.
   */
  readonly configHome: string;
  /**
   The fixture's machine-global lock path.
   */
  readonly globalLockPath: string;
};

/**
 Makes a fixture's home and config folders, and writes its machine-global lock when the test asks for one.

 @param directory - the fixture's own throwaway directory

 @param folderMode - the owner-only mode the fixture folders get

 @param globalLockVersion - the release the fixture global lock names, when the test wants a lock

 @returns the fixture's home, config home and machine-global lock path

 @example
 ```ts
 await prepareTheFixtureMachineGlobalLock({ directory: '/fixture', folderMode: 0o700, globalLockVersion: '0.6.1-alpha.9' });
 ```
 */
export async function prepareTheFixtureMachineGlobalLock({
  directory,
  folderMode,
  globalLockVersion,
}: {
  readonly directory: string;
  readonly folderMode: number;
  readonly globalLockVersion?: string;
}): Promise<FixtureMachineGlobalLock> {
  /**
   The fixture's own home folder.
   */
  const home = join(
    directory,
    'home',
  );
  /**
   The fixture's own config home folder.
   */
  const configHome = join(
    directory,
    'config',
  );
  await mkdir(
    home,
    {
      recursive: true,
      mode: folderMode,
    },
  );
  await mkdir(
    configHome,
    {
      recursive: true,
      mode: folderMode,
    },
  );
  /**
   The machine-global lock path under the fixture's config home.
   */
  const globalLockPath = join(
    configHome,
    'monochromatic-dev',
    'toolchain',
    'chromapm.lock.json',
  );
  if (globalLockVersion !== undefined) {
    await mkdir(
      join(
        configHome,
        'monochromatic-dev',
        'toolchain',
      ),
      {
        recursive: true,
        mode: folderMode,
      },
    );
    await writeFile(
      globalLockPath,
      `{"schemaVersion":1,"tools":{"cargo:monochromatic-git-policy-cli":{"version":"${globalLockVersion}"}}}\n`,
    );
  }
  return {
    home,
    configHome,
    globalLockPath,
  };
}
