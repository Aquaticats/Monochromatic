/**
 Making an AWS machine: the offers in the order of price, one fleet request at a
 time until one makes a machine, its end set inside it and at Amazon's
 scheduler, and a first answer from it over Session Manager. Whatever a create
 that fails had made is ended before the failure is told.

 @module
 */

import { randomBytes, } from 'node:crypto';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  type NetworkMode,
  refuseNetworkNoneOnRentedMachine,
} from '../../network-mode.ts';
import { readyLine, } from '../../ready-line.ts';
import { keepCleaningUpThroughSignals, } from '../run-commit/keep-cleaning-up-through-signals.ts';
import type { CreatedMachine, } from '../types.ts';
import {
  nextFleetTurn,
  readAwsCreateOffers,
  type FleetTurn,
} from './create-offers.ts';
import {
  AwsCallError,
  AwsSignInError,
} from './failure.ts';
import {
  createFleetOfOne,
  createLaunchTemplate,
  deleteLaunchTemplate,
} from './fleet-request.ts';
import {
  claimAwsRecord,
  NO_AWS_RECORD,
  readAwsPublicKey,
  readAwsRecord,
  removeAwsRecord,
  writeAwsRecord,
  type AwsMachineRecord,
} from './kept-on-this-computer.ts';
import type { AwsFleetOutcome, } from './machine-answers.ts';
import {
  awsUserData,
  createEndSchedule,
  deleteEndSchedule,
  durationSeconds,
} from './machine-end.ts';
import { validateAwsName, } from './machine-name.ts';
import {
  AWS_DEFAULT_DELETE_AFTER,
  awsRetryMs,
} from './machine-settings.ts';
import {
  awsMachinesIn,
  awsMachinesOfRequest,
  terminateAwsMachines,
} from './machines-found.ts';
import { maskAwsText, } from './masking.ts';
import {
  amazonCodeOf,
  AwsCreateFailureError,
  refusalKindOfCode,
  type AwsRefusalKind,
} from './refusal-kinds.ts';
import type { AwsOffer, } from './sizes-candidates.ts';
import {
  reachAwsMachine,
  requireSessionPlugin,
} from './ssh-through-session.ts';
import {
  ensureAwsRoles,
  ensureAwsSecurityGroup,
  newestUbuntuImage,
  type AwsRoles,
} from './standing-in-account.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Longest a create waits for Amazon to know everywhere a role it made a moment
 ago. IAM answers from copies that lag behind a change.
 */
const ROLE_KNOWN_DEADLINE_MS = 120_000;

/**
 Bytes of the word that marks what one create asked for.
 */
const REQUEST_WORD_BYTES = 4;

/**
 How often the machines of a lost answer are looked for, a pause apart: a
 machine just made may not be listed at once.
 */
const STRAY_LOOKS = 3;

/**
 Refusal lines a failed create quotes at most.
 */
const QUOTED_REFUSALS = 5;

/**
 Words of Amazon's refusal of a role it does not know yet.
 */
const UNKNOWN_PROFILE_WORDS: readonly string[] = [
  'iaminstanceprofile',
  'instance profile',
];

//endregion Constants

//region Name

/**
 Whether a process still runs.

 @param processId - its number

 @returns whether a signal could be sent to it
 */
function isRunning(processId: number,): boolean {
  try {
    process.kill(
      processId,
      0,
    );
    return true;
  }
  catch (error: unknown) {
    l.debug(`process ${String(processId,)} is gone: ${Error.isError(error,) ? error.name : 'no answer'}`,);
    return false;
  }
}

/**
 Takes the name for this create, refusing one a machine or another create holds.

 @param endsAt - when the machine would end

 @param name - machine name

 @returns the record written

 @throws {@link AwsCreateFailureError} when the name is held
 */
async function claimName({
  endsAt,
  name,
}: {
  readonly endsAt: string;
  readonly name: string;
},): Promise<AwsMachineRecord> {
  /**
   The record of this create.
   */
  const record: AwsMachineRecord = {
    endsAt,
    makerProcess: process.pid,
    name,
    region: '',
  };
  if (await claimAwsRecord(record,))
    return record;
  /**
   The record that stands.
   */
  const held = await readAwsRecord(name,);
  if (held !== NO_AWS_RECORD) {
    if ((held.makerProcess !== undefined) && isRunning(held.makerProcess,)) {
      throw new AwsCreateFailureError({
        kind: 'name-taken',
        message: `another mvm, process ${String(held.makerProcess,)}, is making a machine named ${name}`,
      },);
    }
    if ((held.region !== '') && ((await awsMachinesIn({
      name,
      region: held.region,
    },)).length > 0)) {
      throw new AwsCreateFailureError({
        kind: 'name-taken',
        message: `a machine named ${name} already stands in ${held.region}: end it with mvm --backend aws destroy ${name}`,
      },);
    }
  }
  await writeAwsRecord(record,);
  return record;
}

//endregion Name

//region Ending what was made

/**
 Ends the machines a request made whose answer was lost.

 @param name - machine name

 @param region - region asked

 @param requestWord - word of the create

 @returns whether machines were found and ended; false leaves it unknown
 */
async function endStrays({
  name,
  region,
  requestWord,
}: {
  readonly name: string;
  readonly region: string;
  readonly requestWord: string;
},): Promise<boolean> {
  for (let look = 1; look <= STRAY_LOOKS; look += 1) {
    /**
     Machines of this request.
     */
    // oxlint-disable-next-line no-await-in-loop -- one look at a time, a pause apart
    const strays = await awsMachinesOfRequest({
      region,
      requestWord,
    },);
    if (strays.length > 0) {
      l.warn(`Amazon's answer for ${name} was lost and a machine was made in ${region}; ending it`,);
      // oxlint-disable-next-line no-await-in-loop -- the one look that found them
      await terminateAwsMachines({
        ids: strays.map(function idOf(machine,) {
          return machine.id;
        },),
        region,
      },);
      return true;
    }
    if (look < STRAY_LOOKS) {
      // oxlint-disable-next-line no-await-in-loop -- the pause between two looks
      await wait(awsRetryMs(),);
    }
  }
  return false;
}

/**
 Words saying a machine may still stand, and how to end it.

 @param endsAt - when it ends by itself

 @param name - machine name

 @param why - what failed

 @returns the sentence
 */
function mayStand({
  endsAt,
  name,
  why,
}: {
  readonly endsAt: string;
  readonly name: string;
  readonly why: unknown;
},): string {
  return `a machine named ${VM_PREFIX}${name} may still stand at AWS and bill: end it with mvm --backend aws destroy ${name} (it is set to end itself at ${endsAt}). ${
    Error.isError(why,) ? why.message : ''
  }`;
}

//endregion Ending what was made

//region Turns

/**
 What became of one fleet request.
 */
type TurnAnswer = AwsFleetOutcome;

/**
 Whether a refusal says Amazon does not know the role yet.

 @param answer - what the request answered

 @returns whether it does
 */
function profileNotKnownYet(answer: TurnAnswer,): boolean {
  return (answer.instanceId === '')
    && answer.refusals
      .some(function namesProfile(refusal,) {
        /**
         Its words, whatever their case.
         */
        const words = refusal.message
          .toLowerCase();
        return UNKNOWN_PROFILE_WORDS.some(function isSaid(word,) {
          return words.includes(word,);
        },);
      },);
}

/**
 The offers still open after one request got no machine: a full pool takes its
 types off, a limit takes every type of that size or more off that market of that
 region, and an outage the whole region.

 @param kinds - what the refusals say

 @param open - offers open before

 @param turn - the request

 @returns offers open after
 */
export function offersAfterRefusal({
  kinds,
  open,
  turn,
}: {
  readonly kinds: readonly AwsRefusalKind[];
  readonly open: readonly AwsOffer[];
  readonly turn: FleetTurn;
},): readonly AwsOffer[] {
  if (kinds.includes('outage',)) {
    return open.filter(function elsewhere(offer,) {
      return offer.region !== turn.region;
    },);
  }
  /**
   Fewest processors the request asked for.
   */
  const smallest = Math.min(...turn.offers
    .map(function vcpusOf(offer,) {
      return offer.vcpus;
    },),);
  /**
   Whether the refusals name a limit and nothing full.
   */
  const limit = kinds.includes('quota',) && (!kinds.includes('capacity',));
  return open.filter(function stillOpen(offer,) {
    return (!turn.offers
      .includes(offer,))
      && (!(limit && (offer.region === turn.region)
        && (offer.market === turn.market)
        && (offer.vcpus >= smallest)));
  },);
}

/**
 Removes the launch templates a create made. One that will not go costs nothing
 and `leftovers` lists it.

 @param templates - template id of each region
 */
async function removeTemplates(templates: ReadonlyMap<string, string>,): Promise<void> {
  /**
   How each removal ended.
   */
  const settled = await Promise.allSettled(Array.from(
    templates,
    function remove([
      region,
      templateId,
    ]: readonly [
      string,
      string,
    ],) {
      return deleteLaunchTemplate({
        region,
        templateId,
      },);
    },
  ),);
  for (const outcome of settled) {
    if (outcome.status === 'rejected') {
      l.warn(`a launch template was not removed, see mvm --backend aws leftovers: ${
        Error.isError(outcome.reason,) ? outcome.reason
          .message : 'no reason given'
      }`,);
    }
  }
}

/**
 Sets the machine's end at the scheduler, waiting while Amazon does not know the
 role yet.

 @param endsAt - instant of the end

 @param instanceId - machine

 @param name - its name

 @param region - its region

 @param roleArn - role the scheduler takes

 @returns the schedule's name
 */
async function scheduleTheEnd({
  endsAt,
  instanceId,
  name,
  region,
  roleArn,
}: {
  readonly endsAt: string;
  readonly instanceId: string;
  readonly name: string;
  readonly region: string;
  readonly roleArn: string;
},): Promise<string> {
  /**
   Moment after which the role counts as refused.
   */
  const deadline = Date.now() + ROLE_KNOWN_DEADLINE_MS;
  for (;;) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one try at a time
      return await createEndSchedule({
        endsAt,
        instanceId,
        name,
        region,
        roleArn,
      },);
    }
    catch (error: unknown) {
      /**
       Whether the refusal is of a role not known yet.
       */
      const roleUnknown = (error instanceof AwsCallError)
        && (amazonCodeOf(error.message,) === 'ValidationException')
        && error.message
          .includes('assume',);
      if ((!roleUnknown) || (Date.now() >= deadline))
        throw error;
      // oxlint-disable-next-line no-await-in-loop -- the pause before the next try
      await wait(awsRetryMs(),);
    }
  }
}

//endregion Turns

//region Create

/**
 What one create carries from step to step.
 */
type Progress = {
  record: AwsMachineRecord;
  /**
   Whether a machine of this create may stand.
   */
  mayStand: boolean;
};

/**
 The machine a fleet request made.
 */
type Made = {
  readonly instanceId: string;
  readonly offer: AwsOffer;
  readonly roles: AwsRoles;
};

/**
 Asks for one machine, offer by offer.

 @param endsAt - when the machine ends

 @param interrupted - whether a signal asked to stop

 @param name - machine name

 @param offers - offers, cheapest first

 @param progress - what the create carries

 @param publicKey - key the machine takes

 @param requestWord - word of this create

 @param templates - launch templates made, by region, filled here

 @param afterSeconds - seconds the machine lives

 @returns the machine

 @throws {@link AwsCreateFailureError} when no offer makes one
 */
async function askForOne({
  afterSeconds,
  endsAt,
  interrupted,
  name,
  offers,
  progress,
  publicKey,
  requestWord,
  templates,
}: {
  readonly afterSeconds: number;
  readonly endsAt: string;
  readonly interrupted: () => boolean;
  readonly name: string;
  readonly offers: readonly AwsOffer[];
  readonly progress: Progress;
  readonly publicKey: string;
  readonly requestWord: string;
  readonly templates: Map<string, string>;
},): Promise<Made> {
  /**
   The loop's state: the offers open, what was refused, and until when a role
   not known yet is waited for.
   */
  const state: {
    open: readonly AwsOffer[];
    roleDeadline: number;
    readonly kinds: AwsRefusalKind[];
    readonly lines: string[];
  } = {
    kinds: [],
    lines: [],
    open: offers,
    roleDeadline: 0,
  };
  /**
   Both roles, found or made once, when the first offer is known.
   */
  const roles = ensureAwsRoles();
  // A failure is thrown where the roles are awaited; this keeps it from counting as unheard before that.
  void Promise.allSettled([roles,],);
  while (state.open
    .length > 0) {
    if (interrupted())
      throw new Error('the create was interrupted before Amazon made a machine',);
    /**
     The next request.
     */
    const turn = nextFleetTurn(state.open,);
    /**
     Its region.
     */
    const { region, } = turn;
    if (!templates.has(region,)) {
      /**
       What the region has to have, asked at once.
       */
      // oxlint-disable-next-line no-await-in-loop -- one region at a time, in the order of price
      const [
        namesakes,
        securityGroupId,
        imageId,
      ] = await Promise.all([
        awsMachinesIn({
          name,
          region,
        },),
        ensureAwsSecurityGroup(region,),
        newestUbuntuImage(region,),
        roles,
      ],);
      if (namesakes.length > 0) {
        throw new AwsCreateFailureError({
          kind: 'name-taken',
          message: `a machine named ${name} already stands in ${region}: end it with mvm --backend aws destroy ${name}`,
        },);
      }
      templates.set(
        region,
        // oxlint-disable-next-line no-await-in-loop -- the template of the region about to be asked
        await createLaunchTemplate({
          endsAt,
          imageId,
          name,
          region,
          requestWord,
          securityGroupId,
          userData: awsUserData({
            afterSeconds,
            endsAt,
            publicKey,
          },),
        },),
      );
    }
    progress.record = {
      ...progress.record,
      region,
    };
    // oxlint-disable-next-line no-await-in-loop -- the region is kept before it is asked, so that destroy finds a lost answer
    await writeAwsRecord(progress.record,);
    progress.mayStand = true;
    /**
     What the request answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- one request at a time
    const answer = await (async function askOnce(): Promise<TurnAnswer> {
      try {
        return await createFleetOfOne({
          instanceTypes: turn.offers
            .map(function typeOf(offer,) {
              return offer.name;
            },),
          market: turn.market,
          region,
          templateId: templates.get(region,) ?? '',
        },);
      }
      catch (error: unknown) {
        /**
         Amazon's code, when it refused.
         */
        const code = (error instanceof AwsCallError) ? amazonCodeOf(error.message,) : '';
        if (code !== '') {
          return {
            instanceId: '',
            instanceType: '',
            refusals: [{
              code,
              message: (error as AwsCallError).message,
            },],
          };
        }
        if (error instanceof AwsSignInError) {
          progress.mayStand = false;
          throw error;
        }
        // Nothing says whether Amazon made the machine, so it is looked for.
        progress.mayStand = !(await endStrays({
          name,
          region,
          requestWord,
        },));
        if (progress.mayStand) {
          throw new AwsCreateFailureError({
            cause: error,
            kind: 'outage',
            message: mayStand({
              endsAt,
              name,
              why: error,
            },),
          },);
        }
        throw error;
      }
    })();
    if (answer.instanceId !== '') {
      return {
        instanceId: answer.instanceId,
        offer: turn.offers
          .find(function ofType(offer,) {
            return offer.name === answer.instanceType;
          },) ?? turn.offers[0] as AwsOffer,
        // oxlint-disable-next-line no-await-in-loop -- the last turn of the loop
        roles: await roles,
      };
    }
    progress.mayStand = false;
    if (profileNotKnownYet(answer,)) {
      state.roleDeadline = (state.roleDeadline === 0)
        ? Date.now() + ROLE_KNOWN_DEADLINE_MS
        : state.roleDeadline;
      if (Date.now() < state.roleDeadline) {
        // oxlint-disable-next-line no-await-in-loop -- the pause before the same request
        await wait(awsRetryMs(),);
        continue;
      }
    }
    /**
     What each refusal says about the next request.
     */
    const kinds = answer.refusals
      .map(function kindOf(refusal,) {
        return refusalKindOfCode(refusal.code,);
      },);
    /**
     The refusals as one line.
     */
    const line = `${region} ${turn.market}: ${
      (answer.refusals.length === 0)
        ? 'no machine and no reason'
        : Array.from(new Set(answer.refusals
          .map(function words(refusal,) {
            return `${refusal.code}: ${maskAwsText(refusal.message,)}`;
          },),),)
          .join('; ',)
    }`;
    l.info(`no machine from ${line}`,);
    state.lines
      .push(line,);
    if (kinds.includes('request',)) {
      throw new AwsCreateFailureError({
        kind: 'outage',
        message: `creating ${VM_PREFIX}${name} at AWS failed: ${line}`,
      },);
    }
    state.kinds
      .push(...((kinds.length === 0) ? ['capacity' as const,] : kinds),);
    state.open = offersAfterRefusal({
      kinds,
      open: state.open,
      turn,
    },);
  }
  throw new AwsCreateFailureError({
    kind: state.kinds
      .includes('capacity',)
      ? 'capacity'
      : (state.kinds.includes('quota',) ? 'quota' : 'outage'),
    message: `creating ${VM_PREFIX}${name} at AWS failed, no offer could be had: ${
      state.lines
        .slice(
          0,
          QUOTED_REFUSALS,
        )
        .join(' | ',)
    }${(state.lines.length > QUOTED_REFUSALS) ? ' | and further refusals' : ''}`,
  },);
}

/**
 Refuses an image the backend does not boot.

 @param image - image the caller named

 @throws Error for any other than the default Ubuntu
 */
function refuseOtherImage(image?: string,): void {
  if ((image !== undefined) && (image !== '')
    && (image !== 'ubuntu')) {
    throw new Error(
      `the aws backend boots Ubuntu 24.04 only so far: leave out --image, which named "${image}"`,
    );
  }
}

/**
 Makes an AWS machine and returns once it answers and its two ends are set.

 @param deleteAfter - how long the machine lives, such as `2h`, or omitted for
 {@link AWS_DEFAULT_DELETE_AFTER}

 @param image - image, only the default Ubuntu

 @param location - regions to search, or omitted for every enabled one

 @param memoryGiB - least memory, or omitted

 @param name - machine name without the mvm- prefix

 @param network - network mode; `none` is refused

 @param overrideFlag - option the calling command parses to name a type

 @param serverType - instance type named outright, or omitted

 @param vcpus - fewest virtual CPUs, or omitted

 @returns the line naming the machine's type, market, zone, price and end

 @throws {@link AwsCreateFailureError} when no machine could be had, {@link AwsSignInError}
 when nobody is signed in

 @example
 ```ts
 await awsCreate({ location: 'us-east-1', name: 'dev-01', vcpus: 4 });
 ```
 */
export async function awsCreate({
  deleteAfter,
  image,
  location,
  memoryGiB,
  name,
  network,
  overrideFlag,
  serverType,
  vcpus,
}: {
  readonly name: string;
  readonly deleteAfter?: string;
  readonly image?: string;
  readonly location?: string;
  readonly memoryGiB?: number;
  readonly network?: NetworkMode;
  readonly overrideFlag?: string;
  readonly serverType?: string;
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  refuseNetworkNoneOnRentedMachine({
    backend: 'aws',
    ...((network === undefined) ? {} : { network, }),
  },);
  validateAwsName(name,);
  refuseOtherImage(image,);
  /**
   Seconds the machine lives.
   */
  const afterSeconds = durationSeconds(deleteAfter ?? AWS_DEFAULT_DELETE_AFTER,);
  // A machine nothing can reach is not rented.
  await requireSessionPlugin();
  /**
   When the machine ends.
   */
  const endsAt = new Date(Date.now() + (afterSeconds * 1_000),).toISOString();
  /**
   What the create carries, starting with its claim on the name.
   */
  const progress: Progress = {
    mayStand: false,
    record: await claimName({
      endsAt,
      name,
    },),
  };
  /**
   Whether a signal asked the create to stop.
   */
  const stop = { asked: false, };
  /**
   Keeps the process alive through signals until what it made is kept or ended.
   */
  using _signals = keepCleaningUpThroughSignals({
    onFirst: function askToStop(signal,) {
      stop.asked = true;
      l.warn(`${signal}: ending what this create made`,);
    },
    onLater: function sayStillEnding(signal,) {
      l.warn(`${signal}: still ending what this create made`,);
    },
  },);
  /**
   Whether a signal has asked to stop.

   @returns whether it has
   */
  function interrupted(): boolean {
    return stop.asked;
  }
  /**
   Launch templates made, by region, removed however the create ends.
   */
  const templates = new Map<string, string>();
  try {
    /**
     The offers and the key, read at once.
     */
    const [
      { offers, },
      publicKey,
    ] = await Promise.all([
      readAwsCreateOffers({
        ...((image === undefined) ? {} : { image, }),
        ...((location === undefined) ? {} : { location, }),
        ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
        ...((overrideFlag === undefined) ? {} : { overrideFlag, }),
        ...((serverType === undefined) ? {} : { serverType, }),
        ...((vcpus === undefined) ? {} : { vcpus, }),
      },),
      readAwsPublicKey(),
    ],);
    /**
     The machine a fleet request made.
     */
    const {
      instanceId,
      offer,
      roles,
    } = await askForOne({
      afterSeconds,
      endsAt,
      interrupted,
      name,
      offers,
      progress,
      publicKey,
      requestWord: randomBytes(REQUEST_WORD_BYTES,).toString('hex',),
      templates,
    },);
    /**
     Region the machine stands in.
     */
    const { region, } = offer;
    progress.record = {
      ...progress.record,
      instanceId,
      memoryGiB: offer.memoryGiB,
    };
    try {
      await writeAwsRecord(progress.record,);
      progress.record = {
        ...progress.record,
        scheduleName: await scheduleTheEnd({
          endsAt,
          instanceId,
          name,
          region,
          roleArn: roles.schedulerRoleArn,
        },),
      };
      await writeAwsRecord(progress.record,);
      if (interrupted())
        throw new Error('the create was interrupted after Amazon made the machine',);
      /**
       Zone the machine says it is in.
       */
      const zone = await reachAwsMachine({
        instanceId,
        interrupted,
        region,
      },);
      progress.record = {
        endsAt,
        instanceId,
        memoryGiB: offer.memoryGiB,
        name,
        region,
        ...((progress.record.scheduleName === undefined) ? {} : { scheduleName: progress.record.scheduleName, }),
        zone,
      };
      await writeAwsRecord(progress.record,);
      /**
       The machine's type, market, zone, price and end, in one line.
       */
      const sizeLine = `${offer.name} ${offer.market} in ${(zone === '') ? region : zone} (${String(offer.vcpus,)} vCPUs, ${String(offer.memoryGiB,)} GiB), ${
        (offer.usdPerHour === undefined)
          ? 'no price read for it'
          : `${String(offer.usdPerHour,)} USD per hour by the price read at this create`
      }, set to end itself at ${endsAt}`;
      l.info(`made ${VM_PREFIX}${name} as ${sizeLine}`,);
      l.info(readyLine({
        backend: 'aws',
        cloud: 'AWS',
        machineType: offer.name,
        name,
        notes: [offer.market,],
        zone: (zone === '') ? region : zone,
      },),);
      return {
        provider: 'aws',
        providerName: `${VM_PREFIX}${name}`,
        sizeLine,
        zone,
      };
    }
    catch (error: unknown) {
      l.warn(`ending ${VM_PREFIX}${name}, whose create failed: ${Error.isError(error,) ? error.message : 'no reason given'}`,);
      try {
        await terminateAwsMachines({
          ids: [instanceId,],
          region,
        },);
        if (progress.record
          .scheduleName !== undefined) {
          await deleteEndSchedule({
            region,
            schedule: progress.record
              .scheduleName,
          },);
        }
        progress.mayStand = false;
      }
      catch (endingError: unknown) {
        throw new AwsCreateFailureError({
          cause: error,
          kind: 'outage',
          message: mayStand({
            endsAt,
            name,
            why: endingError,
          },),
        },);
      }
      throw new AwsCreateFailureError({
        cause: error,
        kind: 'outage',
        message: `creating ${VM_PREFIX}${name} at AWS failed and the machine was ended: ${
          Error.isError(error,) ? error.message : 'no reason given'
        }`,
      },);
    }
  }
  catch (error: unknown) {
    if (!progress.mayStand)
      await removeAwsRecord(name,);
    else {
      /**
       The record without its maker, which keeps the region for a destroy.
       */
      const {
        makerProcess: _ended,
        ...kept
      } = progress.record;
      await writeAwsRecord(kept,);
    }
    throw error;
  }
  finally {
    await removeTemplates(templates,);
  }
}

//endregion Create
