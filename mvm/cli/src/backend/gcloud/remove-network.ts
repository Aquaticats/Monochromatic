/**
 Removing one kept Cloud Router and its Cloud NAT pair that mvm made and left
 standing for a region's IAP route.

 Only a router whose name starts `mvm-` is removed; mvm refuses any other name
 so it never deletes a pair it did not make. The router's NATs are deleted
 first, then the router, and the listing is read again to confirm the router is
 gone.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { DELETE_TIMEOUT_MS, } from './config.ts';
import { gcloudFailureText, } from './failure.ts';
import { sendGcloudWriteUntilItAnswers, } from './gcloud-write-until-it-answers.ts';
import {
  isMvmNetworkDeviceName,
  listGcloudRouters,
  type GcloudRouterRecord,
} from './router-and-nat-records.ts';
import { resolveGcloudProject, } from './runner.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Validation

/**
 Whether one character may stand in an mvm router name.

 @param character - character to inspect

 @returns whether it is a lowercase letter, digit or hyphen
 */
function isRouterNameCharacter(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '-');
}

/**
 Ensures the name is one mvm could have given a kept router.

 @param name - router name the command was given

 @throws Error when the name does not start with mvm's prefix or has an
 unexpected character
 */
function assertKeptRouterName(name: string,): void {
  if (!isMvmNetworkDeviceName(name,)) {
    throw new Error(
      `the name ${name} is not an mvm Cloud Router name: mvm removes only Cloud Router and Cloud NAT pairs whose names start mvm-, so nothing was removed`,
    );
  }
  if ((name.endsWith('-',)) && (name.length > 0)) {
    throw new Error(
      `the name ${name} is not a valid Cloud Router name, so nothing was removed`,
    );
  }
  for (const character of name) {
    if (!isRouterNameCharacter(character,)) {
      throw new Error(
        `the name ${name} is not a valid Cloud Router name, so nothing was removed`,
      );
    }
  }
}

//endregion Validation

//region Removal

/**
 Removes one kept mvm Cloud Router and its NATs from the project.

 @param deadlineMs - milliseconds one delete try may take

 @param name - kept router name, as `leftovers` prints it

 @throws Error when the name is not an mvm router name, no router of that name
 exists, more than one region holds it, or a NAT or router delete fails or does
 not leave the router gone

 @example
 ```ts
 await gcloudRemoveNetwork({ name: 'mvm-iap-router-us-east1' });
 ```
 */
export async function gcloudRemoveNetwork({
  deadlineMs = DELETE_TIMEOUT_MS,
  name,
}: {
  readonly deadlineMs?: number;
  readonly name: string;
},): Promise<void> {
  assertKeptRouterName(name,);
  /**
   Logger scoped to this removal.
   */
  const rl = tagged({
    tag: gcloudRemoveNetwork.name,
    l,
  },);
  /**
   Project the commands run in.
   */
  const project = await resolveGcloudProject();
  /**
   Routers the project holds now.
   */
  const routers = await listGcloudRouters({ project, },);
  /**
   Routers carrying this name.
   */
  const matches = routers.filter(function sameName(router,) {
    return router.name === name;
  },);
  if (matches.length === 0) {
    throw new Error(
      `no kept Cloud Router named ${name} exists in Google Cloud; nothing was removed`,
    );
  }
  if (matches.length > 1) {
    /**
     Regions holding routers of that name.
     */
    const regions = matches.map(function regionOf(router,) {
      return router.region;
    },);
    throw new Error(
      `more than one region holds a Cloud Router named ${name} (${regions.join(', ',)}), so nothing was removed; name the router whose region is unique to remove it`,
    );
  }
  /**
   The one router being removed.
   */
  const [onlyRouter,] = matches;
  if (onlyRouter === undefined)
    throw new Error(`no kept Cloud Router named ${name} exists in Google Cloud; nothing was removed`,);
  /**
   The one router being removed.
   */
  const router: GcloudRouterRecord = onlyRouter;
  /**
   Names of the NATs removed with the router.
   */
  const removedNats: string[] = [];
  for (const nat of router.nats) {
    /**
     What the NAT delete command answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- one NAT deleted before the router
    const answer = await sendGcloudWriteUntilItAnswers({
      args: [
        'compute',
        'routers',
        'nats',
        'delete',
        nat.name,
        `--router=${router.name}`,
        `--region=${router.region}`,
        '--quiet',
        ...project.projectArgs,
      ],
      confirmGone: {
        kind: 'router-nats',
        name: nat.name,
        region: router.region,
        router: router.name,
      },
      deadlineMs,
      project,
      what: `deleting Cloud NAT ${nat.name} from Cloud Router ${router.name} in ${router.region}`,
    },);
    if (answer.timedOut || (answer.status !== 0)) {
      /**
       Whether the delete stayed without an answer, so the NAT may still stand.
       */
      const unanswered = (answer.timedOut) || (answer.apiUnanswered === true);
      throw new Error(
        `removing the Cloud NAT ${nat.name} from ${router.name} in ${router.region} failed: ${
          gcloudFailureText({
            answer,
            project: project.id,
          },)
        }${unanswered ? `; the Cloud NAT ${nat.name} may still stand` : ''}; the Cloud Router ${router.name} was not removed`,
      );
    }
    removedNats.push(nat.name,);
  }
  /**
   What the router delete answered.
   */
  const routerAnswer = await sendGcloudWriteUntilItAnswers({
    args: [
      'compute',
      'routers',
      'delete',
      router.name,
      `--region=${router.region}`,
      '--quiet',
      ...project.projectArgs,
    ],
    confirmGone: {
      kind: 'routers',
      name: router.name,
      region: router.region,
    },
    deadlineMs,
    project,
    what: `deleting Cloud Router ${router.name} in ${router.region}`,
  },);
  if (routerAnswer.timedOut || (routerAnswer.status !== 0)) {
    /**
     Whether the delete stayed without an answer, so the router may still stand.
     */
    const unanswered = (routerAnswer.timedOut) || (routerAnswer.apiUnanswered === true);
    throw new Error(
      `removing the Cloud Router ${router.name} in ${router.region} failed: ${
        gcloudFailureText({
          answer: routerAnswer,
          project: project.id,
        },)
      }${unanswered ? `; the Cloud Router ${router.name} may still stand` : ''}`,
    );
  }
  /**
   Routers listed after the deletes, to confirm the pair is gone.
   */
  const remaining = await listGcloudRouters({ project, },);
  /**
   Whether the router name still appears in the listing.
   */
  const stillThere = remaining.some(function sameRouter(candidate,) {
    return (candidate.name === router.name) && (candidate.region === router.region);
  },);
  if (stillThere) {
    throw new Error(
      `the Cloud Router ${router.name} in ${router.region} was still listed after its delete answered`,
    );
  }
  /**
   Clause naming the NATs removed with the router.
   */
  const natClause = (removedNats.length === 0)
    ? ''
    : ` and Cloud NAT ${removedNats.join(', ',)}`;
  rl.info(`removed the kept Cloud Router ${router.name}${natClause} in ${router.region}`,);
}

//endregion Removal
