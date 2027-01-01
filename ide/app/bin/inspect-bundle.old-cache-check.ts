// old cache check for inspect-bundle.
import {
  lstat,
  mkdir,
  mkdtemp,
  readdir,
  utimes,
  writeFile
} from 'node:fs/promises';
import { join } from 'node:path';
import { spawnProcess } from './async-child-process.ts';
import { withoutColourSequences } from './language-log-records.ts';
import { isRuntimeCacheKeyFolderName } from './runtime-cache-key.ts';
import {
  artifact,
  MILLISECONDS_PER_DAY,
  executable,
  BYTES_PER_KIBIBYTE,
  demand,
  isFile,
  MILLISECONDS_PER_SECOND
} from './inspect-bundle.setup.ts';
import { checks } from './inspect-bundle.checks.ts';
import { elapsed } from './inspect-bundle.lone-copy-and-files.ts';

// A start removes the cache folders of other builds unused for more than 30 days and the rest of a removal cut
// short, keeps a folder used a day ago, and renews its own folder's marker, all before any window: the display
// connection of this start fails on purpose, so no compositor is needed.
checks['old-cache-folders-removed'] = async function valueCallback(): Promise<Record<string, unknown>> {
  /**
   The base value.
   */
  const base = (await mkdtemp(join(
    artifact,
    'old-cache-'
  )));
  /**
   The project value.
   */
  const project = join(
    base,
    'project'
  );
  (await mkdir(project));
  (await writeFile(
    join(
      project,
      'fixture.sql'
    ),
    'select 1;\n'
  ));
  /**
   The runtime cache value.
   */
  const runtimeCache = join(
    base,
    'cache',
    'monochromatic-ide',
    'runtime'
  );
  /**
   The now value.
   */
  const now = Date.now();
  /**
   The seed function.
   */
  async function seed({
    name,
    daysAgo
  }: {
    readonly name: string;
    readonly daysAgo: number
  }): Promise< void > {
    (await mkdir(
      join(
        runtimeCache,
        name,
        'grammars'
      ),
      {
        recursive: true,
        mode: 0o700
      }
    ));
    (await writeFile(
      join(
        runtimeCache,
        name,
        'grammars',
        'sql.so'
      ),
      'an older build'
    ));
    (await writeFile(
      join(
        runtimeCache,
        name,
        'last-used'
      ),
      ''
    ));
    /**
     The time value.
     */
    const time = new Date(now - (daysAgo
      * MILLISECONDS_PER_DAY));
    (await utimes(
      join(
        runtimeCache,
        name,
        'last-used'
      ),
      time,
      time
    ));
  }
  (await seed({
    name: '0000000000000031',
    daysAgo: 31
  }));
  (await seed({
    name: '0000000000000001',
    daysAgo: 1
  }));
  (await mkdir(
    join(
      runtimeCache,
      '.00000000000000aa.removing-1-0',
      'grammars'
    ),
    { recursive: true }
  ));
  /**
   The started value.
   */
  const started = (await spawnProcess({
    program: executable,
    args: [project],
    options: {
      cwd: base,
      encoding: 'utf8',
      maxBuffer: 16 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE,
      timeout: 60_000,
      env: {
        PATH: '/usr/bin',
        HOME: join(
          base,
          'home'
        ),
        XDG_CACHE_HOME: join(
          base,
          'cache'
        ),
        XDG_CONFIG_HOME: join(
          base,
          'config'
        ),
        XDG_DATA_HOME: join(
          base,
          'data'
        ),
        XDG_RUNTIME_DIR: base,
        WAYLAND_DISPLAY: join(
          base,
          'absent-wayland.socket'
        ),
        SLINT_BACKEND: 'winit',
        RUST_LOG: 'ide_app=debug,monochromatic_ide=debug'
      },
    }
  }));
  /**
   The output value.
   */
  const output = withoutColourSequences((started.stdout ?? '') + (started.stderr ?? ''));
  (await writeFile(
    join(
      base,
      'start.log'
    ),
    output
  ));
  demand({
    condition: !started.error,
    message: `could not start ${
       executable
       }: ${
       started.error
         ?.message}`
  });
  /**
   The left value.
   */
  const left = (await readdir(runtimeCache))
    .toSorted();
  demand({
    condition: !left.includes('0000000000000031'),
    message: `the folder unused for 31 days remains: ${  JSON.stringify(left)}`
  });
  demand({
    condition: !left.some(function someName(name) { return name.startsWith('.'); }),
    message: `the rest of a cut-short removal remains: ${  JSON.stringify(left)}`
  });
  demand({
    condition: (await isFile(join(
      runtimeCache,
      '0000000000000001',
      'grammars',
      'sql.so'
    ))),
    message: `the folder used a day ago was removed: ${  JSON.stringify(left)}`
  });
  /**
   The own value.
   */
  const own = left.filter(function filterName(name) {
    return name !== '0000000000000001'; 
  });
  /**
   The own folder value.
   */
  const [ownFolder] = own;
  if ((own.length !== 1) || (ownFolder === undefined)
    || (!isRuntimeCacheKeyFolderName(ownFolder))) throw new Error(`expected this build's key folder besides the kept one: ${  JSON.stringify(left)}`);
  /**
   The renewed value.
   */
  const renewed = (await lstat(join(
    runtimeCache,
    ownFolder,
    'last-used'
  )))
    .mtimeMs;
  demand({
    condition: renewed >= (now
      - MILLISECONDS_PER_SECOND),
    message: 'this build\'s marker was not renewed at start'
  });
  return {
    left,
    status: started.status,
    tidyElapsedUs: elapsed({
      output,
      phrase: 'runtime cache tidied'
    })
  };
};
