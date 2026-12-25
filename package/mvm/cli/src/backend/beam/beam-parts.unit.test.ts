/**
 Cases for the Beam backend's pure parts: name validation, tier selection, hourly
 rates, the size words, record reading, masking, failure words, and the bounded
 listing wait against the stand-in command.

 Nothing here talks to Beam: the listing wait runs the stand-in written in
 `fixture.beam-cli-stand-in.ts` with `MVM_BEAM_COMMAND`, and every other case is
 arithmetic or string work.

 @module
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { readdir, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  accountQuotaRefusalMessage,
  BEAM_COMMAND_ENV,
  beamCommand,
  beamDestroyPollMs,
  beamHourUsd,
  beamQuotaRetryIntervalMs,
  beamTtlSeconds,
  DEFAULT_TTL_SECONDS,
  DESTROY_POLL_ENV,
  DESTROY_POLL_MS,
  QUOTA_RETRY_INTERVAL_ENV,
  QUOTA_RETRY_INTERVAL_MS,
  destroyNotConfirmedMessage,
  discardBeamMachine,
  formatBeamHour,
  isAccountQuotaRefusal,
  isCapacityRefusal,
  isSharedSizeRefusal,
  locationRefusal,
  isRecord,
  machineFromCreateAnswer,
  machineOfRecord,
  machinesFromListAnswer,
  maskBeamText,
  namedSizeRefusal,
  parseBeamJson,
  PREFERRED_TIER,
  PUSH_COMPRESSION_MIN_BYTES,
  pushRangePathOf,
  pushRangesOf,
  TTL_ENV,
  validateBeamName,
  waitUntilBeamGone,
  beamAllocation,
  beamCreate,
  beamFailureText,
  beamSizesLines,
  beamTiersToTry,
  describeBeamMachine,
  type BeamAnswer,
  type BeamMachine,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  installFakeSystemdRun,
} from '../../fixture.cli-harness.ts';
import { fixtureBeamPriceListRead, FIXTURE_BEAM_RATES, FIXTURE_PRICE_READ_ON, } from '../price-lists/fixture.price-lists.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
  readBeamWorld,
  standInMachine,
} from './fixture.beam-world.ts';
import {
  it,
  HANG_LIMIT_MS,
  boundLongEnough,
} from '../../fixture.test-limits.ts';

//region Helpers

/**
 Deadline of the first try at a create that must run out of time with its
 machine made: enough for the stand-in to start and make it at ordinary speed.
 */
const FIRST_CREATE_DEADLINE_MS = 2_000;

/**
 Sets one environment variable for the duration of a `using` scope, restoring it
 after.

 @param name - variable to set
 @param value - value to set, or nothing to remove it
 @returns a disposable that restores the variable

 @example
 ```ts
 using _env = withEnv({ name: TTL_ENV, value: '60' });
 ```
 */
function withEnv({
  name,
  value,
}: {
  readonly name: string;
  readonly value?: string;
},): Disposable {
  /**
   Value the variable held before this scope.
   */
  const prior = process.env[name];
  if (value === undefined) {
    Reflect.deleteProperty(process.env, name,);
  }
  else {
    process.env[name] = value;
  }
  return {
    [Symbol.dispose]() {
      if (prior === undefined) {
        Reflect.deleteProperty(process.env, name,);
      }
      else {
        process.env[name] = prior;
      }
    },
  };
}

/**
 The logger surface the wait and the discard report through, which writes nothing.
 */
const QUIET_LOG = {
  debug() {},
  info() {},
};

/**
 Runs one operation and answers what it threw, or empty text when it did not.

 @param run - async operation to run
 @returns the caught value's text, or empty text

 @example
 ```ts
 const said = await thrownBy(() => beamCommand());
 ```
 */
async function thrownBy(run: () => unknown,): Promise<string> {
  try {
    await run();
  }
  catch (error: unknown) {
    return caughtValueText(error,);
  }
  return '';
}

//endregion Helpers

await describe({
  name: 'Beam config and tier rates',
  concurrency: 1,
  children: [
    it({
      name: 'reads the command from MVM_BEAM_COMMAND as a JSON array, or beam by default',
      fn: async () => {
        using _unset = withEnv({ name: BEAM_COMMAND_ENV, },);
        expect(beamCommand(),).toEqual(['beam',],);
        using _set = withEnv({
          name: BEAM_COMMAND_ENV,
          value: JSON.stringify(['/opt/beam/bin/beam', '--context', 'default',],),
        },);
        expect(beamCommand(),).toEqual(['/opt/beam/bin/beam', '--context', 'default',],);
      },
    },),
    it({
      name: 'refuses a command variable that is not a JSON array of non-empty strings',
      fn: async () => {
        using _set = withEnv({
          name: BEAM_COMMAND_ENV,
          value: 'beam',
        },);
        expect(await thrownBy(beamCommand,),).toContain(BEAM_COMMAND_ENV,);
      },
    },),
    it({
      name: 'prices each tier from its published per-vCPU and per-GiB rates',
      fn: async () => {
        expect(FIXTURE_BEAM_RATES.spot.cpuPerHour,).toBe(0.0063,);
        expect(FIXTURE_BEAM_RATES.spot.memoryGiBHour,).toBe(0.00135,);
        expect(FIXTURE_BEAM_RATES.shared.cpuPerHour,).toBe(0.011,);
        expect(FIXTURE_BEAM_RATES.shared.memoryGiBHour,).toBe(0.0055,);
        expect(FIXTURE_BEAM_RATES.performance.cpuPerHour,).toBe(0.05,);
        expect(FIXTURE_BEAM_RATES.performance.memoryGiBHour,).toBe(0.01,);
        expect(beamHourUsd({
          memoryGiB: 4,
          rates: FIXTURE_BEAM_RATES,
          tier: 'spot',
          vcpus: 2,
        },),).toBeCloseTo(0.018,);
        expect(beamHourUsd({
          memoryGiB: 8,
          rates: FIXTURE_BEAM_RATES,
          tier: 'shared',
          vcpus: 4,
        },),).toBeCloseTo(0.088,);
        expect(beamHourUsd({
          memoryGiB: 32,
          rates: FIXTURE_BEAM_RATES,
          tier: 'performance',
          vcpus: 16,
        },),).toBeCloseTo(1.12,);
        expect(formatBeamHour(0.018,),).toBe('0.0180',);
        expect(FIXTURE_PRICE_READ_ON,).toBe('2026-12-19',);
      },
    },),
    it({
      name: 'validates a machine name as one RFC 1123 label after mvm\'s prefix',
      fn: async () => {
        validateBeamName('dev-01',);
        validateBeamName('a',);
        for (const bad of [
          '',
          '-dev',
          'dev-',
          'dev_01',
          'has.dot',
          'a'.repeat(64,),
        ]) {
          // oxlint-disable-next-line no-await-in-loop -- one refused name at a time in the loop
          expect(await thrownBy(() => validateBeamName(bad,),),).not.toBe('',);
        }
      },
    },),
    it({
      name: 'reads the quota retry interval and destroy poll from their variables, keeping defaults on unusable values',
      fn: async () => {
        using _unsetQuota = withEnv({ name: QUOTA_RETRY_INTERVAL_ENV, },);
        using _unsetPoll = withEnv({ name: DESTROY_POLL_ENV, },);
        expect(beamQuotaRetryIntervalMs(),).toBe(QUOTA_RETRY_INTERVAL_MS,);
        expect(beamDestroyPollMs(),).toBe(DESTROY_POLL_MS,);
        using _quota = withEnv({ name: QUOTA_RETRY_INTERVAL_ENV, value: '7', },);
        using _poll = withEnv({ name: DESTROY_POLL_ENV, value: '9', },);
        expect(beamQuotaRetryIntervalMs(),).toBe(7,);
        expect(beamDestroyPollMs(),).toBe(9,);
        for (const bad of ['0', '-1', 'soon']) {
          using _badQuota = withEnv({ name: QUOTA_RETRY_INTERVAL_ENV, value: bad, },);
          using _badPoll = withEnv({ name: DESTROY_POLL_ENV, value: bad, },);
          expect(beamQuotaRetryIntervalMs(),).toBe(QUOTA_RETRY_INTERVAL_MS,);
          expect(beamDestroyPollMs(),).toBe(DESTROY_POLL_MS,);
        }
      },
    },),
    it({
      name: 'reads the TTL from MVM_BEAM_TTL_SECONDS, defaulting to a positive bound and refusing zero or garbage',
      fn: async () => {
        using _unset = withEnv({ name: TTL_ENV, },);
        expect(beamTtlSeconds(),).toBe(DEFAULT_TTL_SECONDS,);
        expect(DEFAULT_TTL_SECONDS,).toBeGreaterThan(0,);
        using _sixty = withEnv({
          name: TTL_ENV,
          value: '60',
        },);
        expect(beamTtlSeconds(),).toBe(60,);
        for (const bad of ['0', '-1', '12.5', 'soon']) {
          using _bad = withEnv({
            name: TTL_ENV,
            value: bad,
          },);
          // oxlint-disable-next-line no-await-in-loop -- one refused TTL at a time in the loop
          expect(await thrownBy(beamTtlSeconds,),).toContain(TTL_ENV,);
        }
      },
    },),
  ],
},);

await describe({
  name: 'Beam size allocation and size words',
  concurrency: 1,
  children: [
    it({
      name: 'fills either number from the default floor and keeps both when written',
      fn: async () => {
        expect(beamAllocation({ request: {}, },),).toEqual({
          memoryGiB: 8,
          vcpus: 4,
        },);
        expect(beamAllocation({ request: { vcpus: 2, }, },),).toEqual({
          memoryGiB: 8,
          vcpus: 2,
        },);
        expect(beamAllocation({ request: { memoryGiB: 16, }, },),).toEqual({
          memoryGiB: 16,
          vcpus: 4,
        },);
        expect(beamAllocation({ request: { memoryGiB: 4, vcpus: 1, }, },),).toEqual({
          memoryGiB: 4,
          vcpus: 1,
        },);
      },
    },),
    it({
      name: 'tries spot, shared and performance in order for every size',
      fn: async () => {
        expect(beamTiersToTry(),).toEqual([
          'spot',
          'shared',
          'performance',
        ],);
        expect(PREFERRED_TIER,).toBe('spot',);
        expect(beamTiersToTry(),).toContain('shared',);
      },
    },),
    it({
      name: 'describes the machine and its fallback in one line naming the tier and the hourly cost',
      fn: async () => {
        /**
         The floors in effect for a 2-vCPU 4-GiB ask.
         */
        const floors = {
          fromDefault: false,
          request: {
            memoryGiB: 4,
            vcpus: 2,
          },
        };
        /**
         The same floors set by the default.
         */
        const defaultFloors = {
          fromDefault: true,
          request: {
            memoryGiB: 8,
            vcpus: 4,
          },
        };
        /**
         The allocation those floors make.
         */
        const allocation = {
          memoryGiB: 4,
          vcpus: 2,
        };
        const prices = fixtureBeamPriceListRead();
        expect(describeBeamMachine({
          allocation,
          floors,
          prices,
          requestedTier: 'spot',
          tier: 'spot',
        },),).toContain('on Beam\'s spot tier',);
        expect(describeBeamMachine({
          allocation,
          floors,
          prices,
          requestedTier: 'spot',
          tier: 'spot',
        },),).toContain('0.0180 USD per hour',);
        expect(describeBeamMachine({
          allocation,
          floors,
          prices,
          requestedTier: 'spot',
          tier: 'shared',
        },),).toContain('spot was unavailable, so shared, which cannot be interrupted, was taken',);
        expect(describeBeamMachine({
          allocation: {
            memoryGiB: 32,
            vcpus: 16,
          },
          floors,
          prices,
          requestedTier: 'spot',
          tier: 'performance',
        },),).toContain('spot was unavailable, so performance, which cannot be interrupted, was taken',);
        expect(describeBeamMachine({
          allocation: {
            memoryGiB: 32,
            vcpus: 16,
          },
          floors,
          prices,
          requestedTier: 'spot',
          tier: 'performance',
        },),).not.toContain('shared\'s 8 vCPUs and 16 GiB',);
        expect(describeBeamMachine({
          allocation: defaultFloors.request,
          floors: defaultFloors,
          prices,
          requestedTier: 'spot',
          tier: 'spot',
        },),).toContain('the default\'s floors',);
      },
    },),
    it({
      name: 'prints the day the published rates were read in every hourly figure it prints',
      fn: async () => {
        /**
         The floors and allocation of one small machine.
         */
        const floors = {
          fromDefault: false,
          request: {
            memoryGiB: 4,
            vcpus: 2,
          },
        };
        /**
         The machine's size.
         */
        const allocation = {
          memoryGiB: 4,
          vcpus: 2,
        };
        const prices = fixtureBeamPriceListRead();
        expect(describeBeamMachine({
          allocation,
          floors,
          prices,
          requestedTier: 'spot',
          tier: 'spot',
        },),).toContain(`read on ${FIXTURE_PRICE_READ_ON}`,);
        expect(beamSizesLines({
          allocation,
          floors,
          prices,
        },).join('\n',),).toContain(`read on ${FIXTURE_PRICE_READ_ON}`,);
      },
    },),
    it({
      name: 'lists every tier a create may take and marks spot as the one it asks for first',
      fn: async () => {
        /**
         The listing for a small machine.
         */
        const small = beamSizesLines({
          allocation: {
            memoryGiB: 8,
            vcpus: 4,
          },
          floors: {
            fromDefault: true,
            request: {
              memoryGiB: 8,
              vcpus: 4,
            },
          },
          prices: fixtureBeamPriceListRead(),
        },);
        expect(small.join('\n',),).toContain('* on Beam\'s spot tier',);
        expect(small.join('\n',),).toContain('<- the one a create would take',);
        expect(small.join('\n',),).toContain('on Beam\'s shared tier',);
        expect(small.join('\n',),).toContain('on Beam\'s performance tier',);
        expect(small.join('\n',),).toContain('0.0360 USD per hour',);
        /**
         The listing for a machine larger than shared once took.
         */
        const large = beamSizesLines({
          allocation: {
            memoryGiB: 32,
            vcpus: 16,
          },
          floors: {
            fromDefault: true,
            request: {
              memoryGiB: 32,
              vcpus: 16,
            },
          },
          prices: fixtureBeamPriceListRead(),
        },);
        expect(large.join('\n',),).toContain('on Beam\'s shared tier',);
        expect(large.join('\n',),).toContain('on Beam\'s performance tier',);
        expect(large.join('\n',),).not.toContain('8 vCPUs and 16 GiB',);
      },
    },),
  ],
},);

await describe({
  name: beamCreate.name,
  concurrency: 1,
  children: [
    it({
      name: 'removes the machine a create that reached its deadline left',
      fn: async () => {
        // The deadline is to run out with the machine already made, so a run
        // whose stand-in had not made it yet is repeated under a longer one.
        await boundLongEnough({
          firstBoundMs: FIRST_CREATE_DEADLINE_MS,
          reached: async function removedWhatTheCreateLeft(createTimeoutMs,) {
            await using sandbox = await createSandbox({},);
            // A create may start a background bake through the systemd-run on PATH:
            // only a stand-in may be there.
            await installFakeSystemdRun({ sandbox, },);
            using _path = withEnv({
              name: 'PATH',
              value: sandbox.bin,
            },);
            using _virsh = withEnv({
              name: 'MVM_FAKE_VIRSH_DIR',
              value: sandbox.state,
            },);
            using _prices = withEnv({
              name: 'MVM_PRICE_LISTS_DIR',
              value: join(sandbox.home, '.cache', 'mvm', 'price-lists'),
            },);
            /**
             State directory whose create never answers.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: { newHangs: true, },
            },);
            using _env = withEnv({
              name: 'MVM_BEAM_COMMAND',
              value: beamEnv({ state, }).MVM_BEAM_COMMAND,
            },);
            using _dir = withEnv({
              name: 'MVM_FAKE_BEAM_DIR',
              value: state,
            },);
            /**
             What the timed-out create threw.
             */
            const said = await thrownBy(() => beamCreate({
              createTimeoutMs,
              name: 'dev-timeout',
            },),);
            expect(said,).toContain('creating dev-timeout failed',);
            if (!(await readdir(state,)).includes('new-started',))
              return false;
            /**
             World after the timed-out create.
             */
            const world = await readBeamWorld({ state, },);
            expect(world.machines['mvm-dev-timeout'],).toBeUndefined();
            /**
             Calls the stand-in recorded.
             */
            const calls = await beamCalls({ state, },);
            expect(calls.some(function removed(call,) {
              /**
               The words after `vm`.
               */
              const after = call.slice(call.indexOf('vm',),);
              return (after[1] === 'rm') && (after[2] === 'mvm-dev-timeout');
            },),).toBe(true,);
            return true;
          },
        },);
      },
    },),
    it({
      name: 'removes the machine a create left when its answer cannot be read',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        // A create may start a background bake through the systemd-run on PATH:
        // only a stand-in may be there.
        await installFakeSystemdRun({ sandbox, },);
        using _path = withEnv({
          name: 'PATH',
          value: sandbox.bin,
        },);
        using _virsh = withEnv({
          name: 'MVM_FAKE_VIRSH_DIR',
          value: sandbox.state,
        },);
        using _prices = withEnv({
          name: 'MVM_PRICE_LISTS_DIR',
          value: join(sandbox.home, '.cache', 'mvm', 'price-lists'),
        },);
        /**
         State directory whose create answers output that is not JSON after
         recording the machine.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: { newUnreadableAnswer: true, },
        },);
        using _env = withEnv({
          name: 'MVM_BEAM_COMMAND',
          value: beamEnv({ state, }).MVM_BEAM_COMMAND,
        },);
        using _dir = withEnv({
          name: 'MVM_FAKE_BEAM_DIR',
          value: state,
        },);
        /**
         What the unreadable-answer create threw.
         */
        const said = await thrownBy(() => beamCreate({ name: 'dev-unreadable', },),);
        expect(said,).toContain('could not read',);
        /**
         World after the unreadable-answer create.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dev-unreadable'],).toBeUndefined();
        /**
         Calls the stand-in recorded.
         */
        const calls = await beamCalls({ state, },);
        expect(calls.some(function removed(call,) {
          /**
           The words after `vm`.
           */
          const after = call.slice(call.indexOf('vm',),);
          return (after[1] === 'rm') && (after[2] === 'mvm-dev-unreadable');
        },),).toBe(true,);
      },
    },),
  ],
},);

await describe({
  name: 'Beam record reading and masking',
  concurrency: 1,
  children: [
    it({
      name: 'masks URLs, IPv4, IPv6, UUIDs, emails and long identifiers while keeping ordinary words',
      fn: async () => {
        /**
         The line with every shape a provider gives.
         */
        const line = 'connect https://app.beam.cloud/ws vm-0123456789abcdef 203.0.113.7 2001:db8::1 550e8400-e29b-41d4-a716-446655440000 user@example.com and running at once';
        /**
         The masked line.
         */
        const masked = maskBeamText(line,);
        expect(masked,).toContain('<masked>',);
        expect(masked,).not.toContain('https://',);
        expect(masked,).not.toContain('vm-0123456789abcdef',);
        expect(masked,).not.toContain('203.0.113.7',);
        expect(masked,).not.toContain('2001:db8::1',);
        expect(masked,).not.toContain('550e8400',);
        expect(masked,).not.toContain('user@example.com',);
        expect(masked,).toContain('running at once',);
        expect(maskBeamText('ordinary words stay',),).toBe('ordinary words stay',);
      },
    },),
    it({
      name: 'reads only the machine facts out of a record and keeps no id, stable id or address',
      fn: async () => {
        /**
         The parsed machine description.
         */
        const machine = machineOfRecord({
          value: {
            container_id: 'vm-container-0123456789abcdef',
            id: 'vm-0123456789abcdef',
            name: 'mvm-dev-01',
            public_ipv6: '2001:db8::1',
            spec: {
              cpu: 4_000,
              cpu_tier: 'shared',
              memory: 8_192,
            },
            status: 'RUNNING',
          },
          what: 'vm list',
        },);
        expect(machine,).toEqual({
          fullName: 'mvm-dev-01',
          memoryGiB: 8,
          status: 'running',
          tier: 'shared',
          vcpus: 4,
        },);
        expect(JSON.stringify(machine,),).not.toContain('vm-0123456789abcdef',);
        expect(JSON.stringify(machine,),).not.toContain('2001:db8',);
        /**
         A record with no spec and an unknown tier.
         */
        const bare = machineOfRecord({
          value: {
            name: 'mvm-bare',
            spec: {
              cpu_tier: 'something-else',
            },
            status: 'stopped',
          },
          what: 'vm list',
        },);
        expect(bare,).toEqual({
          fullName: 'mvm-bare',
          memoryGiB: 0,
          status: 'stopped',
          vcpus: 0,
        },);
        expect(await thrownBy(() => machineOfRecord({
          value: {
            spec: {},
          },
          what: 'vm list',
        },),),).toContain('no name',);
        expect(await thrownBy(() => machineOfRecord({
          value: 'not a record',
          what: 'vm list',
        },),),).toContain('not an object',);
        expect(isRecord({}),).toBe(true,);
        expect(isRecord([]),).toBe(false,);
        expect(isRecord(null),).toBe(false,);
      },
    },),
    it({
      name: 'reads a create answer of the asked name and refuses another name',
      fn: async () => {
        /**
         The answer carrying the record.
         */
        const answer: BeamAnswer = {
          status: 0,
          stderr: '',
          stdout: JSON.stringify({
            name: 'mvm-dev',
            spec: {
              cpu: 2_000,
              cpu_tier: 'spot',
              memory: 4_096,
            },
            status: 'running',
          },),
          timedOut: false,
        };
        expect(machineFromCreateAnswer({
          answer,
          fullName: 'mvm-dev',
        },),).toEqual({
          fullName: 'mvm-dev',
          memoryGiB: 4,
          status: 'running',
          tier: 'spot',
          vcpus: 2,
        },);
        expect(await thrownBy(() => machineFromCreateAnswer({
          answer,
          fullName: 'mvm-other',
        },),),).toContain('instead of mvm-other',);
      },
    },),
    it({
      name: 'filters a list answer to mvm-prefixed names and refuses a non-list or unreadable JSON',
      fn: async () => {
        /**
         A list answer holding one mvm machine and one foreign machine.
         */
        const answer: BeamAnswer = {
          status: 0,
          stderr: '',
          stdout: JSON.stringify([
            {
              name: 'mvm-dev',
              spec: {
                cpu: 1_000,
                memory: 2_048,
              },
              status: 'running',
            },
            {
              name: 'foreign-machine',
              spec: {
                cpu: 1_000,
                memory: 2_048,
              },
              status: 'running',
            },
          ],),
          timedOut: false,
        };
        expect(machinesFromListAnswer({ answer, },)
          .map(function nameOf(machine,) {
            return machine.fullName;
          },),).toEqual(['mvm-dev',],);
        expect(await thrownBy(() => machinesFromListAnswer({
          answer: {
            status: 0,
            stderr: '',
            stdout: '{}',
            timedOut: false,
          },
        },),),).toContain('not a list',);
        expect(await thrownBy(() => parseBeamJson({
          answer: {
            status: 1,
            stderr: 'Error: no',
            stdout: '',
            timedOut: false,
          },
          what: 'vm list',
        },),),).toContain('exited 1',);
        expect(await thrownBy(() => parseBeamJson({
          answer: {
            status: 0,
            stderr: '',
            stdout: '',
            timedOut: true,
          },
          what: 'vm list',
        },),),).toContain('did not finish before its deadline',);
        expect(await thrownBy(() => parseBeamJson({
          answer: {
            status: 0,
            stderr: '',
            stdout: 'not json',
            timedOut: false,
          },
          what: 'vm list',
        },),),).toContain('printed no JSON',);
      },
    },),
  ],
},);

await describe({
  name: 'Beam failure words',
  concurrency: 1,
  children: [
    it({
      name: 'recognises capacity refusals and not wrong-request, credential or name failures',
      fn: async () => {
        for (const line of [
          'Error: no spare capacity for the spot tier',
          'Error: code="CAPACITY"',
          'Error: RESOURCE_EXHAUSTED',
          'Error: spot unavailable',
          'Error: insufficient capacity',
          'Error: spot capacity is full',
        ]) {
          expect(isCapacityRefusal({
            status: 1,
            stderr: line,
            stdout: '',
            timedOut: false,
          },),).toBe(true,);
        }
        for (const line of [
          'Error: unauthorized',
          'Error: invalid cpu_tier',
          'Error: a VM named mvm-dev already exists',
          'Error: concurrency_limit_reached: cpu quota exceeded',
        ]) {
          expect(isCapacityRefusal({
            status: 1,
            stderr: line,
            stdout: '',
            timedOut: false,
          },),).toBe(false,);
        }
      },
    },),
    it({
      name: 'recognises the account processor quota refusal and not capacity, credential or name failures',
      fn: async () => {
        /**
         The account processor quota refusal a real shared-tier create answered
         on 2026-12-17 while the account held thirty running spot vCPUs,
         recorded in `package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md`.
         */
        const quotaRefusal = 'Error: concurrency_limit_reached: cpu quota exceeded';
        expect(isAccountQuotaRefusal({
          status: 1,
          stderr: quotaRefusal,
          stdout: '',
          timedOut: false,
        },),).toBe(true,);
        for (const line of [
          'Error: no spare capacity for the spot tier',
          'Error: code="CAPACITY"',
          'Error: unauthorized',
          'Error: a VM named mvm-dev already exists',
        ]) {
          expect(isAccountQuotaRefusal({
            status: 1,
            stderr: line,
            stdout: '',
            timedOut: false,
          },),).toBe(false,);
        }
      },
    },),
    it({
      name: 'words the account processor quota refusal with both counts and how the call works again',
      fn: async () => {
        expect(accountQuotaRefusalMessage({
          count: 2,
          name: 'yd-03',
          prefix: 'yd-',
          reason: 'Error: concurrency_limit_reached: cpu quota exceeded',
          total: 4,
        },),).toContain('the account\'s processors are all in use',);
        expect(accountQuotaRefusalMessage({
          count: 2,
          name: 'yd-03',
          prefix: 'yd-',
          reason: 'Error: concurrency_limit_reached: cpu quota exceeded',
          total: 4,
        },),).toContain('2 machines stand under the caller\'s prefix "yd-"',);
        expect(accountQuotaRefusalMessage({
          count: 1,
          name: 'yd-03',
          prefix: 'yd-',
          reason: 'Error: concurrency_limit_reached: cpu quota exceeded',
          total: 1,
        },),).toContain('1 machine stands under the caller\'s prefix "yd-"',);
        expect(accountQuotaRefusalMessage({
          count: 1,
          name: 'yd-03',
          prefix: 'yd-',
          reason: 'Error: concurrency_limit_reached: cpu quota exceeded',
          total: 2,
        },),).toContain('works again when one of them ends',);
      },
    },),
    it({
      name: 'recognises the shared tier\'s size refusal and not capacity, credential, network or image failures',
      fn: async () => {
        /**
         The shared-tier size refusal, copied from the real answer of
         `beam --no-input --json vm new --cpu 16 --memory 32768 --cpu-tier shared
         --no-desktop --no-ssh --ttl 600 <a throwaway name>` on 2026-12-16; the
         command and its exact stderr are recorded in
         `package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md`.
         */
        const sharedSizeRefusal = 'Error: the shared tier supports at most 8 vCPU and 16 GiB RAM';
        expect(isSharedSizeRefusal({
          status: 1,
          stderr: sharedSizeRefusal,
          stdout: '',
          timedOut: false,
        },),).toBe(true,);
        expect(isCapacityRefusal({
          status: 1,
          stderr: sharedSizeRefusal,
          stdout: '',
          timedOut: false,
        },),).toBe(false,);
        for (const line of [
          'Error: no spare capacity for the shared tier',
          'Error: code="CAPACITY"',
          'Error: unauthorized',
          'Error: connect 203.0.113.7 failed: Connection refused',
          'Error: image not found: nope',
          'Error: the performance tier supports at most 16 vCPU and 32 GiB RAM',
        ]) {
          expect(isSharedSizeRefusal({
            status: 1,
            stderr: line,
            stdout: '',
            timedOut: false,
          },),).toBe(false,);
        }
      },
    },),
    it({
      name: 'mixes a failed answer into one masked line and says when the command wrote none',
      fn: async () => {
        expect(beamFailureText({
          status: 1,
          stderr: 'Error: connect 203.0.113.7 failed',
          stdout: '',
          timedOut: false,
        },),).toBe('Error: connect <masked> failed',);
        expect(beamFailureText({
          status: 1,
          stderr: '',
          stdout: '',
          timedOut: false,
        },),).toContain('exited 1 and wrote nothing',);
        expect(beamFailureText({
          status: 0,
          stderr: '',
          stdout: '',
          timedOut: true,
        },),).toContain('stopped at its deadline',);
        expect(beamFailureText({
          stderr: '',
          stdout: '',
          timedOut: false,
        },),).toContain('ended by a signal',);
      },
    },),
    it({
      name: 'refuses a location, because Beam places machines itself',
      fn: async () => {
        expect(locationRefusal({ location: 'bhs5', },),).toContain('drop --location "bhs5"',);
      },
    },),
    it({
      name: 'names the size option and the size when refusing a named size outright',
      fn: async () => {
        expect(namedSizeRefusal({
          overrideFlag: '--server-type',
          serverType: 'b3-8',
        },),).toContain('--server-type "b3-8"',);
        expect(namedSizeRefusal({ serverType: 'b3-8', },),).toContain('the size option "b3-8"',);
      },
    },),
  ],
},);

await describe({
  name: 'Beam bounded wait against the stand-in',
  concurrency: 1,
  children: [
    it({
      name: 'returns after two reads an interval apart both find the machine gone',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory of this case.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
        },);
        using _env = withEnv({
          name: 'MVM_BEAM_COMMAND',
          value: beamEnv({ state, }).MVM_BEAM_COMMAND,
        },);
        using _dir = withEnv({
          name: 'MVM_FAKE_BEAM_DIR',
          value: state,
        },);
        await waitUntilBeamGone({
          name: 'dev',
          pollMs: 5,
          rl: QUIET_LOG,
          // Success is wanted here, so the bound must not be what decides.
          timeoutMs: HANG_LIMIT_MS,
        },);
        expect((await beamCalls({ state, },)).length,).toBeGreaterThanOrEqual(2,);
      },
    },),
    it({
      name: 'throws the not-confirmed sentence when the listing keeps showing the machine to its bound',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding a machine that stays.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-dev': standInMachine({
              memoryGiB: 8,
              name: 'mvm-dev',
              tier: 'spot',
              vcpus: 4,
            },),
          },
          sandbox,
        },);
        using _env = withEnv({
          name: 'MVM_BEAM_COMMAND',
          value: beamEnv({ state, }).MVM_BEAM_COMMAND,
        },);
        using _dir = withEnv({
          name: 'MVM_FAKE_BEAM_DIR',
          value: state,
        },);
        /**
         What the wait threw.
         */
        const said = await thrownBy(() => waitUntilBeamGone({
          name: 'dev',
          pollMs: 5,
          rl: QUIET_LOG,
          timeoutMs: 40,
        },),);
        expect(said,).toContain('did not confirm it gone',);
        expect(said,).toContain('mvm --backend beam list',);
        expect(said,).toContain('mvm --backend beam destroy dev',);
        expect(said,).toContain('the listing still showed it as running after 40ms',);
        expect(destroyNotConfirmedMessage({
          name: 'dev',
          reason: 'the listing still showed it as running after 40ms',
        },),).toBe(said,);
      },
    },),
    it({
      name: 'discards a machine a failed create left, and says when no listing holds it',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding a machine to discard.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-dev': standInMachine({
              memoryGiB: 8,
              name: 'mvm-dev',
              tier: 'spot',
              vcpus: 4,
            },),
          },
          sandbox,
        },);
        using _env = withEnv({
          name: 'MVM_BEAM_COMMAND',
          value: beamEnv({ state, }).MVM_BEAM_COMMAND,
        },);
        using _dir = withEnv({
          name: 'MVM_FAKE_BEAM_DIR',
          value: state,
        },);
        /**
         What discarding found.
         */
        const gone = await discardBeamMachine({
          fullName: 'mvm-dev',
          rl: QUIET_LOG,
        },);
        expect(gone,).toEqual({
          failure: '',
          removed: true,
        },);
        /**
         What discarding the absent name found.
         */
        const absent = await discardBeamMachine({
          fullName: 'mvm-dev',
          rl: QUIET_LOG,
        },);
        expect(absent,).toEqual({
          failure: '',
          removed: false,
        },);
      },
    },),
    it({
      name: 'reports a discard whose rm fails without claiming the machine is gone',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose rm refuses.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-dev': standInMachine({
              memoryGiB: 8,
              name: 'mvm-dev',
              tier: 'spot',
              vcpus: 4,
            },),
          },
          scenario: { rmFails: true, },
          sandbox,
        },);
        using _env = withEnv({
          name: 'MVM_BEAM_COMMAND',
          value: beamEnv({ state, }).MVM_BEAM_COMMAND,
        },);
        using _dir = withEnv({
          name: 'MVM_FAKE_BEAM_DIR',
          value: state,
        },);
        /**
         What discarding found.
         */
        const result = await discardBeamMachine({
          fullName: 'mvm-dev',
          rl: QUIET_LOG,
        },);
        expect(result.removed,).toBe(false,);
        expect(result.failure,).not.toBe('',);
      },
    },),
  ],
},);

await describe({
  name: 'Beam push ranges',
  children: [
    it({
      name: 'names a range file from the destination and its index',
      fn: async () => {
        expect(pushRangePathOf({
          guestPath: '/root/a.bin',
          index: 2,
        },),).toBe('/root/a.bin.mvm-range-2',);
      },
    },),
    it({
      name: 'splits a hundred-mebibyte file into the cap of ranges that cover every byte once',
      fn: async () => {
        /**
         Size of the split file.
         */
        const size = 104_857_600;
        /**
         Ranges the size splits into.
         */
        const ranges = pushRangesOf({
          guestPath: '/root/payload.bin',
          size,
        },);
        expect(ranges.length,).toBe(8,);
        expect(ranges[0]?.start,).toBe(0,);
        expect(ranges.at(-1,)?.end,).toBe(size - 1,);
        for (let index = 1; index < ranges.length; index += 1) {
          expect(ranges[index]?.start,).toBe((ranges[index - 1]?.end ?? 0) + 1,);
          expect(ranges[index]?.guestPath,).toBe(`/root/payload.bin.mvm-range-${String(index,)}`,);
        }
      },
    },),
    it({
      name: 'keeps a file at the compression floor in one range covering the whole file',
      fn: async () => {
        expect(pushRangesOf({
          guestPath: '/root/floor.bin',
          size: PUSH_COMPRESSION_MIN_BYTES,
        },),).toEqual([
          {
            end: PUSH_COMPRESSION_MIN_BYTES - 1,
            guestPath: '/root/floor.bin.mvm-range-0',
            start: 0,
          },
        ],);
      },
    },),
    it({
      name: 'leaves out an empty trailing range for a size that divides evenly',
      fn: async () => {
        /**
         Size whose range target divides it evenly.
         */
        const size = 8_388_608;
        /**
         Ranges the size splits into.
         */
        const ranges = pushRangesOf({
          guestPath: '/root/even.bin',
          size,
        },);
        expect(ranges.length,).toBe(2,);
        expect(ranges[1]?.end,).toBe(size - 1,);
      },
    },),
  ],
},);
