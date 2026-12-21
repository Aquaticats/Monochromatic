#!/usr/bin/env node
/**
 `hand-a-podman-command-to-the-manager`: the program a run's unit has first on its `PATH` under the name `podman`, which hands one
 `podman` command to a transient service of the account's manager.

 Why: a unit with any path property runs in a user namespace of its own that maps one uid, and rootless containers need a namespace
 range that one cannot give, so `podman` started inside such a unit ends with `write to uid_map failed: Operation not permitted`. A
 service the manager starts for the run is outside that namespace and outside the unit's mounts, so `podman` there works as it does
 for any session. Two reviews measured both halves: the run's unit in a namespace of its own, and a service it asked for in the
 account's.

 What stays as it was: the checkout is still read-only for the run's own processes, and this program loosens no path property.

 What it deliberately does not do: build a shell line out of the arguments. Every argument is handed to the manager as one argument,
 so a path with a space, a quote or a `$` reaches `podman` as the run wrote it.

 What it refuses: a command that would reach a container another run owns, or that podman cannot say what it would reach. It asks
 podman for the account's containers through the same manager route, before the run's own command is handed on, and ends a refusal
 with its own status (`PODMAN_GUARD_REFUSAL_EXIT_STATUS`) and a sentence naming the protected container and its run. Commands that
 reach only the run's own containers, and every command outside the guarded shapes, still go through unchanged. A command that only
 asks for podman's version or help starts no container, so it still answers outside a run's unit; a container command outside one
 is refused because there is no run's unit to label the container with.

 What ends the container: the service's own stop commands and its tie to the unit that owns the command, plus podman's own time
 bound. A container's `conmon` is a child of the manager's pause process and the container's own process runs outside the unit's
 cgroup, so stopping the service alone leaves it running. Every container this program runs carries a label naming the run's own
 unit, which is found from the process's ancestors when the command runs in a scope the run started, and that unit is the one the
 launcher's cleanup and the guard use (`the-run-unit-of-a-hand-over.ts`). A run service also carries `ExecStop=` and `ExecStopPost=`
 that remove its container by its own service label; a create or start service is bound to the run's unit without a stop removal, so
 a stopped container stays for a later `podman cp` (`container-service-lifecycle.ts`). Podman's `--timeout` gives the container the
 same time bound as the service.

 What keeps the cleanup alive: the service is given `KillMode=process`, because the manager's default `KillMode=control-group` kills
 the processes `podman` leaves to finish a command (`conmon`, `fuse-overlayfs`, the network helper and the cleanup child) the moment
 the client exits. That left a stopped container whose rootfs was gone while its record still named the merged folder, so `podman cp`
 from it could not find a file that was there.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import { once } from 'node:events';
import { readFile, } from 'node:fs/promises';
import { dirname, } from 'node:path';
import { randomUUID, } from 'node:crypto';
import {
  containerNameOf,
  runNameOf,
} from './a-container-name-of-a-run.ts';
import { AGENT_WORK_SLICE, } from './agent-work-slice.ts';
import {
  CONTAINER_SERVICE_LABEL,
  CONTAINER_SERVICE_SECONDS,
  containerServicePropertiesOf,
} from './container-service-lifecycle.ts';
import {
  setenvWordsOf,
  stringsOfEnvironment,
} from './container-service-environment.ts';
import { refusalOfAPodmanCommandThatReachesOthers, } from './the-containers-a-podman-command-reaches.ts';
import { PODMAN_GUARD_REFUSAL_EXIT_STATUS, } from './refusal-of-a-podman-command-that-reaches-the-containers-of-others.ts';
import { runUnitOfAHandOver, } from './the-run-unit-of-a-hand-over.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import { accountPodmanOf, } from './the-account-podman-of-a-run.ts';
import { runtimeDirectoryTheManagerKeepsItsSocketIn, } from './the-user-manager-this-machine-has.ts';

export * from './the-account-podman-of-a-run.ts';

/**
 How many characters of a fresh identifier the service's name carries, which is enough to tell two of them apart.
 */
const NAME_IDENTIFIER_CHARACTERS = 8;



/**
 The label every container this program starts carries, whose value is the unit it was started for.
 */
export const CONTAINER_LABEL_OF_A_RUN: string = 'pi-container-of';

export { VARIABLES_A_SERVICE_GETS, } from './container-service-environment.ts';

/**
 What the account's manager is asked for one `podman` command.
 */
export type ContainerServiceRequest = {
  /**
   The unit this program runs in, which the container's label names, and nothing when this program is run outside a unit.
   */
  readonly ownUnit: string;

  /**
   The arguments the run gave, one for one.
   */
  readonly words: readonly string[];

  /**
   The folder the command runs in, which is where the run asked for it.
   */
  readonly workingFolder: string;

  /**
   Variables of the run's own environment that the service is given, by name.
   */
  readonly environment: Readonly<NodeJS.ProcessEnv>;

  /**
   The unit name the service gets, which the caller makes unique.
   */
  readonly unitName: string;

  /**
   The account's own `podman`, by absolute path: the service must not find this program again, which would ask for a service from
   inside a service for ever.
   */
  readonly podman: string;
};

/**
 What one hand-over is: the words of the service, and what the program prints before it.
 */
export type ContainerHandOver = {
  /**
   The program to run.
   */
  readonly command: string;

  /**
   Its arguments, each one the run wrote.
   */
  readonly words: readonly string[];

  /**
   Whether the program waits for the service, which a detached container does not.
   */
  readonly waits: boolean;

  /**
   The container's name, which a detached `podman run` prints instead of an id, and nothing when it is not detached.
   */
  readonly containerName: string;
};

/**
 The spellings that ask podman for its version or help, which start no container and need no run's unit.
 */
const WORDS_ASKING_FOR_VERSION_OR_HELP: ReadonlySet<string> = new Set([
  '--version',
  '-v',
  'version',
  '--help',
  '-h',
  'help',
],);

/**
 Says whether the words only ask podman for its version or help.

 @param words - the arguments the run gave `podman`, one for one

 @returns whether a word asks for version or help
 */
function asksForVersionOrHelp({ words, }: { readonly words: readonly string[] },): boolean {
  return words.some(function isAQuestion(word,) {
    return WORDS_ASKING_FOR_VERSION_OR_HELP.has(word,);
  },);
}

/**
 Builds what one `podman` command becomes: a service of the account's manager, which runs the account's own `podman`.

 @param request - the run's unit, its arguments, the folder, the variables and the service's name

 @returns the program and its words, whether it waits, and the container's name when the run asked for a detached one

 @throws Error when the run's unit cannot be read for a command that needs it, because a container that is labelled with no unit
 belongs to no run

 @example
 ```ts
 const handOver = handOverOf({ ownUnit: 'pi-a.service', words: ['run', '--rm', 'alpine', '/bin/true'], workingFolder: '/repo/.claude/worktrees/pi-a', environment: { HOME: '~', }, unitName: 'a-container-1', podman: '/usr/bin/podman', });
 ```
 */
export function handOverOf(request: ContainerServiceRequest,): ContainerHandOver {
  /**
   The arguments as the run wrote them, without the flag this program replaces.
   */
  const words = request.words
    .filter(function keepsEverythingButDetach(word,) {
      return (word !== '--detach') && (word !== '-d');
    },);
  /**
   Whether these words start a container at all, which is what the label belongs on.
   */
  const startsAContainer = [
    'run',
    'create',
  ].includes(words[0] ?? '',);
  if ((request.ownUnit === '') && (startsAContainer || (!asksForVersionOrHelp({ words: request.words, },)))) {
    throw new Error(
      'this program hands a container to the account\'s manager, and it cannot say which unit of a run to label that container with: it was run outside any unit of a run. Start the run in its unit, or run podman itself.',
    );
  }
  /**
   Whether the run asked for a container that outlives the command.
   */
  const detached = (request.words
    .some(function isDetach(word,) {
      return (word === '--detach') || (word === '-d');
    },))
    && ((request.words[0] === 'run') || (request.words[0] === 'create'));
  /**
   Whether the run named the container itself, in which case its name is its own business.
   */
  const named = request.words
    .some(function namesTheContainer(word,) {
      return (word === '--name') || (word.startsWith('--name=',));
    },);
  /**
   The container's name, which a detached run is told; empty when this command starts no detached container.
   */
  /**
   The container's name, which a detached run is told.
   */
  const containerName = ((detached && (!named))
    ? containerNameOf({
      ownUnit: request.ownUnit,
      words: request.words,
    },)
    : '');
  /**
   Whether these words run a container, which is what puts its removal in the service's stop commands.
   */
  const runsAContainer = (words[0] ?? '') === 'run';
  /**
   Whether ending the run's unit stops this service: a command that starts a container and an attached start wait on a container
   that a manager may keep running outside their own service.
   */
  const bindsToOwningUnit = startsAContainer || ((words[0] ?? '') === 'start');
  return {
    command: 'systemd-run',
    words: [
      '--user',
      `--slice=${AGENT_WORK_SLICE}`,
      '--quiet',
      '--collect',
      `--unit=${request.unitName}`,
      ...containerServicePropertiesOf({
        ownUnit: request.ownUnit,
        unitName: request.unitName,
        podman: request.podman,
        bindsToOwningUnit,
        removesItsContainer: runsAContainer,
      },),
      ...(detached ? [] : [
        '--wait',
        '--pipe',
      ]),
      `--working-directory=${request.workingFolder}`,
      ...setenvWordsOf({ environment: request.environment, },),
      request.podman,
      ...words.slice(
        0,
        1,
      ),
      ...(startsAContainer ? [
        `--label=${CONTAINER_LABEL_OF_A_RUN}=${request.ownUnit}`,
        ...(runsAContainer ? [`--label=${CONTAINER_SERVICE_LABEL}=${request.unitName}`] : []),
        `--timeout=${String(CONTAINER_SERVICE_SECONDS,)}`,
      ] : []),
      ...words.slice(1,),
    ],
    waits: !detached,
    containerName,
  };
}

/**
 Adds the user manager's runtime directory to an environment that lacks one, when the account's standard runtime folder holds
 the manager's own socket.

 Why: Pants fingerprints a `system_binary` candidate with no `PATH`, `XDG_RUNTIME_DIR` or `DBUS_SESSION_BUS_ADDRESS`, so
 `systemd-run` would find no manager to ask without the folder its socket lives in.

 @param environment - this program's own environment

 @returns that environment, with `XDG_RUNTIME_DIR` added when it names the manager's socket
 */
async function managerEnvironmentOf({ environment }: { readonly environment: Readonly<NodeJS.ProcessEnv> },): Promise<Readonly<NodeJS.ProcessEnv>> {
  if ((environment.XDG_RUNTIME_DIR !== undefined) && (environment.XDG_RUNTIME_DIR !== '')) {
    return environment;
  }
  /**
   What the account manager's standard runtime folder holds.
   */
  const standard = await runtimeDirectoryTheManagerKeepsItsSocketIn({
    runtimeDirectory: `/run/user/${String(process.geteuid?.() ?? 0,)}`,
  },);
  if (standard.runtimeDirectory === undefined) {
    return environment;
  }
  return {
    ...environment,
    XDG_RUNTIME_DIR: standard.runtimeDirectory,
  };
}

/**
 Turns the environment a child program is started with into its string map, leaving out an empty `PATH` so the operating
 system's default search can find the manager's own `systemd-run`.

 @param environment - this program's own environment

 @returns the child's environment variables
 */
function childEnvironmentOf({ environment }: { readonly environment: Readonly<NodeJS.ProcessEnv> },): Record<string, string> {
  /**
   Every set variable, without an empty `PATH`.
   */
  const strings = stringsOfEnvironment({ environment, },);
  if (strings.PATH === '') {
    delete strings.PATH;
  }
  return strings;
}

/**
 Hands the run's `podman` command to a service of the account's manager, and answers with what that command answered.

 @param request - the arguments the run gave, this program's own environment, its working folder, its cgroup file and the process
 folder and number of any fixture process tree

 @returns the status the command ended with, what a detached container is called, and the refusal when the guard refused it

 @throws Error when the run's unit cannot be read, when the account's podman is not on the path, and when the manager cannot be asked

 @example
 ```ts
 const answered = await handTheCommandToTheManager({ words: ['run', '--rm', 'alpine', '/bin/true'], environment: process.env, workingFolder: process.cwd(), cgroup: '0::/pi-a.service', });
 ```
 */
export async function handTheCommandToTheManager(request: {
  /**
   The arguments the run gave, one for one.
   */
  readonly words: readonly string[];

  /**
   This program's own environment, from which four variables are passed on.
   */
  readonly environment: Readonly<NodeJS.ProcessEnv>;

  /**
   The folder the run asked for the command to run in.
   */
  readonly workingFolder: string;

  /**
   The text of this program's own cgroup file.
   */
  readonly cgroup: string;

  /**
   The folder holding one record folder per process, which a test points at a fixture tree of its own.
   */
  readonly processFolder?: string;

  /**
   The process number whose parent chain is read, which a test points at its fixture process.
   */
  readonly processNumber?: number;
},): Promise<{
  readonly status: number;
  readonly containerName: string;
  readonly refusal?: string;
}> {
  /**
   The unit of the run this program belongs to, which the container's label and the guard's ownership carry.
   */
  const ownUnit = await runUnitOfAHandOver({
    cgroup: request.cgroup,
    ...((request.processFolder === undefined) ? {} : { processFolder: request.processFolder }),
    ...((request.processNumber === undefined) ? {} : { processNumber: request.processNumber }),
  },);
  /**
   The run's own name, which the service's name carries.
   */
  const runName = runNameOf({ ownUnit, },);
  /**
   The service's name, which says it carries a container of that run and is unique to this command.
   */
  const unitName = `container-of-${runName}-${randomUUID()
    .slice(
      0,
      NAME_IDENTIFIER_CHARACTERS,
    )}`;
  /**
   The environment the manager is asked with, carrying `XDG_RUNTIME_DIR` when the account's standard runtime folder holds its
   socket.
   */
  const managerEnvironment = await managerEnvironmentOf({ environment: request.environment, },);
  /**
   The account's own `podman`, and the search path that finds it rather than this program.
   */
  const account = await accountPodmanOf({
    path: managerEnvironment
      .PATH
      ?? '',
    ownFolder: dirname(process.argv[1] ?? '',),
  },);
  /**
   What the guard decided: the refusal, or that this command may go on to podman.
   */
  const guardDecision = await refusalOfAPodmanCommandThatReachesOthers({
    words: request.words,
    ownUnit,
    ask: function askPodman(query,) {
      /**
       The service that asks podman this one listing question, unique to it.
       */
      const queryUnitName = `container-check-of-${runName}-${randomUUID()
        .slice(
          0,
          NAME_IDENTIFIER_CHARACTERS,
        )}`;
      /**
       The listing command handed to the manager, which runs it outside this unit as every other podman command is run.
       */
      const queryHandOver = handOverOf({
        ownUnit,
        words: query.words,
        // The listing needs no worktree, and a Podman whose pause process cannot see a worktree mounted later still answers ps.
        workingFolder: '/',
        environment: {
          ...managerEnvironment,
          PATH: account.path,
        },
        unitName: queryUnitName,
        podman: account.podman,
      },);
      return runCommandWithChildProcess({
        command: queryHandOver.command,
        words: queryHandOver.words,
        environment: childEnvironmentOf({ environment: managerEnvironment, },),
      },);
    },
  },);
  if ('refusal' in guardDecision) {
    return {
      status: PODMAN_GUARD_REFUSAL_EXIT_STATUS,
      containerName: '',
      refusal: guardDecision.refusal,
    };
  }
  /**
   What this command becomes.
   */
  const handOver = handOverOf({
    ownUnit,
    words: request.words,
    workingFolder: request.workingFolder,
    environment: {
      ...managerEnvironment,
      PATH: account.path,
    },
    unitName,
    podman: account.podman,
  },);
  /**
   The program, with this process's own standard input, output and error, so no byte of them is copied or re-encoded.
   */
  const answered = spawn(
    handOver.command,
    [...handOver.words,],
    {
      stdio: 'inherit',
      env: childEnvironmentOf({ environment: managerEnvironment, },),
    },
  );
  // The manager is asked once; a question that never answers is not retried here, because the run's unit bounds this program.
  await once(
    answered,
    'exit',
  );
  if (handOver.containerName !== '') {
    // A detached container is run in the foreground inside its service, so the run learns its name rather than an id that would
    // name a container this program never created.
    if (answered.exitCode === 0) {
      process.stdout
        .write(`${handOver.containerName}\n`,);
    }
    return {
      status: (answered.exitCode ?? (-1)),
      containerName: handOver.containerName,
    };
  }
  return {
    status: (answered.exitCode ?? (-1)),
    containerName: '',
  };
}

// Running as a program: hand this command over, and leave with what it answered. When this file is imported, as the tests do, this
// block does nothing because the condition below is false.
if ((process.argv[1] ?? '').endsWith('/podman',)) {
  /**
   What the command answered, whose status is what a run reads.
   */
  const answered = await handTheCommandToTheManager({
    words: process.argv
      .slice(2,),
    environment: process.env,
    workingFolder: process.cwd(),
    cgroup: await readFile(
      '/proc/self/cgroup',
      'utf8',
    ),
  },);
  if (answered.refusal !== undefined) {
    process.stderr
      .write(`${answered.refusal}\n`,);
  }
  process.exitCode = answered.status;
}
