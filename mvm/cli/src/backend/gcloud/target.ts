/**
 Resolving the machine one follow-up command reaches: its listing record, the
 project it stands in, the selected zones and the network route used to connect.

 @module
 */

import { askGcloudUntilItAnswers, } from './a-gcloud-call-that-got-no-answer.ts';
import { findGcloudMachine, } from './find-machine.ts';
import {
  gcloudNetworkRoute,
  validateGcloudName,
  type GcloudNetworkRoute,
} from './config.ts';
import {
  gcloudKnownHostsPath,
  gcloudPrivateKeyPath,
} from './ssh-key.ts';
import {
  gcloudSshBaseArgs,
  gcloudScpBaseArgs,
} from './ssh-arguments.ts';
import {
  resolveGcloudProject,
  type GcloudProject,
} from './runner.ts';
import type { GcloudMachine, } from './types.ts';
import { resolveGcloudZones, } from './zones.ts';

/**
 One resolved Google Cloud machine, with the project record its calls carry.

 @example
 ```ts
 const target: GcloudTarget = { machine, project, route: 'iap-nat', zones };
 ```
 */
export type GcloudTarget = {
  /**
   Machine read from Google Cloud's listing.
   */
  readonly machine: GcloudMachine;
  /**
   Project the commands run in.
   */
  readonly project: GcloudProject;
  /**
   Network route used to reach it.
   */
  readonly route: GcloudNetworkRoute;
  /**
   Ordered zones the listing searched.
   */
  readonly zones: readonly string[];
};

/**
 Resolves a machine name to its machine record, project, route and zones.

 @param name - VM name without the mvm- prefix

 @returns the resolved machine and its connection facts

 @throws Error when the name is invalid or reaches no one machine

 @example
 ```ts
 const target = await resolveGcloudTarget({ name: 'dev-01' });
 ```
 */
export async function resolveGcloudTarget({
  name,
}: {
  readonly name: string;
},): Promise<GcloudTarget> {
  return await askGcloudUntilItAnswers({
    ask: async function resolveOnce(): Promise<GcloudTarget> {
      validateGcloudName(name,);
      /**
       Project the commands run in.
       */
      const project = await resolveGcloudProject();
      /**
       Ordered zones searched for the machine.
       */
      const zones = await resolveGcloudZones({ project, },);
      return {
        machine: await findGcloudMachine({
          name,
          project,
          zones,
        },),
        project,
        route: gcloudNetworkRoute(),
        zones,
      };
    },
    what: `the listing for Google Cloud machine ${name}`,
  },);
}

/**
 The credential and route arguments one ssh call to a target carries.

 @param target - resolved machine and its connection facts

 @returns the gcloud arguments shared by exec and shell calls

 @example
 ```ts
 const args = targetSshArgs(target);
 ```
 */
export function targetSshArgs(target: GcloudTarget,): readonly string[] {
  return gcloudSshBaseArgs({
    keyPath: gcloudPrivateKeyPath(),
    knownHostsPath: gcloudKnownHostsPath(),
    route: target.route,
    zone: target.machine
      .zone,
  },);
}

/**
 The credential and route arguments one scp call to a target carries.

 @param target - resolved machine and its connection facts

 @returns the gcloud arguments shared by push and pull calls

 @example
 ```ts
 const args = targetScpArgs(target);
 ```
 */
export function targetScpArgs(target: GcloudTarget,): readonly string[] {
  return gcloudScpBaseArgs({
    keyPath: gcloudPrivateKeyPath(),
    knownHostsPath: gcloudKnownHostsPath(),
    route: target.route,
    zone: target.machine
      .zone,
  },);
}
