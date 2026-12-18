/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// fixtures and probes for inspect-idle-cost.
import { nextSocketData } from './socket-data.ts';
import { join } from 'node:path';
import {
  mkdir,
  readFile,
  readdir,
  readlink,
  writeFile
} from 'node:fs/promises';
import { pathExists } from './async-file-system.ts';
import { inotifyWatchCount } from './inotify-fdinfo.ts';
import { spawnProcess } from './async-child-process.ts';
import { pressureShares } from './pressure-shares.ts';
import { createConnection } from 'node:net';
import { once } from 'node:events';
import { setTimeout as wait } from 'node:timers/promises';
import { withoutColourSequences } from './language-log-records.ts';
import {
  artifact,
  VALUE_3,
  VALUE_8,
  VALUE_40,
  origin,
  cache,
  VALUE_11,
  VALUE_12,
  VALUE_23,
  VALUE_6,
  VALUE_9,
  VALUE_500
} from './inspect-idle-cost.setup.ts';
/**
 One fixture per folder count: sibling folders of eight files each beside the displayed file.
 Folders one level below the root keep path resolution as short as in an ordinary project.
 
@param count - The count argument.
 
 @returns The fixture result.

 @internal
 */
export async function fixture(count: number): Promise< {
  readonly project: string;
  readonly file: string
} > {
  /**
   The project value.
   */
  const project = join(
    artifact,
    `project-${  count}`
  );
  for (let index = 0; index < count; index++) {
    /**
     The folder value.
     */
    const folder = join(
      project,
      `folder-${
         String(index)
           .padStart(
            VALUE_3,
            '0'
          )}`
    );
    (await mkdir(
      folder,
      { recursive: true }
    ));
    for (let entry = 0; entry < VALUE_8; entry++) (await writeFile(
      join(
        folder,
        `file-${  entry
         }.txt`
      ),
      'idle fixture\n'
    ));
  }
  /**
   The file value.
   */
  const file = join(
    project,
    'view.txt'
  );
  (await writeFile(
    file,
    'I am a big cat.\n'.repeat(VALUE_40)
  ));
  return {
    project,
    file
  };
}
/**
 The font config value.
 */
const fontConfig = join(
  artifact,
  'fonts.conf'
);
(await writeFile(
  fontConfig,
  '<fontconfig><dir>/usr/share/fonts</dir><cachedir prefix="xdg">fontconfig</cachedir></fontconfig>'
));
for (const name of [
  'config',
  'cache',
  'data'
]) (await mkdir(join(
  artifact,
  name
)));
/**
 The runtime value.
 */
const runtime = (await Promise.all([
  join(
    origin,
    'target/debug/runtime'
  ),
  join(
    cache,
    'debug/runtime'
  )
].map(async function existingPath(path) {
  return (await pathExists(path)) ? path : ''; 
}))).find(function firstNonEmpty(path) {
  return path !== ''; 
});
/**
 The IDE logs warnings only unless RUST_LOG asks for more; this measurement reads its debug records and the
 compositor's close records, and both programs read RUST_LOG.
 */
export const environment: NodeJS.ProcessEnv = {
  ...process.env,
  SLINT_BACKEND: 'winit',
  FONTCONFIG_FILE: fontConfig,
  XDG_CONFIG_HOME: join(
    artifact,
    'config'
  ),
  XDG_CACHE_HOME: join(
    artifact,
    'cache'
  ),
  XDG_DATA_HOME: join(
    artifact,
    'data'
  ),
  RUST_LOG: 'nested_wayland_session=info,ide_app=debug,monochromatic_ide=debug'
};
if (runtime !== undefined) environment.HELIX_RUNTIME = runtime;

/**
 The cpuTicks function.

 @param pid - The pid argument.

 @returns The cpuTicks result.

 @internal
 */
export async function cpuTicks(pid: string): Promise< number > {
  /**
   The stat value.
   */
  const stat = (await readFile(
    `/proc/${  pid
       }/stat`,
    'utf8'
  ));
  /**
   The fields value.
   */
  const fields = stat.slice(stat.lastIndexOf(')') + 2)
    .split(' ');
  return Number(fields[VALUE_11]) + Number(fields[VALUE_12]);
}
/**
 The IDE's inotify watches: one `inotify wd:` line per watch in each inotify descriptor's fdinfo.
 
@param pid - The pid argument.
 
 @returns The inotifyWatches result.

 @internal
 */
export async function inotifyWatches(pid: string): Promise< number > {
  /**
   The fds value.
   */
  const fds = await Promise.all((await readdir(`/proc/${  pid  }/fd`)).map(async function inotifyFd(fd) {
    try {
      return (await readlink(`/proc/${  pid  }/fd/${  fd}`)) === 'anon_inode:inotify' ? fd : '';
    } catch (error) {
      return '';
    }
  }));
  /**
   The counts value.
   */
  const counts = await Promise.all(fds.filter(function present(fd) {
    return fd !== ''; 
  })
    .map(async function watchCount(fd) {
      return inotifyWatchCount({ fdinfo: (await readFile(
        `/proc/${  pid  }/fdinfo/${  fd}`,
        'utf8'
      )) });
    }));
  return counts.reduce(
    function sumCounts(
      total,
      count
    ) { return total + count; },
    0
  );
}
/**
 The counters of /proc/<pid>/io, of which this script reads the two named here.
 */
type ProcessIo = {
  readonly syscr: number;
  readonly rchar: number
};
/**
 The io function.

 @param pid - The pid argument.

 @returns The io result.

 @internal
 */
export async function io(pid: string): Promise< ProcessIo > {
  /**
   The lines value.
   */
  const lines = (await readFile(
    `/proc/${  pid  }/io`,
    'utf8'
  ))
    .trim()
    .split('\n')
    .map(function mapLine(line) { return line.split(': '); })
    .map(function mapKey([key, value]: readonly string[]): readonly [
      string,
      number
    ] { return [
      key ?? '',
      Number(value)
    ]; });
  /**
   The fields value.
   */
  const fields = new Map(lines);
  /**
   The syscr value.
   */
  const syscr = fields.get('syscr');
  /**
   The rchar value.
   */
  const rchar = fields.get('rchar');
  if ((syscr === undefined) || (rchar === undefined)) throw new Error(`missing syscr or rchar in /proc/${  pid  }/io`);
  return {
    syscr,
    rchar
  };
}
/**
 The ticks per second value.
 */
export const ticksPerSecond: number = Number((await spawnProcess({
  program: 'getconf',
  args: ['CLK_TCK'],
  options: { encoding: 'utf8' }
}))
  .stdout
  .trim());
/**
 Share of recent time in which some task (`some`) or every task (`full`) waited for the resource.
 
 @returns The pressure result.

 @internal
 */
export async function pressure(): Promise<Record<string, number>> {
  /**
   The shares value.
   */
  const shares = await Promise.all([
    'cpu',
    'io'
  ].map(async function mapResource(resource) { return pressureShares({
    resource,
    text: (await readFile(
      `/proc/pressure/${  resource}`,
      'utf8'
    ))
  }); }));
  /**
   The shares merged into one record.
   */
  const merged: Record<string, number> = {};
  for (const share of shares) {
    for (const [key, value] of Object.entries(share)) merged[key] = value;
  }
  return merged;
}
/**
 The control function.

 @returns The control result.

 @internal
 */
export async function control({
  socketPath,
  line
}: {
  readonly socketPath: string;
  readonly line: string
}): Promise<string> {
  /**
   The socket value.
   */
  const socket = createConnection(socketPath);
  await once(
    socket,
    'connect'
  );
  socket.write(`${line  }\n`);
  /**
   The anonymous value.
   */
  const response = await nextSocketData({ socket });
  socket.end();
  return String(response)
    .trim();
}
/**
 The round function.

 @returns The round result.

 @internal
 */
export function round({
  value,
  digits
}: {
  readonly value: number;
  readonly digits: number
}): number { return Number(value.toFixed(digits)); }
/**
 The distance from each value to the one before it.
 
@param values - The values argument.
 
 @returns The differences result.

 @internal
 */
export function differences(values: readonly number[]): number[] {
  return values.slice(1)
    .map(function mapValue(
      value,
      index
    ) { return value - (values[index] ?? value); });
}
/**
 The stampOf function.

 @param line - The line argument.

 @returns The stampOf result.

 @internal
 */
export function stampOf(line: string): number {
  return Date.parse(`${line.slice(
  0,
  VALUE_23
)  }Z`);
}

/**
 Expand every folder with real key input through the compositor's seat: Tab moves focus from the source
 to the tree, then Right expands a collapsed folder and Down moves on. Late listings shift rows under the
 focused index, which only makes the walk revisit rows, so each round presses twice the final row count.

 @internal
 */
export async function expandAll({
  socketPath,
  logPath,
  count
}: {
  readonly socketPath: string;
  readonly logPath: string;
  readonly count: number
}): Promise<void> {
  /**
   The key value.
   
   @param name - The name argument.
   */
  async function key(name: string): Promise<void> {
    /**
     The response value.
     */
    const response = await control({
      socketPath,
      line: `key ${  name}`
    });
    if (!response.startsWith('ok')) throw new Error(`Key ${  name
       } was refused: ${
       response}`);
    await wait(VALUE_8);
  }
  /**
   The watching value.
   
   @returns The watching result.
   */
  async function watching(): Promise<number> {
    return withoutColourSequences((await readFile(
      logPath,
      'utf8'
    )))
      .split('\n')
      .filter(function filterLine(line) { return line.includes('watching directory'); })
      .length;
  }
  for (let attempt = 0; (attempt < VALUE_6) && ((await watching()) < (count
    + 1)); attempt++) {
    // Tab until the tree has focus; while the source has it, these keys only move its caret.
    await key('tab');
    await key('home');
    for (let step = 0; (step < (2
      * ((VALUE_9 * count)
        + VALUE_12))) && ((await watching()) < (count
          + 1)); step++) {
      await key('right');
      await key('down');
    }
    await wait(VALUE_500);
  }
  if ((await watching()) < (count
    + 1)) throw new Error(`Only ${  await watching()
       } of ${
       count + 1
       } folders became watched; inspect ${
       logPath}`);
}
