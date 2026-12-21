/**
 Ends a run's own scopes and units: reads the list its guard wrote for each `systemd-run --user` call it let through, asks the
 manager for the control group of each unit still there, and writes `1` to that control group's `cgroup.kill` (falling back to
 `systemctl --user kill --signal=SIGKILL <unit>` where the cgroup file cannot be written).

 This is the second half of the guard's caps: a unit whose `RuntimeMaxSec` is its own deadline is bounded by the manager, and the
 driver ends the units still running when the run ends earlier, so no scope outlives its run. No process is found or signalled one by
 one: the whole control group ends at once.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import { unitOfThisProcess, } from './a-container-name-of-a-run.ts';
import { CGROUP_ROOT, } from './cpu-of-a-start.ts';
import { errorCodeOf, } from './error-code-of.ts';
import {
  UNITS_STARTED_FILE_NAME,
  isSharedLibvirtService,
} from './names-of-the-stand-ins.ts';
import { driverLogger, } from './the-logger-a-driver-reports-through.ts';
import { cgroupOf, } from './work-the-run-left-running.ts';
import {
  type CommandOutput,
  type RunCommand,
  runCommandWithChildProcess,
} from './run-command.ts';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 Words a manager answer carries when the unit it was asked about is no longer loaded, so there is nothing left to end.
 */
const WORDS_OF_A_UNIT_THAT_IS_GONE: readonly string[] = [
  'could not be found',
  'not loaded',
  'not-found',
];

/**
 What reading a run's units manifest gave: its text, that no manifest is there, or the problem reading it gave.
 */
type ManifestRead =
  | { readonly text: string }
    | { readonly problem: string }
    | { readonly absent: true };

/**
 What ending the units of one run did.
 */
export type UnitsEnded = {
  /**
   The units this ended, in the order the manifest names them.
   */
  readonly ended: readonly string[];

  /**
   What could not be ended or asked about, one line each.
   */
  readonly problems: readonly string[];
};

/**
 Reads the unit names a run's guard wrote for the units it let start.

 A line that is not a whole JSON object naming a non-empty `unit` is left out, because a writer killed between two instructions can
 leave a partial last line and that is no unit any call started.

 @param text - the manifest file's text

 @returns the unit names, each once, in the order they were written

 @example
 ```ts
 const units = unitsRecordedIn({ text: '{"unit":"probe.scope"}\n', }); // ['probe.scope']
 ```
 */
export function unitsRecordedIn({ text }: { readonly text: string },): readonly string[] {
  /**
   The names read so far, each once.
   */
  const units: string[] = [];
  /**
   The names already taken, so a unit a call named twice is ended once.
   */
  const seen = new Set<string>();
  for (const line of text.split('\n',)) {
    if (line.trim() === '') {
      continue;
    }
    try {
      /**
       One line's value, of any shape.
       */
      const value: unknown = JSON.parse(line,);
      if (((typeof value) !== 'object') || (value === null)) {
        continue;
      }
      /**
       The unit name the line holds, when it holds one.
       */
      const unit: unknown = Reflect.get(
        value,
        'unit',
      );
      if (
        ((typeof unit) === 'string')
          && (unit !== '')
          && (!seen.has(unit,))
      ) {
        seen.add(unit,);
        units.push(unit,);
      }
    }
    catch (error) {
      // A line cut in the middle of a write is no unit: the manifest is an append-only record, and its last line may be partial.
      if (!(error instanceof SyntaxError)) {
        throw error;
      }
      /**
       The logger of this function's own lines.
       */
      const l = tagged({
        l: driverLogger,
        tag: unitsRecordedIn.name,
      },);
      l.error(`ignored a partial line of the units manifest: ${caughtValueText(error,)}`,);
    }
  }
  return units;
}

/**
 Reads the fields one `systemctl show` answer printed, each `Name=Value` line into a map.

 @param shown - what `systemctl show` printed

 @returns the fields by name

 @example
 ```ts
 const fields = fieldsOfShow({ shown: 'ActiveState=active\nControlGroup=/a.scope\n', });
 ```
 */
function fieldsOfShow({ shown }: { readonly shown: string },): ReadonlyMap<string, string> {
  /**
   Every field read so far.
   */
  const fields = new Map<string, string>();
  for (const line of shown.split('\n',)) {
    /**
     Where the field's name ends.
     */
    const equals = line.indexOf('=',);
    if (equals === (-1)) {
      continue;
    }
    fields.set(
      line.slice(
        0,
        equals,
      ),
      line.slice(equals + 1,),
    );
  }
  return fields;
}

/**
 Says whether an answer of the manager says the unit it was asked about is no longer loaded.

 @param output - what the manager printed

 @returns whether the unit is gone

 @example
 ```ts
 const gone = saysTheUnitIsGone({ output: 'Unit probe.scope could not be found.', });
 ```
 */
function saysTheUnitIsGone({ output }: { readonly output: string },): boolean {
  /**
   The output in lowercase, so a sentence of the manager matches whatever case its words carry.
   */
  const lowered = output.toLowerCase();
  return WORDS_OF_A_UNIT_THAT_IS_GONE.some(function appears(word,) {
    return lowered.includes(word,);
  },);
}

/**
 Ends one unit through its own control group's `cgroup.kill`, or through `systemctl --user kill --signal=SIGKILL <unit>` when the
 cgroup file cannot be written.

 @param unit - the unit's name

 @param run - how one command is run

 @param cgroupRoot - where the unified control-group hierarchy is mounted

 @returns the unit this ended, or the problem that kept it from ending

 @example
 ```ts
 const answer = await endOneUnit({ unit: 'probe.scope', run: runCommandWithChildProcess, cgroupRoot: '/sys/fs/cgroup', });
 ```
 */
async function endOneUnit({
  unit,
  run,
  cgroupRoot,
}: {
  readonly unit: string;
  readonly run: RunCommand;
  readonly cgroupRoot: string;
}): Promise<{ readonly ended?: string } | { readonly problem: string }> {
  /**
   What the manager says about the unit's state and control group.
   */
  const shown: CommandOutput = await run({
    command: 'systemctl',
    words: [
      '--user',
      'show',
      '--no-pager',
      '--property=Id',
      '--property=LoadState',
      '--property=ActiveState',
      '--property=ControlGroup',
      unit,
    ],
  },);
  if (shown.status !== 0) {
    /**
     What the manager printed about its refusal.
     */
    const output = `${shown.stdout}${shown.stderr}${shown.problem ?? ''}`;
    return saysTheUnitIsGone({ output, }) ? {} : { problem: `${unit}: could not ask the manager about it (${output.trim()})`, };
  }
  /**
   The fields of the manager's answer.
   */
  const fields = fieldsOfShow({ shown: shown.stdout, },);
  /**
   Where the unit's own control group stands.
   */
  const controlGroup = fields.get('ControlGroup',) ?? '';
  /**
   The unit's high-level state.
   */
  const activeState = fields.get('ActiveState',) ?? '';
  if ((fields.get('LoadState',) === 'not-found') || ((controlGroup === '') && ((activeState === 'inactive') || (activeState === 'failed')))) {
    return {};
  }
  if (controlGroup !== '') {
    /**
     The control group's path inside the cgroup hierarchy.
     */
    const inside = controlGroup.startsWith('/',) ? controlGroup.slice(1,) : controlGroup;
    try {
      await writeFile(
        `${cgroupRoot}/${inside}/cgroup.kill`,
        '1',
      );
      return { ended: unit, };
    }
    catch (error) {
      // A cgroup that cannot be written, such as one this account may not change, falls back to the manager's own kill of the unit
      // below; any error is kept there if that route also fails.
      /**
       The logger of this function's own lines.
       */
      const l = tagged({
        l: driverLogger,
        tag: endOneUnit.name,
      },);
      l.error(`could not write cgroup.kill for ${unit}, falling back to systemctl: ${caughtValueText(error,)}`,);
    }
  }
  /**
   What the manager answered the unit's kill with.
   */
  const killed = await run({
    command: 'systemctl',
    words: [
      '--user',
      'kill',
      '--signal=SIGKILL',
      unit,
    ],
  },);
  if (killed.status === 0) {
    return { ended: unit, };
  }
  /**
   What the manager printed about the kill.
   */
  const output = `${killed.stdout}${killed.stderr}${killed.problem ?? ''}`;
  return saysTheUnitIsGone({ output, }) ? {} : { problem: `${unit}: systemctl --user kill --signal=SIGKILL could not end it (${output.trim()})`, };
}

/**
 Reads the manifest file a run's guard wrote.

 @param manifest - the manifest file's path

 @returns the manifest's text, whether no manifest is there, or the problem reading it gave

 @example
 ```ts
 const read = await manifestTextIn({ manifest: '/runs/a-1/system-manager-units.jsonl', });
 ```
 */
async function manifestTextIn({ manifest }: { readonly manifest: string },): Promise<ManifestRead> {
  try {
    return { text: await readFile(
      manifest,
      'utf8',
    ), };
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return { absent: true, };
    }
    return { problem: `could not read ${manifest}: ${String(error,)}`, };
  }
}

/**
 Ends the units a run owns, excluding the driver itself and the shared libvirt daemon.

 @param runFolder - the folder this run writes, which holds the manifest

 @param run - how one command is run, which a test replaces

 @param cgroupRoot - where the unified control-group hierarchy is mounted

 @param processFolder - the folder holding the process records

 @returns the units ended and any problem that kept one from ending

 @example
 ```ts
 const answer = await endTheUnitsOfARun({ runFolder: '/runs/a-1', run: runCommandWithChildProcess, });
 ```
 */
export async function endTheUnitsOfARun({
  runFolder,
  run = runCommandWithChildProcess,
  cgroupRoot = CGROUP_ROOT,
  processFolder = '/proc',
}: {
  readonly runFolder: string;
  readonly run?: RunCommand;
  readonly cgroupRoot?: string;
  readonly processFolder?: string;
}): Promise<UnitsEnded> {
  /**
   The manifest file the guard wrote.
   */
  const manifest = join(
    runFolder,
    UNITS_STARTED_FILE_NAME,
  );
  /**
   What reading the manifest gave.
   */
  const read = await manifestTextIn({ manifest, },);
  if ('absent' in read) {
    return {
      ended: [],
      problems: [],
    };
  }
  if ('problem' in read) {
    return {
      ended: [],
      problems: [read.problem,],
    };
  }
  /**
   The unit this driver itself runs in, which is never this list's to end.
   */
  const ownUnit = unitOfThisProcess(await cgroupOf({
    processFolder,
    entry: 'self',
  },),);
  /**
   Old guards recorded the shared service too. Exclude it before asking the manager
   for a control group, even when the guard that wrote the file was replaced.
   */
  const units = unitsRecordedIn({ text: read.text, },)
    .filter(function ownedByThisRun(unit,) {
      return (unit !== ownUnit) && (unit !== '') && !isSharedLibvirtService(unit,);
    },);
  /**
   What each unit came to.
   */
  const answers = await Promise.all(units.map(async function endIt(unit,) {
    return await endOneUnit({
      unit,
      run,
      cgroupRoot,
    },);
  },),);
  return {
    ended: answers.flatMap(function endedOf(answer,) {
      return ('ended' in answer) ? [answer.ended,] : [];
    },),
    problems: answers.flatMap(function problemOf(answer,) {
      return ('problem' in answer) ? [answer.problem,] : [];
    },),
  };
}
