/**
 The names, paths, limits and rendered text of the three systemd user units of the hooks service: the socket that starts it on
 the first question, the service that answers the two hooks, and the template that posts a desktop notification when either
 fails. `installing-the-hooks-service.ts` writes, removes and checks them, and `install-the-hooks-service.ts` is the command a
 person runs.

 Every path here is derived from the home and the checkout it is given, never from the environment, so a home named on the command
 line names every path the units land in and none of the account's own.

 @module
 */

import {
  join,
} from 'node:path';
import {
  renderedTemplateOf,
} from '@monochromatic-dev/installing-a-user-unit-core-ts/ts';
import {
  WORKER_THREADPOOL_SIZE,
} from './worker-pool-types.ts';

export { INTERPRETER_NAME, } from '@monochromatic-dev/installing-a-user-unit-core-ts/ts';

//region The names and paths of the units

/**
 The folder of this package's unit sources, below the checkout the units describe.
 */
export const UNIT_SOURCE_FOLDER_PARTS: readonly string[] = [
  'package',
  'claude-code-plugin',
  'hooks-answered-by-one-service',
  'systemd',
];

/**
 The socket unit systemd starts on the first question after login.
 */
export const SOCKET_UNIT_NAME: string = 'claude-code-hooks.socket';

/**
 The service unit the socket starts.
 */
export const SERVICE_UNIT_NAME: string = 'claude-code-hooks.service';

/**
 The template unit both of the others name in OnFailure=.
 */
export const ALERT_UNIT_NAME: string = 'claude-code-hooks-alert@.service';

/**
 The OnFailure= target of the socket and the service, which names the alert template and the failed unit through `%n`.
 */
export const ALERT_ON_FAILURE: string = 'claude-code-hooks-alert@%n.service';

/**
 The command a person types to install the units, which every report that names a step names.
 */
export const INSTALL_COMMAND: string
  = 'node package/claude-code-plugin/hooks-answered-by-one-service/bundle/node/install-the-hooks-service.mjs --install';

/**
 The program the service runs, below the checkout: the committed bundle of the main checkout.
 */
export const SERVICE_BUNDLE_PARTS: readonly string[] = [
  'package',
  'claude-code-plugin',
  'hooks-answered-by-one-service',
  'bundle',
  'node',
  'index.mjs',
];

/**
 The program the failure alert runs to post a desktop notification, below the checkout.
 */
export const POST_NOTIFICATION_PROGRAM_PARTS: readonly string[] = [
  'package',
  'desktop-notification',
  'core',
  'src',
  'bin',
  'post-notification.ts',
];

/**
 The loopback port of the socket, below the range Linux gives out by itself.

 Measured on 2027-01-02T00:35:17-05:00: `/proc/sys/net/ipv4/ip_local_port_range` held 32768 60999, `/etc/services` had no
 entry for 27411, no configuration of this repository named it, and `ss --listening --tcp --numeric` listed nothing on it.
 */
export const SERVICE_PORT: number = 27_411;

/**
 The address the service answers on, as Claude Code's HTTP hook settings name it.
 */
export const SERVICE_BASE_URL: string = `http://127.0.0.1:${String(SERVICE_PORT,)}`;

/**
 Seconds Claude Code waits for one HTTP hook question before it stops waiting and runs the command unchecked.

 The install program prints this as `timeout` in the handler settings, and the owner's settings hold ten seconds.
 */
export const CLAUDE_CODE_HOOK_TIMEOUT_SECONDS: number = 10;

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Milliseconds the service answers before Claude Code's timeout, so the answer reaches the caller in time.
 */
const ANSWER_BEFORE_CALLER_TIMEOUT_MS = 2_000;

/**
 Milliseconds from a question's arrival until the service answers it, waiting in the queue included.

 Two seconds below Claude Code's ten-second timeout so the answer reaches the caller before it stops waiting; an entry
 whose own bound is shorter keeps that shorter bound.
 */
export const QUESTION_ANSWER_BOUND_MS: number = (CLAUDE_CODE_HOOK_TIMEOUT_SECONDS * MILLISECONDS_PER_SECOND)
  - ANSWER_BEFORE_CALLER_TIMEOUT_MS;

/**
 The resource caps of the service, sized from a measurement of the real bundle on 2027-01-02 and explained beside each value in
 `systemd/claude-code-hooks.service`.

 Measured at 2027-01-02T07:04:17-05:00 with the bundle in a throwaway home on a port of its own and `UV_THREADPOOL_SIZE=9`:
 with all eight workers busy it held VmHWM 203868 kB (about 199.1 MiB) and 23 threads; after a start and 1000 guardrail
 questions it held VmHWM 159584 kB (about 155.8 MiB) and 19 threads.

 - `MEMORY_MAX`: 640M is a little over three times the larger peak of 203868 kB.
 - `MEMORY_SWAP_MAX`: the same value, so the whole allowance is twice the larger peak and a runaway service cannot page the
   machine out.
 - `TASKS_MAX`: 128 is over five times the peak of 23 threads.
 - `NOFILE_LIMIT`: well above the file descriptors the service can hold open, so a full table cannot close a client without a
   word and let its command run unchecked.
 */
export const SERVICE_LIMITS: Readonly<Record<string, string>> = {
  MEMORY_MAX: '640M',
  MEMORY_SWAP_MAX: '640M',
  TASKS_MAX: '128',
  NOFILE_LIMIT: '65536',
};

/**
 The lines a person puts in ~/.claude/settings.json, with this service's address, which the install prints.
 */
export const CLAUDE_CODE_SETTINGS_LINES: string = `{
  "type": "http",
  "url": "${SERVICE_BASE_URL}/bash-output-filter",
  "timeout": ${String(CLAUDE_CODE_HOOK_TIMEOUT_SECONDS,)},
  "headers": {
    "x-monochromatic-bash-blocking-timeout-enabled": "$MONOCHROMATIC_BASH_BLOCKING_TIMEOUT_ENABLED",
    "x-claude-code-disable-background-tasks": "$CLAUDE_CODE_DISABLE_BACKGROUND_TASKS"
  },
  "allowedEnvVars": [
    "MONOCHROMATIC_BASH_BLOCKING_TIMEOUT_ENABLED",
    "CLAUDE_CODE_DISABLE_BACKGROUND_TASKS"
  ]
}`;

//endregion

//region Rendering the units

/**
 What the unit templates are rendered with: the checkout the units name, the interpreter and the program the service runs, and the
 address, caps and notification program of the units.

 @param repository - the main checkout

 @param node - the interpreter's path, as the installing `PATH` names it

 @returns the value of every placeholder of the three templates

 @example
 ```ts
 const values = valuesOf({ repository: '/r', node: '/usr/bin/node', },);
 ```
 */
export function valuesOf({
  repository,
  node,
}: {
  readonly repository: string;
  readonly node: string;
},): Readonly<Record<string, string>> {
  return {
    REPOSITORY: repository,
    NODE: node,
    PORT: String(SERVICE_PORT,),
    ALERT_ON_FAILURE,
    BUNDLE: join(
      repository,
      ...SERVICE_BUNDLE_PARTS,
    ),
    POST_NOTIFICATION_PROGRAM: join(
      repository,
      ...POST_NOTIFICATION_PROGRAM_PARTS,
    ),
    UV_THREADPOOL_SIZE: String(WORKER_THREADPOOL_SIZE,),
    ...SERVICE_LIMITS,
  };
}

/**
 The text of the three units, rendered for one account and one checkout.

 @param repository - the main checkout the units describe

 @param values - what every placeholder is replaced with

 @returns each unit's name and the text to write

 @throws Error when a template cannot be read or rendered

 @example
 ```ts
 const units = await renderedUnitsOf({ repository: '/repo', values, },);
 ```
 */
export async function renderedUnitsOf({
  repository,
  values,
}: {
  readonly repository: string;
  readonly values: Readonly<Record<string, string>>;
},): Promise<ReadonlyMap<string, string>> {
  /**
   Each unit's name with the text its template is rendered to, the three read and rendered side by side.
   */
  const rendered = await Promise.all([
    SOCKET_UNIT_NAME,
    SERVICE_UNIT_NAME,
    ALERT_UNIT_NAME,
  ].map(async function renderOne(unitName,): Promise<readonly [
    string,
    string
  ]> {
    return [
      unitName,
      await renderedTemplateOf({
        path: join(
          repository,
          ...UNIT_SOURCE_FOLDER_PARTS,
          unitName,
        ),
        values,
      },),
    ];
  },),);
  return new Map(rendered,);
}

/**
 The path of the service bundle below a checkout, which has to exist for the service to start.

 @param repository - the main checkout

 @returns the bundle's path

 @example
 ```ts
 serviceBundleOf({ repository: '/repo', }); // '/repo/package/.../bundle/node/index.mjs'
 ```
 */
export function serviceBundleOf({ repository, }: { readonly repository: string },): string {
  return join(
    repository,
    ...SERVICE_BUNDLE_PARTS,
  );
}

/**
 The path of the notification program below a checkout, which the failure alert runs.

 @param repository - the main checkout

 @returns the program's path

 @example
 ```ts
 notificationProgramOf({ repository: '/repo', });
 ```
 */
export function notificationProgramOf({ repository, }: { readonly repository: string },): string {
  return join(
    repository,
    ...POST_NOTIFICATION_PROGRAM_PARTS,
  );
}


//endregion
