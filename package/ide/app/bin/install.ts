#!/usr/bin/env node
// Install the single application executable and its launcher entry for the current user:
//   $HOME/.local/bin/monochromatic-ide
//   ${XDG_DATA_HOME:-$HOME/.local/share}/applications/monochromatic.ide.desktop
// The `install` task runs this after `bundle`. Verify it with a disposable HOME (and XDG_DATA_HOME),
// never against the real home: `HOME=/disposable/home node bin/install.ts`.
import { spawnProcess } from './async-child-process.ts';
import {
  chmod,
  copyFile,
  mkdir,
  rename,
  rm,
  stat
} from 'node:fs/promises';
import { pathExists } from './async-file-system.ts';
import {
  isAbsolute,
  join,
  resolve
} from 'node:path';
import { caughtValueText } from '../../../caught-value/core/src/index.ts';

/**
 The home value.
 */
const home = process.env
  .HOME
  ?? '';
if (!isAbsolute(home)) throw new Error(`HOME must name an absolute folder to install into; it is ${  JSON.stringify(home)}`);
/**
 The XDG base directory specification ignores a relative XDG_DATA_HOME and falls back to ~/.local/share.
 */
const configuredDataHome = process.env
  .XDG_DATA_HOME
  ?? '';
/**
 The data home value.
 */
const dataHome = isAbsolute(configuredDataHome) ? configuredDataHome : join(
  home,
  '.local',
  'share'
);
/**
 The executable value.
 */
const executable = resolve(process.argv[2] ?? 'dist/monochromatic-ide');
/**
 The entry value.
 */
const entry = resolve('share/applications/monochromatic.ide.desktop');
if ((!(await pathExists(executable))) || (!(await stat(executable))
  .isFile())) throw new Error(`Missing ${  executable  }; run the bundle task first`);

/**
 Copies a file beside its destination and renames it over the destination, so a running copy keeps its file and a
 failed copy never leaves a half-written executable or entry at the final name.





 @returns the path of the installed file

 @throws when the copy or the rename fails
 
 @param from - file to install
 
 @param directory - folder to install into, created when absent
 
 @param name - file name inside `directory`
 
 @param mode - permission bits of the installed file
 */
async function place({
  from,
  directory,
  name,
  mode
}: {
  readonly from: string;
  readonly directory: string;
  readonly name: string;
  readonly mode: number;
}): Promise< string > {
  (await mkdir(
    directory,
    { recursive: true }
  ));
  /**
   The destination value.
   */
  const destination = join(
    directory,
    name
  );
  /**
   The partial value.
   */
  const partial = join(
    directory,
    `.${  name  }.${  process.pid  }.partial`
  );
  try {
    (await copyFile(
      from,
      partial
    ));
    (await chmod(
      partial,
      mode
    ));
    (await rename(
      partial,
      destination
    ));
  } catch (error) {
    (await rm(
      partial,
      { force: true }
    ));
    throw new Error(
      `Cannot install ${  destination  }: ${  caughtValueText(error)}`,
      { cause: error }
    );
  }
  console.log(`Installed ${  destination}`);
  return destination;
}

/**
 The bin directory value.
 */
const binDirectory = join(
  home,
  '.local',
  'bin'
);
(await place({
  from: executable,
  directory: binDirectory,
  name: 'monochromatic-ide',
  mode: 0o755
}));
/**
 The applications value.
 */
const applications = join(
  dataHome,
  'applications'
);
(await place({
  from: entry,
  directory: applications,
  name: 'monochromatic.ide.desktop',
  mode: 0o644
}));

/**
 GLib-based launchers read a folder's mimeinfo.cache when one exists; refresh it so "Open with" for
 folders (MimeType=inode/directory) sees the new entry. KDE rebuilds its own cache when the folder changes.
 */
const refresh = (await spawnProcess({
  program: 'update-desktop-database',
  args: [applications],
  options: { encoding: 'utf8' }
}));
if ((refresh.error !== undefined) && ('code' in refresh.error)
  && (refresh.error
    .code
    === 'ENOENT')) console.log(`update-desktop-database is not installed; the MIME cache of ${  applications  } was not refreshed`);
else if (refresh.status !== 0) throw new Error(`update-desktop-database ${  applications  } failed: ${  refresh.stderr
  || refresh.error
    ?.message}`);
else console.log(`Refreshed the MIME cache of ${  applications}`);

/**
 The on path value.
 */
const onPath = (process.env
  .PATH
  ?? '').split(':')
  .includes(binDirectory);
if (!onPath) console.log(`Note: ${  binDirectory  } is not on PATH in this shell; the launcher entry starts the bare name monochromatic-ide`);
