/**
 The properties and the stop command line of one container hand-over service: the words systemd reads, the label-selected
 removal command, and which service kinds carry a binding to their owning unit or a stop command.

 The quoting cases are the syntax the producer reads (`systemd.syntax(7)` for quoting and `systemd.service(5)` for command lines),
 and the percent and dollar behaviour was measured against systemd 262 on 2026-12-18: a percent sign in a property is passed
 literally, and a dollar sign is doubled to reach the command as one dollar sign.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  CONTAINER_SERVICE_LABEL,
  CONTAINER_SERVICE_SECONDS,
  KILL_MODE_OF_A_CONTAINER_SERVICE,
  LAUNCH_UNIT_CPU_PERCENT,
  LAUNCH_UNIT_MEMORY,
  LAUNCH_UNIT_TASK_COUNT,
  containerCleanupCommandLineOf,
  containerServicePropertiesOf,
  systemdCommandWordOf,
} from '../dist/final/node/index.mjs';

/**
 The cap words every container service carries beside its bound, which the guard of a run requires of every unit it lets start.
 */
const CAP_WORDS: readonly string[] = [
  `--property=MemoryMax=${LAUNCH_UNIT_MEMORY}`,
  `--property=MemorySwapMax=${LAUNCH_UNIT_MEMORY}`,
  `--property=CPUQuota=${String(LAUNCH_UNIT_CPU_PERCENT,)}%`,
  `--property=TasksMax=${String(LAUNCH_UNIT_TASK_COUNT,)}`,
];

/**
 The owning unit one service property test binds to.
 */
const OWN_UNIT = 'pi-copy-route.service';

/**
 The hand-over service unit one property test names.
 */
const SERVICE_UNIT = 'container-of-copy-route-12345678';

/**
 The account podman path one property test removes containers with.
 */
const ACCOUNT_PODMAN = '/usr/bin/podman';

/**
 The cleanup command one test expects for the plain account podman.
 */
const CLEANUP = containerCleanupCommandLineOf({
  podman: ACCOUNT_PODMAN,
  unitName: SERVICE_UNIT,
},);

await describe({
  name: '',
  children: [
    describe({
      name: systemdCommandWordOf.name,
      children: [
        it({
          name: 'wraps a plain word in double quotes',
          fn: async () => {
            expect(systemdCommandWordOf({ word: ACCOUNT_PODMAN, },),).toBe('"/usr/bin/podman"',);
          },
        },),
        it({
          name: 'keeps a space and a single quote inside the one quoted word',
          fn: async () => {
            expect(systemdCommandWordOf({ word: '/data/my repo', },),).toBe('"/data/my repo"',);
            expect(systemdCommandWordOf({ word: "/data/a'b", },),).toBe(`"/data/a'b"`,);
          },
        },),
        it({
          name: 'escapes backslash and double quote for systemd\'s quoting, doubles a dollar sign, and leaves a percent sign alone',
          fn: async () => {
            expect(systemdCommandWordOf({ word: String.raw`/data/a"b\c$d%e`, },),).toBe(String.raw`"/data/a\"b\\c$$d%e"`,);
            expect(systemdCommandWordOf({ word: '/data/a%h', },),).toBe('"/data/a%h"',);
          },
        },),
        it({
          name: 'keeps a line break inside one quoted word and escapes a word that is only a semicolon',
          fn: async () => {
            expect(systemdCommandWordOf({ word: '/data/a\nb', },),).toBe('"/data/a\nb"',);
            expect(systemdCommandWordOf({ word: ';', },),).toBe(String.raw`\;`,);
          },
        },),
      ],
    },),
    describe({
      name: containerCleanupCommandLineOf.name,
      children: [
        it({
          name: 'quotes every word and selects this hand-over\'s container by its own label',
          fn: async () => {
            expect(CLEANUP,).toBe([
              '"/usr/bin/podman"',
              '"rm"',
              '"--force"',
              '"--time=0"',
              '"--ignore"',
              '"--filter"',
              `"label=${CONTAINER_SERVICE_LABEL}=${SERVICE_UNIT}"`,
            ].join(' ',),);
            expect(CONTAINER_SERVICE_LABEL,).toBe('pi-container-service',);
          },
        },),
        it({
          name: 'quotes a podman path that carries a space and a dollar sign',
          fn: async () => {
            expect(containerCleanupCommandLineOf({
              podman: '/data/my podman/$bin',
              unitName: SERVICE_UNIT,
            },),).toBe([
              '"/data/my podman/$$bin"',
              '"rm"',
              '"--force"',
              '"--time=0"',
              '"--ignore"',
              '"--filter"',
              `"label=${CONTAINER_SERVICE_LABEL}=${SERVICE_UNIT}"`,
            ].join(' ',),);
          },
        },),
      ],
    },),
    describe({
      name: containerServicePropertiesOf.name,
      children: [
        it({
          name: 'gives a run service its bound, kill mode, binding to the owning unit and both stop commands',
          fn: async () => {
            expect(containerServicePropertiesOf({
              ownUnit: OWN_UNIT,
              unitName: SERVICE_UNIT,
              podman: ACCOUNT_PODMAN,
              bindsToOwningUnit: true,
              removesItsContainer: true,
            },),).toStrictEqual([
              `--property=RuntimeMaxSec=${String(CONTAINER_SERVICE_SECONDS,)}`,
              ...CAP_WORDS,
              '--property=Type=exec',
              `--property=KillMode=${KILL_MODE_OF_A_CONTAINER_SERVICE}`,
              `--property=BindsTo=${OWN_UNIT}`,
              `--property=After=${OWN_UNIT}`,
              `--property=ExecStop=${CLEANUP}`,
              `--property=ExecStopPost=${CLEANUP}`,
            ],);
          },
        },),
        it({
          name: 'binds a create service to its owning unit without removing the created container when the create exits',
          fn: async () => {
            expect(containerServicePropertiesOf({
              ownUnit: OWN_UNIT,
              unitName: SERVICE_UNIT,
              podman: ACCOUNT_PODMAN,
              bindsToOwningUnit: true,
              removesItsContainer: false,
            },),).toStrictEqual([
              `--property=RuntimeMaxSec=${String(CONTAINER_SERVICE_SECONDS,)}`,
              ...CAP_WORDS,
              '--property=Type=exec',
              `--property=KillMode=${KILL_MODE_OF_A_CONTAINER_SERVICE}`,
              `--property=BindsTo=${OWN_UNIT}`,
              `--property=After=${OWN_UNIT}`,
            ],);
          },
        },),
        it({
          name: 'binds a start service to its owning unit without removing the container when the attached start exits',
          fn: async () => {
            expect(containerServicePropertiesOf({
              ownUnit: OWN_UNIT,
              unitName: SERVICE_UNIT,
              podman: ACCOUNT_PODMAN,
              bindsToOwningUnit: true,
              removesItsContainer: false,
            },),).toStrictEqual([
              `--property=RuntimeMaxSec=${String(CONTAINER_SERVICE_SECONDS,)}`,
              ...CAP_WORDS,
              '--property=Type=exec',
              `--property=KillMode=${KILL_MODE_OF_A_CONTAINER_SERVICE}`,
              `--property=BindsTo=${OWN_UNIT}`,
              `--property=After=${OWN_UNIT}`,
            ],);
          },
        },),
        it({
          name: 'leaves a command that starts no container without a binding or stop command',
          fn: async () => {
            expect(containerServicePropertiesOf({
              ownUnit: OWN_UNIT,
              unitName: SERVICE_UNIT,
              podman: ACCOUNT_PODMAN,
              bindsToOwningUnit: false,
              removesItsContainer: false,
            },),).toStrictEqual([
              `--property=RuntimeMaxSec=${String(CONTAINER_SERVICE_SECONDS,)}`,
              ...CAP_WORDS,
              '--property=Type=exec',
              `--property=KillMode=${KILL_MODE_OF_A_CONTAINER_SERVICE}`,
            ],);
          },
        },),
      ],
    },),
  ],
},);
