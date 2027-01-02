/**
 The real deadline defaults stay today's numbers; the environment variables
 only shorten them when a caller names a positive bound. These readers are
 pinned here so the short bounds the deadline cases set cannot drift the
 defaults, and no case waits out a real bound.

 @module
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  agentDeadlineMs,
  beamListTimeoutMs,
  beamRmTimeoutMs,
  DEFAULT_GUEST_EXEC_LIMITS,
  podmanListTimeoutMs,
  VIRSH_DEADLINE_MS,
  virshDeadlineMs,
} from '../dist/final/node/index.mjs';
import { it, } from './fixture.test-limits.ts';

/**
 Runs a case with one variable set, restoring its prior value.
 */
function withVariable(
  name: string,
  value: string,
): Disposable {
  const prior = process.env[name];
  process.env[name] = value;
  return {
    [Symbol.dispose]() {
      if (prior === undefined)
        Reflect.deleteProperty(process.env, name,);
      else
        process.env[name] = prior;
    },
  };
}

/**
 Runs a case with one variable unset, restoring its prior value.
 */
function withoutVariable(name: string,): Disposable {
  const prior = process.env[name];
  Reflect.deleteProperty(process.env, name,);
  return {
    [Symbol.dispose]() {
      if (prior === undefined)
        Reflect.deleteProperty(process.env, name,);
      else
        process.env[name] = prior;
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: beamListTimeoutMs.name,
      children: [
        it({
          name: 'answers sixty seconds without the variable and two seconds with it',
          fn: async () => {
            using unset = withoutVariable('MVM_BEAM_LIST_TIMEOUT_MS',);
            expect(beamListTimeoutMs(),).toBe(60_000,);
          },
        },),
        it({
          name: 'answers two seconds when the variable asks for two seconds',
          fn: async () => {
            using set = withVariable('MVM_BEAM_LIST_TIMEOUT_MS', '2000',);
            expect(beamListTimeoutMs(),).toBe(2_000,);
          },
        },),
      ],
    },),
    describe({
      name: beamRmTimeoutMs.name,
      children: [
        it({
          name: 'answers two minutes without the variable',
          fn: async () => {
            using unset = withoutVariable('MVM_BEAM_RM_TIMEOUT_MS',);
            expect(beamRmTimeoutMs(),).toBe(120_000,);
          },
        },),
      ],
    },),
    describe({
      name: podmanListTimeoutMs.name,
      children: [
        it({
          name: 'answers sixty seconds without the variable',
          fn: async () => {
            using unset = withoutVariable('MVM_PODMAN_LIST_TIMEOUT_MS',);
            expect(podmanListTimeoutMs(),).toBe(60_000,);
          },
        },),
      ],
    },),
    describe({
      name: virshDeadlineMs.name,
      children: [
        it({
          name: 'answers two minutes without the variable',
          fn: async () => {
            using unset = withoutVariable('MVM_VIRSH_TIMEOUT_MS',);
            expect(VIRSH_DEADLINE_MS,).toBe(120_000,);
            expect(virshDeadlineMs(),).toBe(120_000,);
          },
        },),
      ],
    },),
    describe({
      name: agentDeadlineMs.name,
      children: [
        it({
          name: 'answers ninety seconds for a sixty-second request without the variable',
          fn: async () => {
            using unset = withoutVariable('MVM_VIRSH_AGENT_TIMEOUT_MS',);
            expect(DEFAULT_GUEST_EXEC_LIMITS.agentCallTimeoutSeconds,).toBe(60,);
            expect(agentDeadlineMs(60,),).toBe(90_000,);
          },
        },),
      ],
    },),
  ],
},);
