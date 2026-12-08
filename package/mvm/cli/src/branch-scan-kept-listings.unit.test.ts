/**
 The kept-listing class reads a line as a machine's line of a listing by the shape
 `mvm list` prints, and these are the shapes its printers themselves write.

 The lines here are never typed: each case asks the built `mvm` for a listing of
 machines it hands the package's own stand-ins, one machine for every state the
 backend's printer can write, and reads the rows the printer printed. The stand-in
 host tools are `fixture.cli-harness.ts`'s fake `virsh`; the stand-in cloud APIs are
 `fixture.cloud-api-stand-in.ts`, loaded into the child process, so no request
 leaves this machine and no machine exists anywhere.

 The states each case asks for are held here, in the producer's own words, and never
 read from `./listing-states.ts`, which is the list the rule itself reads: a state
 that list loses must turn a row here red, and it cannot do that if the row is never
 asked for.

 The labels are the invented ones the scan's own tests use (`zz-` and a body), so no
 machine of any round is named here. Every value is made up for this file.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { isAListingLine, } from '@monochromatic-dev/mvm-cli';

import {
  createSandbox,
  fakeVirshEnv,
  runCli,
  type Sandbox,
} from './fixture.cli-harness.ts';
import {
  hetznerEnv,
  ovhEnv,
  prepareCloud,
} from './fixture.cloud-cli-harness.ts';

//region The states each producer can write

/**
 The state strings `virsh list --all` prints in its state column, which the libvirt
 backend hands the printer unchanged.

 They are libvirt's own enum, `tools/virsh-domain-monitor.c:129-140` (master, commit
 `d6c09bf`), quoted whole in
 `doc/troubleshooting/libvirt-undefine-leaves-an-active-domain-running.md:37-51`.
 Two of them are two words.
 */
const THE_STATES_VIRSH_PRINTS: readonly string[] = [
  'no state',
  'running',
  'idle',
  'paused',
  'in shutdown',
  'shut off',
  'crashed',
  'pmsuspended',
];

/**
 The statuses OVHcloud's schema gives one instance, in the case it spells them.

 Every value is copied from `OvhInstanceState` (`./backend/ovh/types.ts:29-60`),
 whose own doc names the schema it was taken from (`https://ca.api.ovh.com/v1/cloud.json`,
 read 2026-11-28).
 */
const THE_STATUSES_OVHCLOUD_GIVES: readonly string[] = [
  'ACTIVE',
  'BUILD',
  'BUILDING',
  'DELETED',
  'DELETING',
  'ERROR',
  'HARD_REBOOT',
  'MIGRATING',
  'PASSWORD',
  'PAUSED',
  'REBOOT',
  'REBUILD',
  'RESCUE',
  'RESCUED',
  'RESCUING',
  'RESIZE',
  'RESIZED',
  'RESUMING',
  'REVERT_RESIZE',
  'SHELVED',
  'SHELVED_OFFLOADED',
  'SHELVING',
  'SHUTOFF',
  'SNAPSHOTTING',
  'SOFT_DELETED',
  'STOPPED',
  'SUSPENDED',
  'UNKNOWN',
  'UNRESCUING',
  'UNSHELVING',
  'VERIFY_RESIZE',
];

/**
 The state words an OVHcloud machine's row carries, which are those statuses
 lowercased by the backend that hands them to the printer
 (`./backend/ovh/destroy-and-list.ts:422-423`).
 */
const OVHCLOUD_ROWS_CARRY: readonly string[] = THE_STATUSES_OVHCLOUD_GIVES
  .map(function lowercased(status,) {
    return status.toLowerCase();
  },);

/**
 The statuses Hetzner Cloud's own OpenAPI document lists for a server, which the
 backend hands the printer as they arrive (`./backend/hetzner/destroy-and-list.ts:267`).

 They are the `status` enum of the servers list in
 `https://docs.hetzner.cloud/cloud.spec.json`, read 2026-12-08.
 */
const THE_STATUSES_HETZNER_ANSWERS: readonly string[] = [
  'running',
  'initializing',
  'starting',
  'stopping',
  'off',
  'deleting',
  'migrating',
  'rebuilding',
  'unknown',
];

//endregion The states each producer can write

//region Made-up machines and the rows a listing gives them

/**
 How many characters of a row its machine's label takes, which is the label's own
 length in this file: `zz-`, two letters for the backend and two digits.
 */
const LABEL_LENGTH = 8;

/**
 One machine this file gives a stand-in, named for its backend and its place in the
 list of states.
 */
type MadeUpMachine = {
  readonly label: string;
  readonly state: string;
};

/**
 The machines one listing is asked for: one for each state, in the order the states
 are given, each labelled with the backend's two letters and its place in that list.

 @param states - the state words the backend's printer can write

 @param backendLetters - two letters naming the backend in the labels

 @returns one made-up machine for each state, in the states' own order

 @example
 ```ts
 machinesFor({ states: THE_STATES_VIRSH_PRINTS, backendLetters: 'lv' });
 ```
 */
function machinesFor({
  backendLetters,
  states,
}: {
  readonly backendLetters: string;
  readonly states: readonly string[];
},): readonly MadeUpMachine[] {
  return states.map(function machineAt(state, index,) {
    return {
      label: `zz-${backendLetters}-${String(index + 1,).padStart(2, '0',)}`,
      state,
    };
  },);
}

/**
 The rows `mvm list` printed, in the order it printed them.

 @param listing - what the command wrote to its standard output

 @returns every non-empty line of it

 @example
 ```ts
 const rows = rowsOf({ listing: printed });
 ```
 */
function rowsOf({ listing, }: { readonly listing: string; },): readonly string[] {
  return listing.split('\n',)
    .filter(function notEmpty(line,) {
      return line !== '';
    },);
}

/**
 The label at the head of one printed row.

 @param row - one line `mvm list` printed, whose label is padded to the name column's
 width

 @returns the row's first characters, which are its machine's label

 @example
 ```ts
 labelOf({ row: 'zz-lv-01                 running  (2 vCPUs, 8 GiB)' });
 ```
 */
function labelOf({ row, }: { readonly row: string; },): string {
  return row.slice(
    0,
    LABEL_LENGTH,
  );
}

/**
 Writes the metadata that records a libvirt guest's size, so `mvm list` prints the
 size clause of that guest's row: the printer says nothing about a size it cannot
 read.

 @param label - the guest's label, which is the name of its folder

 @param sandbox - sandbox whose disposable home holds the machines' folders

 @example
 ```ts
 await recordASize({ label: 'zz-lv-01', sandbox });
 ```
 */
async function recordASize({
  label,
  sandbox,
}: {
  readonly label: string;
  readonly sandbox: Sandbox;
},): Promise<void> {
  /**
   The guest's own folder under the account's data directory.
   */
  const folder = join(
    sandbox.vms,
    label,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  await writeFile(
    join(
      folder,
      'meta.json',
    ),
    JSON.stringify({
      createdAt: '2026-12-08T00:00:00-05:00',
      defaultUser: 'stand-in',
      image: 'stand-in',
      memoryGiB: 8,
      osFamily: 'linux',
      shell: '/bin/sh',
      vcpus: 2,
    },),
  );
}

/**
 What one listing broke of its promise, each line named.

 Every row the printer printed is a listing's line, it carries its own machine's
 label, and it carries the state its backend answered for that machine.

 @param machines - the machines the listing was asked for

 @param listing - what `mvm list` printed

 @returns one line for each promise a row broke, or none when every row kept them

 @example
 ```ts
 const broken = rowsThatBreakTheirPromise({ machines, listing: printed });
 ```
 */
function rowsThatBreakTheirPromise({
  listing,
  machines,
}: {
  readonly listing: string;
  readonly machines: readonly MadeUpMachine[];
},): readonly string[] {
  /**
   The rows the printer printed.
   */
  const rows = rowsOf({ listing, },);
  if (rows.length !== machines.length) {
    return [`the listing printed ${String(rows.length,)} rows rather than ${String(machines.length,)}`];
  }
  return rows.flatMap(function brokenAt(row, index,) {
    /**
     The machine this row stands for, which the row's own place in the listing
     names.
     */
    const machine = machines[index];
    if (machine === undefined) return [row];
    /**
     What this row broke, each named.
     */
    const broken: string[] = [];
    if (labelOf({ row, },) !== machine.label) {
      broken.push(`the row ${JSON.stringify(row,)} does not begin with ${machine.label}`);
    }
    if (!row.includes(machine.state,)) {
      broken.push(`the row ${JSON.stringify(row,)} does not carry its state ${machine.state}`);
    }
    if (!isAListingLine(row,)) {
      broken.push(`the scan does not read the row ${JSON.stringify(row,)} as a listing`);
    }
    return broken;
  },);
}

//endregion Made-up machines and the rows a listing gives them

//region The prose that is not a listing

await describe({
  name: isAListingLine.name,
  children: [
    it({
      name: 'finds nothing for the wrapped quotation of a planning page that a commit message carried, whose words are a label, a state and a place in English',
      fn: async () => {
        // This is line 5 of commit 0705491897's message, which the scan refused on
        // 2026-12-08 as a kept listing: `re-export` read as a label, `in` as
        // libvirt's state word and the later ` in ` as the place a machine stands
        // in. It names no machine.
        expect(isAListingLine("re-export in the root makes the root use the folder)\" and \"So every `lib.rs` in the target tree holds only `mod` lines and",),)
          .toBe(false,);
      },
    },),

    it({
      name: 'finds nothing for prose that opens with a hyphenated word and uses a state word as English',
      fn: async () => {
        // Each line opens with a word of a label's shape and carries one of the
        // state words as an English word, which the rule that read a state by its
        // first token took for a machine's line. Every line was refused by that
        // rule: it needs only the word `in` later, or a size named anywhere.
        for (const line of [
          're-export in the tree in the plan',
          'co-author error in the plan\'s prose',
          're-export running in the same folder',
          're-create active in the second pass',
        ]) {
          expect(isAListingLine(line,),)
            .toBe(false,);
        }
      },
    },),
  ],
},);

//endregion The prose that is not a listing

//region The rows each backend's printer prints

await describe({
  name: 'every state a printer can write',
  concurrency: 1,
  children: [
    it({
      name: 'is read as a listing for libvirt, whose printer writes virsh\'s own state column',
      fn: async () => {
        /**
         The machines this case asks the listing for: one per state string virsh
         prints.
         */
        const machines = machinesFor({
          backendLetters: 'lv',
          states: THE_STATES_VIRSH_PRINTS,
        },);
        await using sandbox = await createSandbox({
          domains: machines.map(function domain(one,) {
            return {
              name: `mvm-${one.label}`,
              state: one.state,
            };
          },),
        },);
        for (const machine of machines) {
          // oxlint-disable-next-line no-await-in-loop -- one write per machine, and the listing waits for all of them
          await recordASize({
            label: machine.label,
            sandbox,
          },);
        }
        const listed = await runCli({
          args: ['list',],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(listed.exitCode,).toBe(0,);
        expect(rowsThatBreakTheirPromise({
          listing: listed.stdout,
          machines,
        },),).toEqual([],);
      },
      timeout: 120_000,
    },),

    it({
      name: 'is read as a listing for OVHcloud, whose printer writes the schema\'s statuses lowercased and the region the machine stands in',
      fn: async () => {
        /**
         The machines this case asks the listing for: one per status the schema
         gives an instance, but a deleted one, which the backend drops before the
         printer ever sees it.
         */
        const machines = machinesFor({
          backendLetters: 'ov',
          states: OVHCLOUD_ROWS_CARRY.filter(function notDeleted(state,) {
            return state !== 'deleted';
          },),
        },);
        await using sandbox = await createSandbox({},);
        const state = await prepareCloud({
          machines: { instances: machines.map(function instance(one,) {
            return {
              id: `zz-instance-${one.label}`,
              name: `mvm-${one.label}`,
              status: one.state.toUpperCase(),
            };
          },), },
          sandbox,
        },);
        const listed = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'ovh',],
          env: ovhEnv({ state, },),
          sandbox,
        },);
        expect(listed.exitCode,).toBe(0,);
        expect(rowsThatBreakTheirPromise({
          listing: listed.stdout,
          machines,
        },),).toEqual([],);
      },
      timeout: 120_000,
    },),

    it({
      name: 'is read as a listing for Hetzner, whose printer writes the status the provider answered',
      fn: async () => {
        /**
         The machines this case asks the listing for: one per status Hetzner's own
         document lists for a server.
         */
        const machines = machinesFor({
          backendLetters: 'hz',
          states: THE_STATUSES_HETZNER_ANSWERS,
        },);
        await using sandbox = await createSandbox({},);
        const state = await prepareCloud({
          machines: { servers: machines.map(function server(one,) {
            return {
              id: `zz-server-${one.label}`,
              name: `mvm-${one.label}`,
              status: one.state,
            };
          },), },
          sandbox,
        },);
        const listed = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'hetzner',],
          env: hetznerEnv({ state, },),
          sandbox,
        },);
        expect(listed.exitCode,).toBe(0,);
        expect(rowsThatBreakTheirPromise({
          listing: listed.stdout,
          machines,
        },),).toEqual([],);
      },
      timeout: 120_000,
    },),

    it({
      name: 'is read as a listing when the printer puts a shared name\'s identifier at the end of the row',
      fn: async () => {
        /**
         Two rows of one name, which is the one listing where the printer writes
         each machine's identifier after the place it stands in.
         */
        await using sandbox = await createSandbox({},);
        const state = await prepareCloud({
          machines: {
            instances: [
              {
                id: 'zz-instance-one',
                name: 'mvm-zz-ov-shared',
                status: 'ACTIVE',
              },
              {
                id: 'zz-instance-two',
                name: 'mvm-zz-ov-shared',
                status: 'ACTIVE',
              },
            ],
          },
          sandbox,
        },);
        const listed = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'ovh',],
          env: ovhEnv({ state, },),
          sandbox,
        },);
        expect(listed.exitCode,).toBe(0,);
        /**
         The printed rows, which both carry the shared name.
         */
        const rows = rowsOf({ listing: listed.stdout, },);
        expect(rows,).toHaveLength(2,);
        // The identifier stands at the end of each row, after the place clause, and
        // the scan still reads the whole row as a listing's line.
        expect(rows.map(function endsInItsIdentifier(row,) {
          return row.slice(-'zz-instance-one'.length,);
        },),).toEqual(['zz-instance-one', 'zz-instance-two',],);
        expect(rows.filter(function notAListing(row,) {
          return !isAListingLine(row,);
        },),).toEqual([],);
      },
      timeout: 120_000,
    },),

    it({
      name: 'carries no row for an OVHcloud status the backend drops before the printer sees it',
      fn: async () => {
        // A positive control for the OVHcloud case above: the state `deleted` has no
        // printed row to read, and the machine under it must not be counted as one
        // the printer left out of this case by mistake.
        await using sandbox = await createSandbox({},);
        const state = await prepareCloud({
          machines: { instances: [
            {
              id: 'zz-instance-gone',
              name: 'mvm-zz-ov-gone',
              status: 'DELETED',
            },
            {
              id: 'zz-instance-standing',
              name: 'mvm-zz-ov-standing',
              status: 'ACTIVE',
            },
          ], },
          sandbox,
        },);
        const listed = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'ovh',],
          env: ovhEnv({ state, },),
          sandbox,
        },);
        expect(listed.exitCode,).toBe(0,);
        /**
         The printed rows.
         */
        const rows = rowsOf({ listing: listed.stdout, },);
        expect(rows,).toHaveLength(1,);
        expect(rows[0]?.startsWith('zz-ov-standing ',),).toBe(true,);
      },
      timeout: 120_000,
    },),
  ],
},);

//endregion The rows each backend's printer prints
