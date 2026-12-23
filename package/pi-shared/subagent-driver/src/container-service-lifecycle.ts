/**
 What keeps a container started through the podman hand-over from outliving the unit that started it and the time bound of the
 transient service that carried the command.

 Why this lives outside the transient service's main process: a container's `conmon` is a child of the account manager's pause
 process and the container's own process runs outside the service's cgroup, so neither stopping the service nor its
 `RuntimeMaxSec` reaches the container while `KillMode=process` keeps the cleanup processes alive. Podman's own `--timeout` option
 (`podman-run(1)` and `podman-create(1)`) gives the container the same time bound as a guard of its own, and the service's
 `ExecStop=` and `ExecStopPost=` (read from `systemd.service(5)`) remove the named container before systemd's stop timeout can wait
 on a container that ignores the stop signal. `BindsTo=` and `After=` (`systemd.unit(5)`) end the transient service when the unit
 named to the hand-over ends.

 @module
 */

import {
  LAUNCH_UNIT_CPU_PERCENT,
  LAUNCH_UNIT_MEMORY,
  LAUNCH_UNIT_TASK_COUNT,
} from './send-back-launch-command.ts';
import { setenvWordsOf, } from './container-service-environment.ts';
import {
  unitPropertyWordsOf,
  unitWordsOf,
} from './unit-command-of-a-run.ts';

/**
 Minutes in an hour, which sizes the service's bound.
 */
const MINUTES_PER_HOUR = 60;

/**
 Hours in a day, which sizes the service's bound.
 */
const HOURS_PER_DAY = 24;

/**
 How long a service this program asks for may live, in seconds.

 A bound rather than a measurement: the service ends when the command it runs ends, and a run may not last longer than a day; a
 service that outlived its run would be one nothing can find, so it is ended here. The container gets the same bound through its
 own `--timeout` option.
 */
export const CONTAINER_SERVICE_SECONDS: number = HOURS_PER_DAY * MINUTES_PER_HOUR
  * MINUTES_PER_HOUR;

/**
 The kill mode the manager gives a container service, so the processes `podman` leaves to finish a command are not killed as soon as
 the client exits.

 Why: the manager's default `KillMode=control-group` killed the cleanup child, `conmon`, `fuse-overlayfs` and the network helper when
 `podman start` or `podman run` exited, leaving a stopped container with no working rootfs, and a later `podman cp` from it failed
 with `could not be found on container`. With `process`, the cleanup finished and the container ended in the `exited` state.
 */
export const KILL_MODE_OF_A_CONTAINER_SERVICE: string = 'process';

/**
 The label every container a hand-over starts carries, whose value is the hand-over service's unit name; it selects that service's
 container for removal when the service ends.
 */
export const CONTAINER_SERVICE_LABEL: string = 'pi-container-service';

/**
 The backslash systemd's quoting reads, which a word must spell out to reach the command as text.
 */
const BACKSLASH = '\\';

/**
 The double quote that wraps a systemd command word.
 */
const DOUBLE_QUOTE = '"';

/**
 The dollar sign systemd expands in an `ExecStop=` command line, which a word must double to keep as text.
 */
const DOLLAR_SIGN = '$';

/**
 What one container service property list needs to name its unit, its container's cleanup and its dependency.
 */
export type ContainerServicePropertiesRequest = {
  /**
   The unit the hand-over belongs to, which the service is bound to and stopped with.
   */
  readonly ownUnit: string;

  /**
   The hand-over transient service's unit name, which labels this hand-over's container.
   */
  readonly unitName: string;

  /**
   The account's own podman, by absolute path, which removes the container when the service ends.
   */
  readonly podman: string;

  /**
   Whether ending the owning unit stops this service, which the commands that start a container and an attached start need.
   */
  readonly bindsToOwningUnit: boolean;

  /**
   Whether the service's stop commands remove its container, which a run command carries and a create or start must not.
   */
  readonly removesItsContainer: boolean;
};

/**
 Writes one word of a systemd `ExecStop=` command line so systemd reads it as that one word.

 Why: systemd unquotes a command line with its own quoting and expands `$NAME` variables in it, so a podman path with a space, a
 quote, a backslash or a dollar sign would otherwise split or change, while a percent sign is passed literally for a property set
 through `systemd-run --property=` (measured on systemd 262; `path-in-a-unit-property` records the same for path properties).

 @param word - the word to write

 @returns the word wrapped in double quotes with its backslash, double quote and dollar sign escaped

 @example
 ```ts
 const word = systemdCommandWordOf({ word: '/data/my podman' });
 ```
 */
export function systemdCommandWordOf({ word, }: { readonly word: string },): string {
  if (word === ';') {
    return `${BACKSLASH};`;
  }
  /**
   The word with each backslash spelled out, so systemd's quoting reads it as text.
   */
  const withoutBackslashes = word.replaceAll(
    BACKSLASH,
    `${BACKSLASH}${BACKSLASH}`,
  );
  /**
   The word with each double quote spelled out too, so the quoting does not end at it.
   */
  const withoutQuotes = withoutBackslashes.replaceAll(
    DOUBLE_QUOTE,
    `${BACKSLASH}${DOUBLE_QUOTE}`,
  );
  /**
   The word with each dollar sign doubled, so systemd's variable expansion passes one dollar sign on.
   */
  const escaped = withoutQuotes.replaceAll(
    DOLLAR_SIGN,
    function doubleDollar() {
      return `${DOLLAR_SIGN}${DOLLAR_SIGN}`;
    },
  );
  return `${DOUBLE_QUOTE}${escaped}${DOUBLE_QUOTE}`;
}

/**
 Writes the command line that removes one hand-over service's container, for the service's `ExecStop=` and `ExecStopPost=`.

 The command selects the container by this hand-over's own label, so it never reaches another run's container; `--force --time=0`
 removes it at once (`podman-rm(1)`'s own example) without waiting on a container that ignores the stop signal, and `--ignore`
 makes a missing container answer zero.

 @param podman - the account podman, which removes the container

 @param unitName - the hand-over unit name that labels the container

 @returns the command line systemd runs when the service stops

 @example
 ```ts
 const line = containerCleanupCommandLineOf({ podman: '/usr/bin/podman', unitName: 'container-of-a-1', });
 ```
 */
export function containerCleanupCommandLineOf({
  podman,
  unitName,
}: {
  readonly podman: string;
  readonly unitName: string;
},): string {
  return [
    podman,
    'rm',
    '--force',
    '--time=0',
    '--ignore',
    '--filter',
    `label=${CONTAINER_SERVICE_LABEL}=${unitName}`,
  ].map(function quoted(word,) {
    return systemdCommandWordOf({ word, },);
  },)
    .join(' ',);
}

/**
 The properties one hand-over's container service carries beside its bound and caps: its type, its kill mode, its tie to the unit
 that owns the command and, when the command runs a container, the stop commands that remove the container.

 @param request - the owning unit, the service's unit name, the account podman, whether it binds to the owning unit and whether
 its stop commands remove its container

 @returns one `--property=` word per property

 @example
 ```ts
 const words = containerServiceExtraPropertiesOf({ ownUnit: 'pi-a.service', unitName: 'container-of-a-1', podman: '/usr/bin/podman', bindsToOwningUnit: true, removesItsContainer: true, });
 ```
 */
function containerServiceExtraPropertiesOf(request: ContainerServicePropertiesRequest,): readonly string[] {
  return [
    '--property=Type=exec',
    `--property=KillMode=${KILL_MODE_OF_A_CONTAINER_SERVICE}`,
    ...(request.bindsToOwningUnit ? [
      `--property=BindsTo=${request.ownUnit}`,
      `--property=After=${request.ownUnit}`,
    ] : []),
    ...(request.removesItsContainer ? [
      `--property=ExecStop=${containerCleanupCommandLineOf({
        podman: request.podman,
        unitName: request.unitName,
      },)}`,
      `--property=ExecStopPost=${containerCleanupCommandLineOf({
        podman: request.podman,
        unitName: request.unitName,
      },)}`,
    ] : []),
  ];
}

/**
 Writes the properties of one hand-over's transient container service: its bound, its kill mode, its tie to the unit that owns
 the command and, when the command runs a container, the stop commands that remove the container.

 @param request - the owning unit, the service's unit name, the account podman, whether it binds to the owning unit and whether
 its stop commands remove its container

 @returns one `--property=` word per service property

 @example
 ```ts
 const words = containerServicePropertiesOf({ ownUnit: 'pi-a.service', unitName: 'container-of-a-1', podman: '/usr/bin/podman', bindsToOwningUnit: true, removesItsContainer: true, });
 ```
 */
export function containerServicePropertiesOf(request: ContainerServicePropertiesRequest,): readonly string[] {
  return unitPropertyWordsOf({
    runtimeMaxSeconds: CONTAINER_SERVICE_SECONDS,
    limits: {
      cpuPercent: LAUNCH_UNIT_CPU_PERCENT,
      memory: LAUNCH_UNIT_MEMORY,
      taskCount: LAUNCH_UNIT_TASK_COUNT,
    },
    extraProperties: containerServiceExtraPropertiesOf(request,),
  },);
}

/**
 What writes one hand-over's transient container service unit: its properties, its folder, its environment and the account podman
 with the words the service runs.
 */
export type ContainerServiceUnitRequest = ContainerServicePropertiesRequest & {
  /**
   The folder the podman command runs in.
   */
  readonly workingFolder: string;

  /**
   Variables of the run's own environment the service is given.
   */
  readonly environment: Readonly<NodeJS.ProcessEnv>;

  /**
   The words the service runs after the account podman: its subcommand, labels, timeout and the run's arguments.
   */
  readonly programWords: readonly string[];

  /**
   Whether the caller waits for the service and reads its output.
   */
  readonly waits: boolean;
};

/**
 Writes one hand-over's transient container service unit through the shared unit helper: the guard of a run refuses a unit that
 carries no caps, and this hand-over is a unit a run's own program starts, so it carries the same caps as a send-back launch unit.

 @param request - the service's properties, folder, environment, words and whether it waits

 @returns the words after `systemd-run`

 @example
 ```ts
 const words = containerServiceUnitWordsOf({ ownUnit: 'pi-a.service', unitName: 'container-of-a-1', podman: '/usr/bin/podman', bindsToOwningUnit: true, removesItsContainer: true, workingFolder: '/repo/.claude/worktrees/pi-a', environment: { HOME: '~', }, programWords: ['run', 'alpine'], waits: true, });
 ```
 */
export function containerServiceUnitWordsOf(request: ContainerServiceUnitRequest,): readonly string[] {
  /**
   The variables of the run's own environment the service is given.
   */
  const { environment, } = request;
  /**
   The program's words after the account podman.
   */
  const { programWords, } = request;
  /**
   The program's first word, when the program takes one.
   */
  const [firstProgramWord,] = programWords;
  return unitWordsOf({
    unitName: request.unitName,
    optionOrder: [
      'slice',
      'quiet',
      'collect',
      'unit',
    ],
    runtimeMaxSeconds: CONTAINER_SERVICE_SECONDS,
    limits: {
      cpuPercent: LAUNCH_UNIT_CPU_PERCENT,
      memory: LAUNCH_UNIT_MEMORY,
      taskCount: LAUNCH_UNIT_TASK_COUNT,
    },
    extraProperties: containerServiceExtraPropertiesOf(request,),
    optionsAfterProperties: [
      ...(request.waits ? [
        '--wait',
        '--pipe',
      ] : []),
      `--working-directory=${request.workingFolder}`,
    ],
    setenvWords: setenvWordsOf({ environment, },),
    pathOfSession: environment.PATH ?? '',
    home: environment.HOME ?? '',
    node: request.podman,
    ...((firstProgramWord === undefined) ? {} : { entry: firstProgramWord, }),
    arguments: programWords.slice(1,),
  },);
}
