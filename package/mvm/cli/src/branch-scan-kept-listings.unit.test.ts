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
 asked for. The last control is the other side of the same coin: it reads the words
 each producer's own file spells and fails when the rule's tables and they differ,
 so a producer that gains a state turns something red too.

 The labels are the invented ones the scan's own tests use (`zz-` and a body), so no
 machine of any round is named here. Every value is made up for this file.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  HETZNER_LISTING_STATES,
  isAListingLine,
  isAListingLineAsMainReadsIt,
  LIBVIRT_LISTING_STATES,
  OVHCLOUD_LISTING_STATES,
  THE_WORDS_THE_MATCHER_ON_MAIN_KNOWS,
} from '@monochromatic-dev/mvm-cli';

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
 The two letters each backend's machines carry in this file's labels.
 */
const BACKEND_LETTERS = {
  hetzner: 'hz',
  libvirt: 'lv',
  ovh: 'ov',
} as const;

/**
 The characters a sentence, a bracket, a quote, a terminal escape or a no-break space
 can put directly after the region of a row a person quotes in prose.

 They are the seventeen the merge owner of lane G tried on 2026-12-08 in
 `probe-truncations-and-glued-suffixes.ts`, whose `probe-run-3.log` prints each of
 them after a place-only row. Every one of them is a character that cannot continue
 a region's name.
 */
const CHARACTERS_AFTER_A_QUOTED_REGION: readonly string[] = [
  '.',
  ',',
  ';',
  ':',
  ')',
  ']',
  '"',
  '\'',
  '`',
  '|',
  '*',
  '_',
  '\u001B',
  '\u00A0',
  '!',
  '?',
  '>',
];

/**
 Writes the metadata that records a libvirt guest's size, so `mvm list` prints the
 size clause that guest's record holds: the printer says nothing about a size it
 cannot read, and a record holding one of the two numbers makes the printer write
 that clause alone.

 @param label - the guest's label, which is the name of its folder

 @param sandbox - sandbox whose disposable home holds the machines' folders

 @param size - the numbers the record holds: both, the memory alone, the virtual
 CPUs alone, or neither for a guest whose record mvm never wrote

 @example
 ```ts
 await recordASize({ label: 'zz-lv-01', sandbox, size: 'both' });
 ```
 */
async function recordASize({
  label,
  sandbox,
  size,
}: {
  readonly label: string;
  readonly sandbox: Sandbox;
  readonly size: 'both' | 'memory' | 'none' | 'vcpus';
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
  if (size === 'none') return;
  await writeFile(
    join(
      folder,
      'meta.json',
    ),
    JSON.stringify({
      createdAt: '2026-12-08T00:00:00-05:00',
      defaultUser: 'stand-in',
      image: 'stand-in',
      ...((size === 'vcpus') ? {} : { memoryGiB: 8, }),
      osFamily: 'linux',
      shell: '/bin/sh',
      ...((size === 'memory') ? {} : { vcpus: 2, }),
    },),
  );
}

/**
 What one run of the built `mvm` wrote, refused when it ended nonzero.

 @param backend - the backend the run names, named in the refusal

 @param invocation - the words, environment and sandbox the run is given

 @returns what the command wrote to its standard output

 @throws Error when the run ended nonzero, naming the backend and its own error text

 @example
 ```ts
 const listing = await askedListing({ backend: 'ovh', invocation: { args: ['list'], env, sandbox } });
 ```
 */
async function askedListing({
  backend,
  invocation,
}: {
  readonly backend: keyof typeof BACKEND_LETTERS;
  readonly invocation: Parameters<typeof runCli>[0];
},): Promise<string> {
  /**
   The completed run.
   */
  const listed = await runCli(invocation,);
  if (listed.exitCode !== 0) {
    throw new Error(
      `the listing of the ${backend} backend ended ${String(listed.exitCode,)}: ${listed.stderr}`,
    );
  }
  return listed.stdout;
}

/**
 One backend's listing, asked of the built `mvm` with one made-up machine per state.

 The rows come from the printer itself, never from this file: the machines are
 handed to the package's own stand-ins, one for each state the case names, and the
 rows are what the built `mvm` wrote.

 @param backend - the backend the run names, which also picks the labels' letters

 @param states - the state words the case asks the printer for

 @param region - the region the provider says each machine stands in, and none for
 the region every other case answers

 @returns the machines the listing was asked for and what the command wrote

 @throws Error when the listing ended nonzero, naming the backend and its error text

 @example
 ```ts
 const { machines, listing } = await printedListing({ backend: 'ovh', states: OVHCLOUD_ROWS_CARRY });
 ```
 */
async function printedListing({
  backend,
  region,
  size = 'both',
  states,
}: {
  readonly backend: keyof typeof BACKEND_LETTERS;
  /**
   Region the provider says each of this listing's machines stands in, and none
   when the stand-in's own region is the one every other case answers.
   */
  readonly region?: string;
  readonly size?: 'both' | 'memory' | 'none' | 'vcpus';
  readonly states: readonly string[];
},): Promise<{ readonly listing: string; readonly machines: readonly MadeUpMachine[]; }> {
  /**
   The machines this listing is asked for, one for each state.
   */
  const machines = machinesFor({
    backendLetters: BACKEND_LETTERS[backend],
    states,
  },);
  if (backend === 'libvirt') {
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
        size,
      },);
    }
    return {
      listing: await askedListing({
        backend,
        invocation: {
          args: ['list',],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },
      },),
      machines,
    };
  }
  await using sandbox = await createSandbox({},);
  /**
   The world the cloud stand-in answers, holding this case's machines.
   */
  const state = await prepareCloud({
    machines: {
      instances: (backend === 'ovh')
        ? machines.map(function instance(one,) {
          return {
            id: `zz-instance-${one.label}`,
            name: `mvm-${one.label}`,
            ...((region === undefined) ? {} : { region, }),
            status: one.state.toUpperCase(),
          };
        },)
        : [],
      servers: (backend === 'hetzner')
        ? machines.map(function server(one,) {
          return {
            id: `zz-server-${one.label}`,
            name: `mvm-${one.label}`,
            status: one.state,
          };
        },)
        : [],
    },
    sandbox,
  },);
  return {
    listing: await askedListing({
      backend,
      invocation: {
        args: ['list',],
        backendWords: ['--backend', backend,],
        env: (backend === 'ovh') ? ovhEnv({ state, },) : hetznerEnv({ state, },),
        sandbox,
      },
    },),
    machines,
  };
}

/**
 Every cut of one printed row inside its size clause: the line ends after the
 parenthesis, after a number, after `, `, inside a unit, or after the memory's
 number, and never after the parenthesis that closes the clause.

 @param row - one line a printer printed, carrying a size clause

 @returns the row cut at each position inside the clause, and none when it carries none

 @example
 ```ts
 cutsOfASize('zz-lv-01                 running  (2 vCPUs, 8 GiB)'); // ['zz-lv-01 ... (', ...]
 ```
 */
function cutsOfASize(row: string,): readonly string[] {
  /**
   The cuts of this row.
   */
  const cuts: string[] = [];
  /**
   Offset of the parenthesis that opens the size clause, and -1 when none opens one.
   */
  const open = row.indexOf('(',);
  /**
   Offset of the parenthesis that closes the clause, and -1 when it is not closed.
   */
  const close = row.lastIndexOf(')',);
  if ((open === (-1)) || (close === (-1))) return cuts;
  for (let end = open + 1; end <= close; end += 1) cuts.push(row.slice(0, end,),);
  return cuts;
}

/**
 Every cut of one printed row inside its place clause: the line ends after `i`,
 after `in`, after `in `, or inside the region's name.

 @param row - one line a printer printed, carrying a place clause

 @returns the row cut at each position inside the clause, and none when it carries none

 @example
 ```ts
 cutsOfAPlace('zz-ov-01                 active  in bhs5'); // ['zz-ov-01 ...  i', ...]
 ```
 */
function cutsOfAPlace(row: string,): readonly string[] {
  /**
   The cuts of this row.
   */
  const cuts: string[] = [];
  /**
   Offset of the space before the word `in`, and -1 when the row carries no place.
   */
  const clause = row.lastIndexOf(' in ',);
  if (clause === (-1)) return cuts;
  for (let end = (clause + 2); end < row.length; end += 1) cuts.push(row.slice(0, end,),);
  return cuts;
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

    it({
      name: 'finds nothing for a size a person typed in words, which is no printer\'s shape',
      fn: async () => {
        // The hand-typed sizes the session ruled stay let through on 2026-12-08: a
        // size without its parenthesis, a singular `1 vCPU`, a space inside the
        // parenthesis and a thin space inside the size. None is a printer's shape, so
        // none is a listing's size. Every one of them is a line the rule on main
        // refuses, which is what makes each a case of the second net and not of
        // nothing. These are boundary inputs a person typed, not rows a printer
        // printed, which is why this file writes them out; the shapes are the ones
        // the merge owner of lane G wrote as rows 27 and 36 of one probe and 37, 40
        // and 44 of the other.
        for (const line of [
          'zz-lv-01 active 2 vCPUs, 8 GiB',
          'zz-ov-01                 active  (1 vCPU, 1 GiB)',
          'zz-ov-01                 active  ( 2 vCPUs, 8 GiB )',
          'zz-ov-01                 active  (2\u2009vCPUs, 8 GiB)',
        ]) {
          expect(isAListingLineAsMainReadsIt(line,),)
            .toBe(true,);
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
         The machines this case asks the listing for, one per state string virsh
         prints, each with a recorded size, and the rows the printer printed.
         */
        const { listing, machines, } = await printedListing({
          backend: 'libvirt',
          states: THE_STATES_VIRSH_PRINTS,
        },);
        expect(rowsThatBreakTheirPromise({
          listing,
          machines,
        },),).toEqual([],);
      },
      timeout: 120_000,
    },),

    it({
      name: 'is read as a listing for OVHcloud, whose printer writes the schema\'s statuses lowercased and the region the machine stands in',
      fn: async () => {
        /**
         The machines this case asks the listing for, one per status the schema
         gives an instance, but a deleted one which the backend drops before the
         printer ever sees it, and the rows the printer printed.
         */
        const { listing, machines, } = await printedListing({
          backend: 'ovh',
          states: OVHCLOUD_ROWS_CARRY.filter(function notDeleted(state,) {
            return state !== 'deleted';
          },),
        },);
        expect(rowsThatBreakTheirPromise({
          listing,
          machines,
        },),).toEqual([],);
      },
      timeout: 120_000,
    },),

    it({
      name: 'is read as a listing for Hetzner, whose printer writes the status the provider answered',
      fn: async () => {
        /**
         The machines this case asks the listing for, one per status Hetzner's own
         document lists for a server, and the rows the printer printed.
         */
        const { listing, machines, } = await printedListing({
          backend: 'hetzner',
          states: THE_STATUSES_HETZNER_ANSWERS,
        },);
        expect(rowsThatBreakTheirPromise({
          listing,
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
    it({
      name: 'is read as a listing when a sentence puts one character directly after the region of a place-only row',
      fn: async () => {
        // The shape (a) of the hold of 2026-12-08: an OVHcloud row whose flavor was
        // not resolved carries a place and no size, and a person quoting it in prose
        // ends it with a period, a bracket, a quote or another character that cannot
        // continue a region's name.
        /**
         The rows one machine per status printed, each with a place and no size.
         */
        const { listing, } = await printedListing({
          backend: 'ovh',
          states: OVHCLOUD_ROWS_CARRY.filter(function notDeleted(state,) {
            return state !== 'deleted';
          },),
        },);
        /**
         The printed rows.
         */
        const rows = rowsOf({ listing, },);
        // The control must ask about the row shape it is for: a size clause would make
        // the character after it the identifier clause's business, not the region's.
        expect(rows.filter(function hasASize(row,) {
          return row.includes('(',);
        },),).toEqual([],);
        expect(rows.filter(function hasAPlace(row,) {
          return !row.includes('  in ',);
        },),).toEqual([],);
        /**
         Every row with each of the characters gluded directly after its region.
         */
        const notRead: string[] = [];
        for (const row of rows) {
          for (const character of CHARACTERS_AFTER_A_QUOTED_REGION) {
            if (isAListingLine(`${row}${character}`,)) continue;
            notRead.push(`the row ${JSON.stringify(row,)} followed by ${JSON.stringify(character,)}`);
          }
        }
        expect(notRead,).toEqual([],);
      },
      timeout: 120_000,
    },),

    it({
      name: 'is read as a listing when a terminal or a log cuts a row inside its size clause or its place clause',
      fn: async () => {
        // The shape (b) of the hold of 2026-12-08: `cut -c1-N` or a log's truncation
        // leaves a row ending inside a clause, and the row still carries its label.
        /**
         Every row the three printers wrote, with the clause each one carries.
         */
        const sheets: { readonly cuts: (row: string) => readonly string[]; readonly rows: readonly string[]; }[] = [];
        for (const asked of [
          { backend: 'libvirt', cuts: cutsOfASize, states: THE_STATES_VIRSH_PRINTS, },
          { backend: 'ovh', cuts: cutsOfAPlace, states: OVHCLOUD_ROWS_CARRY.filter(function notDeleted(state,) {
            return state !== 'deleted';
          },), },
          { backend: 'hetzner', cuts: cutsOfASize, states: THE_STATUSES_HETZNER_ANSWERS, },
        ] as const) {
          // oxlint-disable-next-line no-await-in-loop -- one listing per backend, and each waits for its own printer
          const { listing, } = await printedListing({ backend: asked.backend, states: asked.states, },);
          sheets.push({ cuts: asked.cuts, rows: rowsOf({ listing, },), },);
        }
        /**
         The cuts no rule reads as a listing.
         */
        const notRead: string[] = [];
        for (const sheet of sheets) {
          expect(sheet.rows.length,).toBeGreaterThan(0,);
          for (const row of sheet.rows) {
            for (const cut of sheet.cuts(row,)) {
              if (isAListingLine(cut,)) continue;
              notRead.push(`the cut ${JSON.stringify(cut,)} of ${JSON.stringify(row,)}`);
            }
          }
        }
        expect(notRead,).toEqual([],);
      },
      timeout: 120_000,
    },),
  ],
},);

//endregion The rows each backend's printer prints

/**
 The words the matcher on `main` knew and no printer writes, which are the states of
 the first of the round's two kinds.

 The list is `branch-scan-kept-listings-on-main.ts`'s, asked of the three producers'
 tables here rather than typed: what a printer writes is in the tables, and the rest
 is a word of the kind this round names.
 */
const MAIN_ONLY_STATE_WORDS: readonly string[] = THE_WORDS_THE_MATCHER_ON_MAIN_KNOWS
  .filter(function noPrinterWrites(word,) {
    return (!LIBVIRT_LISTING_STATES.includes(word,))
      && (!OVHCLOUD_LISTING_STATES.includes(word,))
      && (!HETZNER_LISTING_STATES.includes(word,));
  },);

//region The shapes a shortened or a joined row has

/**
 The fourteen suffixes a terminal, a log or a person leaves after a row it cut
 short, each named as the merge owner of lane G named it on 2026-12-08.

 They are the suffixes that owner glued after every cut of every printer row in
 `probe-cuts-with-a-suffix.ts`, whose log stands beside this round's report.
 */
const SUFFIXES_AFTER_A_CUT: readonly (readonly [string, string,])[] = [
  ['a carriage return', '\r',],
  ['one space', ' ',],
  ['trailing spaces', '   ',],
  ['three dots', '...',],
  ['an ellipsis', '…',],
  ['a period', '.',],
  ['a comma', ',',],
  ['a double quote', '"',],
  ['a backtick', '`',],
  ['a closing bracket', ']',],
  ['a closing parenthesis', ')',],
  ['a pipe', '|',],
  ['an escape', '\u001B',],
  ['a no-break space', '\u00A0',],
];

/**
 The sixteen characters a copy, an echo or a rendered page can leave where the
 printer wrote its two spaces before a size or a place clause, each named as the
 merge owner of lane G named it on 2026-12-08.

 They are the sixteen that owner put before a printer's size clause in
 `probe-what-stands-before-the-clause.ts`: eight a reader calls whitespace, and
 eight that are no whitespace at all. One space, two spaces, a tab and a carriage
 return are the four separations this rule reads, so they are outside this list: a
 row behind any of them was refused before this run.
 */
const CHARACTERS_BEFORE_A_CLAUSE: readonly (readonly [string, string,])[] = [
  ['a no-break space', '\u00A0',],
  ['a thin space', '\u2009',],
  ['an en space', '\u2002',],
  ['an ideographic space', '\u3000',],
  ['a vertical tab', '\u000B',],
  ['a form feed', '\u000C',],
  ['two no-break spaces', '\u00A0\u00A0',],
  ['a space and a no-break space', ' \u00A0',],
  ['nothing', '',],
  ['a zero-width space', '\u200B',],
  ['a pipe', '|',],
  ['a comma', ',',],
  ['a colon', ':',],
  ['an opening bracket', '[',],
  ['a backtick', '`',],
  ['an escape sequence', '\u001B[0m',],
];

/**
 One printer row with its size clause behind another character: the run of spaces
 the printer wrote before the clause is replaced by what a copy, an echo or a
 rendered page left there.

 @param row - one line a printer printed

 @param before - what stands where the printer wrote its two spaces

 @returns the row with that character there, and the row itself when it carries no
 size clause

 @example
 ```ts
 withTheSizeClauseBehind({ before: '\u00A0', row: 'zz-lv-01                 running  (2 vCPUs, 8 GiB)' });
 ```
 */
function withTheSizeClauseBehind({
  before,
  row,
}: {
  readonly before: string;
  readonly row: string;
},): string {
  /**
   Offset of the parenthesis that opens the size clause, and -1 when the row
   carries none.
   */
  const open = row.indexOf('(',);
  if (open === (-1)) return row;
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function withTheRunReplaced(): string {
    /**
     Offset of the first space of the run the printer wrote before the clause.
     */
    let start = open;
    while ((start > 0) && (row.charAt(start - 1,) === ' ')) start -= 1;
    return `${row.slice(0, start,)}${before}${row.slice(open,)}`;
  })();
}

/**
 Every cut of one place-only row's place clause, after the row's separators are
 collapsed to one space: the line ends right after `in `, or at one of the hyphens
 inside the region's name, which is where a terminal's wrap or a `cut` leaves a row.

 The cut right after `in ` is a row's own end, and so is one at a hyphen of its
 region: a whole name is no cut, whatever the region's name holds.

 @param row - one line a printer printed

 @returns the cuts, and none when the row carries no place clause

 @example
 ```ts
 cutsOfACollapsedPlace({ row: 'zz-ov-01                 active  in EU-WEST-PAR' });
 // ['zz-ov-01 active in ', 'zz-ov-01 active in EU-', 'zz-ov-01 active in EU-WEST-']
 ```
 */
function cutsOfACollapsedPlace({ row, }: { readonly row: string; },): readonly string[] {
  /**
   The row with the printer's runs of spaces collapsed to one.
   */
  const collapsed = collapsedToOneSpace(row,);
  /**
   Offset of the space before the word `in`, and -1 when the row carries no place.
   */
  const clause = collapsed.lastIndexOf(' in ',);
  if (clause === (-1)) return [];
  /**
   Offset the region's name begins at.
   */
  const regionStart = clause + ' in '.length;
  /**
   The cuts of this row: the row's end right after `in `, and its end at each
   hyphen of the region.
   */
  const cuts: string[] = [collapsed.slice(0, regionStart,),];
  for (let at = regionStart; at < collapsed.length; at += 1) {
    if (collapsed.charAt(at,) !== '-') continue;
    cuts.push(collapsed.slice(0, at + 1,),);
  }
  return cuts;
}

/**
 The letters of a text, in their own order: what a person retyping a lowercased
 listing leaves of a region's name when it holds no digit and no hyphen.

 @param text - the text whose letters are read

 @returns the letters, lowercased

 @example
 ```ts
 lettersOf('BHS5'); // 'bhs'
 ```
 */
function lettersOf(text: string,): string {
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function readLetters(): string {
    /**
     The letters found so far, lowercased.
     */
    let letters = '';
    for (const character of text) {
      if ((!isALowercaseLetter(character,)) && (!isAnUppercaseLetter(character,))) continue;
      letters += character.toLowerCase();
    }
    return letters;
  })();
}

/**
 Whether a character is a lowercase ASCII letter.

 @param character - one character of a text

 @returns whether it is `a` to `z`

 @example
 ```ts
 isALowercaseLetter('a'); // true
 ```
 */
function isALowercaseLetter(character: string,): boolean {
  return (character >= 'a') && (character <= 'z');
}

/**
 Whether a character is an uppercase ASCII letter.

 @param character - one character of a text

 @returns whether it is `A` to `Z`

 @example
 ```ts
 isAnUppercaseLetter('A'); // true
 ```
 */
function isAnUppercaseLetter(character: string,): boolean {
  return (character >= 'A') && (character <= 'Z');
}

/**
 One text with every run of spaces and tabs collapsed to a single space, which is
 what an echo of a listing, `tr -s` or a copy out of a rendered page leaves of the
 printer's own separators.

 @param text - the text to collapse

 @returns the text, one space wherever a run of spaces or tabs stood

 @example
 ```ts
 collapsedToOneSpace('zz-ov-01   active  (2 vCPUs, 8 GiB)'); // 'zz-ov-01 active (2 vCPUs, 8 GiB)'
 ```
 */
function collapsedToOneSpace(text: string,): string {
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function collapse(): string {
    /**
     The text written so far.
     */
    let collapsed = '';
    /**
     Whether the character under the cursor closes a run of spaces or tabs.
     */
    let afterARun = false;
    for (const character of text) {
      /**
       Whether this character separates two parts of a row.
       */
      const separates = (character === ' ') || (character === '\t');
      if (separates) {
        if (!afterARun) collapsed += ' ';
        afterARun = true;
        continue;
      }
      collapsed += character;
      afterARun = false;
    }
    return collapsed;
  })();
}

/**
 One text with every run of two or more spaces turned into a single tab, which is a
 listing a person or a tool re-separated where the printer wrote its wide
 separators. A single space stays a space, because the printer writes one between a
 number and its unit.

 @param text - the text to collapse

 @returns the text, one tab wherever a run of two or more spaces stood

 @example
 ```ts
 collapsedToOneTab('zz-ov-01   active  (2 vCPUs, 8 GiB)'); // 'zz-ov-01\tactive\t(2 vCPUs, 8 GiB)'
 ```
 */
function collapsedToOneTab(text: string,): string {
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function collapse(): string {
    /**
     The text written so far.
     */
    let collapsed = '';
    /**
     How many spaces the run under the cursor holds, and 0 when none is running.
     */
    let spacesInTheRun = 0;
    for (const character of text) {
      if (character === ' ') {
        spacesInTheRun += 1;
        continue;
      }
      if (spacesInTheRun === 1) collapsed += ' ';
      else if (spacesInTheRun > 1) collapsed += '\t';
      spacesInTheRun = 0;
      collapsed += character;
    }
    if (spacesInTheRun === 1) collapsed += ' ';
    else if (spacesInTheRun > 1) collapsed += '\t';
    return collapsed;
  })();
}

/**
 The separators a line puts between two rows or between a row and a sentence: what a
 copy leaves, what the printer writes, one more space, and a tab.

 @example
 ```ts
 SEPARATORS_IN_A_JOINED_LINE[0]; // ' '
 ```
 */
const SEPARATORS_IN_A_JOINED_LINE: readonly string[] = [' ', '  ', '   ', '\t',];

/**
 The lines one shape generated, and what each rule answers for them.

 @example
 ```ts
 const shape: GeneratedLines = { family: 'printer row', lines: [] };
 ```
 */
type GeneratedLines = {
  readonly family: string;
  readonly lines: readonly string[];
  /**
   Which of the round's shapes this family is: rows a printer wrote, which none of
   may pass either rule's difference; a row whose state word no printer writes; or
   prose after a state word, which is the false positive the round mends.
   */
  readonly kind: 'a printer shape' | 'a state no printer writes' | 'prose after a state';
};

/**
 What one shape's lines say about the two rules.

 @example
 ```ts
 const answered: AnswersForOneShape = { family: 'printer row', generated: 49, mainRefuses: 40, mine: 49, passed: [] };
 ```
 */
type AnswersForOneShape = {
  readonly family: string;
  readonly generated: number;
  readonly kind: GeneratedLines['kind'];
  readonly mainRefuses: number;
  readonly mine: number;
  readonly passed: readonly string[];
};

/**
 What the two rules answer for the lines of one shape: how many the rule on `main`
 refuses, how many this package's rule refuses, and every line the first refuses
 and the second passes.

 The property this round makes true is `passed` empty for every shape a printer
 wrote, and a shape whose `mainRefuses` is 0 is no test of it at all.

 @param shape - the shape's family and its generated lines

 @returns the counts and the lines that pass

 @example
 ```ts
 const answers = answersFor({ family: 'printer row', lines });
 ```
 */
function answersFor({
  family,
  kind,
  lines,
}: GeneratedLines,): AnswersForOneShape {
  /* The IIFE keeps the counters out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function readAnswers(): AnswersForOneShape {
    /**
     The lines this rule lets through that the rule on `main` refuses.
     */
    const passed: string[] = [];
    /**
     How many lines the rule on `main` refuses.
     */
    let mainRefuses = 0;
    /**
     How many lines this rule refuses.
     */
    let mine = 0;
    for (const line of lines) {
      if (isAListingLineAsMainReadsIt(line,)) mainRefuses += 1;
      if (isAListingLine(line,)) mine += 1;
      if ((isAListingLineAsMainReadsIt(line,)) && (!isAListingLine(line,))) passed.push(line,);
    }
    return {
      family,
      generated: lines.length,
      kind,
      mainRefuses,
      mine,
      passed,
    };
  })();
}

/**
 How many characters of a line its label takes, or 0 when the line does not open with
 one: two lowercase letters, a hyphen and a body of lowercase letters, digits and
 hyphens, which is the shape the wrapper's own tool demands of a machine's name.

 @param line - one line of the branch's text

 @returns the label's length, and 0 when none opens the line

 @example
 ```ts
 labelLengthOf({ line: 'zz-ov-01  active' }); // 8
 labelLengthOf({ line: 'the log came from zz-ov-01' }); // 0
 ```
 */
function labelLengthOf({ line, }: { readonly line: string; },): number {
  for (let offset = 0; offset < 2; offset += 1) {
    if (!isALowercaseLetter(line.charAt(offset,),)) return 0;
  }
  if (line.charAt(2,) !== '-') return 0;
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function readBody(): number {
    /**
     Read cursor over the label's body.
     */
    let index = 3;
    while (index < line.length) {
      /**
       One character of the body.
       */
      const character = line.charAt(index,);
      /**
       Whether it may stand in a label's body.
       */
      const inTheBody = isALowercaseLetter(character,)
        || ((character >= '0') && (character <= '9'))
        || (character === '-');
      if (!inTheBody) break;
      index += 1;
    }
    return (index === 3) ? 0 : index;
  })();
}

/**
 The state word a text opens with, as this file's own tables spell one, or empty
 text when none of them opens it.

 The tables are this file's copies of the three producers' words, so a line whose
 state this finds is a line a printer could have written, and a line it finds none
 for carries a word no printer writes.

 @param text - what stands after a label, from its first non-space character

 @returns the longest state that opens the text, and empty text when none does

 @example
 ```ts
 aPrinterStateAtStart('shut off  (2 vCPUs)'); // 'shut off'
 aPrinterStateAtStart('shut  (2 vCPUs)');     // ''
 ```
 */
function aPrinterStateAtStart(text: string,): string {
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function longest(): string {
    /**
     The longest state that opens the text, and empty text when none does.
     */
    let found = '';
    for (const state of [
      ...LIBVIRT_LISTING_STATES,
      ...OVHCLOUD_LISTING_STATES,
      ...HETZNER_LISTING_STATES,
    ]) {
      if (!text.startsWith(state,)) continue;
      /**
       The character after the state, which must be none or a separation.
       */
      const after = text.charAt(state.length,);
      if ((after !== '') && (after !== ' ') && (after !== '\t') && (after !== '\r')) continue;
      if (state.length > found.length) found = state;
    }
    return found;
  })();
}

/**
 The kind this file's own tables give one line, worked out from the line alone: a
 state word no table holds is the round's first kind, and a printer's word with
 prose after it is the second.

 @param line - one line the rule on `main` refuses and this rule passes

 @returns which of the round's two kinds the line is

 @example
 ```ts
 theKindOf({ line: 'zz-ov-01                 in the plan' }); // 'a state no printer writes'
 ```
 */
function theKindOf({ line, }: { readonly line: string; },): GeneratedLines['kind'] {
  /**
   The line's text from its label's end.
   */
  const afterLabel = line.slice(labelLengthOf({ line, },),)
    .trimStart();
  return (aPrinterStateAtStart(afterLabel,) === '')
    ? 'a state no printer writes'
    : 'prose after a state';
}

/**
 One line for every promise a shape broke, or none when it kept them all.

 The promise of a printer shape is the round's property: of its lines, none the rule
 on `main` refuses passes this rule, and every one of them is refused. The promise
 of a shape of one of the round's two kinds is that every line the rule on `main`
 refuses there passes this rule, and that each such line is of the kind the shape
 says, which is what keeps the two kinds the only ways through.

 @param answers - the two rules' answers for one shape

 @param everyLineIsARow - whether this shape's lines are all printer rows, which
 every one of them must be refused

 @returns one line for each promise broken, naming the shape and its count

 @example
 ```ts
 const broken = promisesBrokenBy({ ...answers, everyLineIsARow: true });
 ```
 */
function promisesBrokenBy({
  everyLineIsARow,
  ...answers
}: AnswersForOneShape & { readonly everyLineIsARow: boolean; },): readonly string[] {
  /**
   What this shape broke, each promise named.
   */
  const broken: string[] = [];
  if (answers.mainRefuses === 0) {
    broken.push(`the ${answers.family} shape: no line of its ${String(answers.generated,)} is refused by the rule on main, so it tests nothing`);
  }
  if (answers.kind === 'a printer shape') {
    if (answers.passed.length > 0) {
      broken.push(
        `the ${answers.family} shape: ${String(answers.passed.length,)} of the ${String(answers.mainRefuses,)} lines the rule on main refuses pass this rule, e.g. ${
          answers.passed.slice(0, 2,)
            .map(function quoted(line,) {
              return JSON.stringify(line,);
            },)
            .join(' and ',)
        }`,
      );
    }
    if (everyLineIsARow && (answers.mine !== answers.generated)) {
      broken.push(`the ${answers.family} shape: this rule refuses ${String(answers.mine,)} of its ${String(answers.generated,)} printer rows`);
    }
    return broken;
  }
  // A shape of one of the round's two kinds: every line the rule on main refuses
  // there must pass this rule, and must be of the kind the shape says.
  if (answers.passed.length !== answers.mainRefuses) {
    broken.push(`the ${answers.family} shape: this rule refuses ${String(answers.mainRefuses - answers.passed.length,)} of the ${String(answers.mainRefuses,)} lines the rule on main refuses here, and every one of them is meant to pass`);
  }
  /**
   The passing lines whose own kind is not the one this shape is meant to exercise.
   */
  const ofTheOtherKind = answers.passed.filter(function ofAnotherKind(one,) {
    return theKindOf({ line: one, },) !== answers.kind;
  },);
  if (ofTheOtherKind.length > 0) {
    broken.push(
      `the ${answers.family} shape: ${String(ofTheOtherKind.length,)} of its lines are of the other kind, e.g. ${
        ofTheOtherKind.slice(0, 2,)
          .map(function quoted(line,) {
            return JSON.stringify(line,);
          },)
          .join(' and ',)
      }`,
    );
  }
  return broken;
}

//endregion The shapes a shortened or a joined row has

//region The property: no line the rule on main refuses passes this rule

await describe({
  name: 'no line the rule on main refuses passes this rule',
  children: [
    it({
      name: 'refuses every printer row, every cut with and without a suffix, every pair of rows joined, and every place a lowercased listing leaves, that the rule on main refuses',
      fn: async () => {
        // The rows and the state words are generated from the printers and from the
        // tables their producers spell; nothing here is a typed row. The rule on main
        // stands beside these as the thing compared with, in
        // `branch-scan-kept-listings-on-main.ts`.
        /**
         The rows the libvirt printer writes, one per state virsh prints.
         */
        const sizedRows = await printedListing({
          backend: 'libvirt',
          states: THE_STATES_VIRSH_PRINTS,
        },);
        /**
         The row of a record holding the memory alone, and the row of a record
         holding the virtual CPUs alone, which the printer writes as one number.
         */
        const memoryOnlyRow = await printedListing({
          backend: 'libvirt',
          size: 'memory',
          states: [THE_STATES_VIRSH_PRINTS[1] ?? '',],
        },);
        /**
         The row a guest whose record mvm never wrote prints, with no clause at all.
         */
        const vcpusOnlyRow = await printedListing({
          backend: 'libvirt',
          size: 'vcpus',
          states: [THE_STATES_VIRSH_PRINTS[2] ?? '',],
        },);
        /**
         The rows of guests with no recorded size: the shape with neither a size nor
         a place, which a reflowed paragraph joins to another row.
         */
        const bareRows = await printedListing({
          backend: 'libvirt',
          size: 'none',
          states: THE_STATES_VIRSH_PRINTS,
        },);
        /**
         The place-only rows of the OVHcloud printer, one per status the schema gives
         an instance but a deleted one.
         */
        const placeRows = await printedListing({
          backend: 'ovh',
          states: OVHCLOUD_ROWS_CARRY.filter(function notDeleted(state,) {
            return state !== 'deleted';
          },),
        },);
        /**
         The size-only rows of the Hetzner printer, one per status its document lists.
         */
        const hetznerRows = await printedListing({
          backend: 'hetzner',
          states: THE_STATUSES_HETZNER_ANSWERS,
        },);
        /**
         Every row a printer wrote that carries a size or a place: the rows this
         round is about, which every one of must be refused.
         */
        const rowsWithAClause = [
          ...rowsOf({ listing: sizedRows.listing, },),
          ...rowsOf({ listing: memoryOnlyRow.listing, },),
          ...rowsOf({ listing: vcpusOnlyRow.listing, },),
          ...rowsOf({ listing: placeRows.listing, },),
          ...rowsOf({ listing: hetznerRows.listing, },),
        ];
        /**
         The rows with neither a size nor a place: a shape this round leaves alone,
         which every pair of rows below joins to another row.
         */
        const withoutAClause = rowsOf({ listing: bareRows.listing, },);
        /**
         Every row a printer wrote, with and without a clause.
         */
        const rows = [...rowsWithAClause, ...withoutAClause,];
        /**
         Every cut of every row, from the character after the label to the one before
         the row's last.
         */
        const cuts: string[] = [];
        for (const row of rows) {
          for (let end = 1; end < row.length; end += 1) cuts.push(row.slice(0, end,),);
        }
        /**
         Every pair of a row and a row without a clause, in both orders, joined by
         the one space a reflowed paragraph leaves and by the two a copy leaves.
         */
        const pairs: string[] = [];
        for (const row of rows) {
          for (const bare of withoutAClause) {
            for (const separator of [' ', '  ',]) {
              pairs.push(`${bare}${separator}${row}`, `${row}${separator}${bare}`,);
            }
          }
        }
        /**
         Every place-only row, its region lowercased and its region's letters alone,
         each followed by nothing, a period and a word.
         */
        const lowercased: string[] = [];
        for (const row of rowsOf({ listing: placeRows.listing, },)) {
          /**
           Offset of the space before the region the printer wrote.
           */
          const beforeRegion = row.lastIndexOf(' ',);
          if (beforeRegion === (-1)) continue;
          /**
           The row up to and including that space.
           */
          const head = row.slice(0, beforeRegion + 1,);
          /**
           The region the printer wrote, and its letters as a person retyping a
           lowercased listing leaves them.
           */
          const region = row.slice(beforeRegion + 1,);
          const letters = lettersOf(region,);
          for (const tail of ['', '.', ' only',]) {
            lowercased.push(`${head}${region.toLowerCase()}${tail}`, `${head}${letters}${tail}`,);
          }
        }
        /**
         The place-only rows and the size-and-place rows a printer wrote, which are
         the rows a row with no clause is joined to below.
         */
        const rowsWithAPlace = rowsOf({ listing: placeRows.listing, },);
        /**
         One row of each shape the printer writes, which the two kinds below take
         their states from: a size alone, a place alone, and a size with a place.
         */
        const aRowOfEachClause = [
          rowsOf({ listing: sizedRows.listing, },)[1] ?? '',
          rowsWithAPlace[1] ?? '',
          rowsWithAPlace[2] ?? '',
        ];
        /**
         A row with no clause, its own state kept, followed on the same line by a
         sentence behind one space: prose, which this rule still lets through.
         */
        const proseAfterAState: string[] = [];
        for (const row of aRowOfEachClause) {
          /**
           The row's state word, read from its own text.
           */
          const state = aPrinterStateAtStart(row.slice(labelLengthOf({ line: row, },),)
            .trimStart(),);
          if (state === '') continue;
          /**
           The row up to the end of its state word, which is the label, the printer's
           padding and the state.
           */
          const upToTheState = row.slice(
            0,
            row.indexOf(state,) + state.length,
          );
          for (const words of [
            'in the root of the tree',
            'in the plan and its notes',
            'in the log of the round',
            'and it took 2 vCPUs, 8 GiB',
          ]) {
            proseAfterAState.push(`${upToTheState} ${words}`,);
          }
        }
        /**
         A label and one of the words main knows and no printer writes, behind one
         space and followed by a sentence: the line this rule lets through when it
         holds no size clause and no place clause at all. The label is unpadded here,
         because the printer's own padding would stand as the two spaces a lowercase
         word needs to be read as a region.
         */
        const statesNoPrinterWrites: string[] = [];
        for (const state of MAIN_ONLY_STATE_WORDS) {
          for (const words of ['in the plan', 'in the root of the tree', 'and it stopped',]) {
            statesNoPrinterWrites.push(`zz-ov-01 ${state} ${words}`,);
          }
        }
        /**
         Every row a printer wrote, its separators collapsed to one space and to one
         tab: what an echo, `tr -s` or a copy out of a rendered page leaves.
         */
        const collapsedRows = rowsWithAClause.map(function toOneSpace(row,) {
          return collapsedToOneSpace(row,);
        },);
        /**
         The same rows, their separators turned into tabs.
         */
        const tabbedRows = rowsWithAClause.map(function toOneTab(row,) {
          return collapsedToOneTab(row,);
        },);
        /**
         Every row, before and behind a row with no clause and behind a sentence,
         with each separator: the shape a reflowed paragraph or a copy leaves, and the
         shape that was let through until this run.
         */
        const joinedRows: string[] = [];
        for (const first of [
          ...withoutAClause,
          ...withoutAClause.map(function withASentence(bare,) {
            return `${bare} as the log says and then`;
          },),
        ]) {
          for (const row of rowsWithAClause) {
            for (const separator of SEPARATORS_IN_A_JOINED_LINE) {
              joinedRows.push(`${first}${separator}${row}`, `${first}${separator}${collapsedToOneSpace(row,)}`,);
            }
          }
        }
        /**
         A printer-exact row and a collapsed row after a label and one of the words
         main knows and no printer writes, with each separator.
         */
        const afterAWordNoPrinterWrites: string[] = [];
        for (const word of MAIN_ONLY_STATE_WORDS) {
          for (const row of rowsWithAClause) {
            for (const separator of SEPARATORS_IN_A_JOINED_LINE) {
              afterAWordNoPrinterWrites.push(
                `${'zz-ov-01'.padEnd(24,)} ${word}${separator}${row}`,
                `${'zz-ov-01'.padEnd(24,)} ${word}${separator}${collapsedToOneSpace(row,)}`,
              );
            }
          }
        }
        /**
         The place-only rows of a printer whose region holds hyphens, which is the
         region shape the place clause's own cuts are read at: one row, because a cut
         is the shape here and the state word is not.
         */
        const hyphenatedPlaceRows = await printedListing({
          backend: 'ovh',
          region: 'EU-WEST-PAR',
          states: [OVHCLOUD_ROWS_CARRY[0] ?? '',],
        },);
        /**
         The rows a printer wrote that carry a size clause, which are the rows a
         character can stand before.
         */
        const rowsWithASizeClause = rowsWithAClause.filter(function carriesASize(row,) {
          return row.includes('(',);
        },);
        /**
         Every size-carrying row with each of the sixteen characters standing where
         the printer wrote its two spaces, after a bare row and after a label and a
         word no printer writes: the shape this run closes.
         */
        const sizeClauseBehindACharacter: GeneratedLines[] = [];
        for (const [name, before,] of CHARACTERS_BEFORE_A_CLAUSE) {
          /**
           Every size-carrying row with that character where the printer wrote its
           two spaces.
           */
          const behind = rowsWithASizeClause.map(function withTheCharacter(row,) {
            return withTheSizeClauseBehind({ before, row, },);
          },);
          sizeClauseBehindACharacter.push(
            {
              family: `a size clause behind ${name}, after a bare row`,
              kind: 'a printer shape',
              lines: withoutAClause.flatMap(function afterABareRow(bare,) {
                return behind.map(function joined(row,) {
                  return `${bare} ${row}`;
                },);
              },),
            },
            {
              family: `a size clause behind ${name}, after a word no printer writes`,
              kind: 'a printer shape',
              lines: MAIN_ONLY_STATE_WORDS.flatMap(function afterAWord(word,) {
                return behind.map(function joined(row,) {
                  return `${'zz-ov-01'.padEnd(24,)} ${word} ${row}`;
                },);
              },),
            },
          );
        }
        /**
         Every collapsed place-only row cut inside its place clause, alone and behind
         a bare row: the shape of a wrapped or a `cut` row, which main's matcher reads
         and this rule's second net read only behind the printer's two spaces.
         */
        const aPlaceClauseCut: string[] = [];
        const aPlaceClauseCutAlone: string[] = [];
        for (const row of [
          ...rowsWithAPlace,
          ...rowsOf({ listing: hyphenatedPlaceRows.listing, },),
        ]) {
          for (const cut of cutsOfACollapsedPlace({ row, },)) {
            aPlaceClauseCutAlone.push(cut,);
            for (const bare of withoutAClause) aPlaceClauseCut.push(`${bare} ${cut}`,);
          }
        }
        /**
         The generated lines, one shape at a time.
         */
        const shapes: readonly GeneratedLines[] = [
          { family: 'printer row', kind: 'a printer shape', lines: rowsWithAClause, },
          { family: 'cut that ends the line', kind: 'a printer shape', lines: cuts, },
          ...SUFFIXES_AFTER_A_CUT.map(function withTheSuffix([name, suffix,],) {
            return {
              family: `cut followed by ${name}`,
              kind: 'a printer shape',
              lines: cuts.map(function withSuffix(cut,) {
                return `${cut}${suffix}`;
              },),
            } satisfies GeneratedLines;
          },),
          { family: 'a row joined to a row with no clause', kind: 'a printer shape', lines: pairs, },
          { family: 'a place-only row whose region is lower case', kind: 'a printer shape', lines: lowercased, },
          { family: 'a row whose separators are one space', kind: 'a printer shape', lines: collapsedRows, },
          { family: 'a row whose separators are one tab', kind: 'a printer shape', lines: tabbedRows, },
          { family: 'a row joined behind any separator', kind: 'a printer shape', lines: joinedRows, },
          { family: 'a row after a word no printer writes', kind: 'a printer shape', lines: afterAWordNoPrinterWrites, },
          ...sizeClauseBehindACharacter,
          { family: 'a collapsed place-only row cut inside its clause', kind: 'a printer shape', lines: aPlaceClauseCutAlone, },
          { family: 'a collapsed place-only row cut inside its clause, behind a bare row', kind: 'a printer shape', lines: aPlaceClauseCut, },
          { family: 'a printer state and prose after it', kind: 'prose after a state', lines: proseAfterAState, },
          { family: 'a word no printer writes and prose after it', kind: 'a state no printer writes', lines: statesNoPrinterWrites, },
        ];
        /**
         What the two rules answer for every shape.
         */
        const answers = shapes.map(answersFor,);
        /**
         Every promise a shape broke, each naming the shape and its count.
         */
        const broken = answers.flatMap(function promises(one,) {
          return promisesBrokenBy({ ...one, everyLineIsARow: one.family === 'printer row', },);
        },);
        expect(broken,).toEqual([],);
      },
      timeout: 300_000,
    },),
  ],
},);

//endregion The property: no line the rule on main refuses passes this rule

//region The words each producer's own file spells

/**
 The repository's root, which the files a producer's words are read from stand under.
 */
const REPOSITORY_ROOT = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 One file of the repository, read as text.

 @param relativePath - the file's path from the repository's root

 @returns the file's text

 @example
 ```ts
 const page = await repositoryText('doc/troubleshooting/libvirt-undefine-leaves-an-active-domain-running.md');
 ```
 */
async function repositoryText(relativePath: string,): Promise<string> {
  return await readFile(
    join(
      REPOSITORY_ROOT,
      relativePath,
    ),
    'utf8',
  );
}

/**
 Every run of characters one quote character holds, in the order they stand.

 @param quote - the quote character, one character long

 @param text - the text the runs are read from

 @returns the runs, without their quotes

 @example
 ```ts
 quotedRuns({ quote: "'", text: "| 'ACTIVE' | 'BUILD'" }); // ['ACTIVE', 'BUILD']
 ```
 */
function quotedRuns({
  quote,
  text,
}: {
  readonly quote: string;
  readonly text: string;
},): readonly string[] {
  /* The IIFE keeps the read cursor out of this function's own scope: a `let` at a
     function's root is what `no-function-root-let` refuses. */
  return (function readRuns(): readonly string[] {
    /**
     The runs found so far, in the order they stand.
     */
    const runs: string[] = [];
    /**
     Read cursor over the text, and -1 once no run follows.
     */
    let at = 0;
    while (at !== (-1)) {
      /**
       Offset of the run's opening quote, and -1 when no run follows.
       */
      const open = text.indexOf(quote, at,);
      if (open === (-1)) return runs;
      /**
       Offset of the run's closing quote, and -1 when the text ends inside a run.
       */
      const close = text.indexOf(quote, open + 1,);
      if (close === (-1)) return runs;
      runs.push(text.slice(open + 1, close,),);
      at = close + 1;
    }
    return runs;
  })();
}

/**
 The state strings the page that quotes libvirt's own enum lists, in the enum's own
 order.

 `tools/virsh-domain-monitor.c:129-140` is the enum, and this repository quotes it
 whole; the page is the file that spells the eight strings for a reader here.

 @param page - the page's text

 @returns the strings the quoted `virshDomainState` block holds

 @example
 ```ts
 const states = virshStatesInTheQuotedEnum({ page });
 ```
 */
function virshStatesInTheQuotedEnum({ page, }: { readonly page: string; },): readonly string[] {
  /**
   Offset of the block's first line, and -1 when the page holds no such block.
   */
  const start = page.indexOf('VIR_ENUM_IMPL(virshDomainState,',);
  if (start === (-1)) return [];
  /**
   Offset of the block's closing line, and -1 when it is not closed.
   */
  const end = page.indexOf(');', start,);
  if (end === (-1)) return [];
  return quotedRuns({
    quote: '"',
    text: page.slice(start, end,),
  },);
}

/**
 The statuses OVHcloud's schema gives an instance, as the type that copies the
 schema's enum spells them.

 @param types - the backend's `types.ts`

 @returns the union's own strings, in the union's order

 @example
 ```ts
 const statuses = instanceStatusesInTheUnion({ types });
 ```
 */
function instanceStatusesInTheUnion({ types, }: { readonly types: string; },): readonly string[] {
  /**
   Offset of the union's declaration, and -1 when the file holds none.
   */
  const start = types.indexOf('export type OvhInstanceState',);
  if (start === (-1)) return [];
  /**
   Offset of the union's closing semicolon, and -1 when it is not closed.
   */
  const end = types.indexOf(';', start,);
  if (end === (-1)) return [];
  return quotedRuns({
    quote: '\'',
    text: types.slice(start, end,),
  },);
}

//endregion The words each producer's own file spells

//region The rule's state tables

await describe({
  name: 'the rule\'s state tables',
  children: [
    it({
      name: 'hold every word each producer\'s own file spells, so a producer that gains a state turns this red',
      fn: async () => {
        // The tables are typed by hand in `listing-states.ts`, so nothing used to turn
        // red when a producer gained a state. This control reads the repository's own
        // spelling of each producer's words, and the line each printer hands them on.
        /**
         The page that quotes libvirt's own enum of state strings.
         */
        const page = await repositoryText('doc/troubleshooting/libvirt-undefine-leaves-an-active-domain-running.md',);
        /**
         The type that copies OVHcloud's instance statuses.
         */
        const ovhTypes = await repositoryText('package/mvm/cli/src/backend/ovh/types.ts',);
        /**
         The libvirt backend, which hands virsh's own state column on.
         */
        const libvirtListing = await repositoryText('package/mvm/cli/src/list.ts',);
        /**
         The OVHcloud printer, which lowercases the status it was answered.
         */
        const ovhListing = await repositoryText('package/mvm/cli/src/backend/ovh/destroy-and-list.ts',);
        /**
         The Hetzner printer, which hands the provider's status on as it arrived.
         */
        const hetznerListing = await repositoryText('package/mvm/cli/src/backend/hetzner/destroy-and-list.ts',);
        // Each printer hands the state on as its own line says, and none of them
        // spells a state its backend does not answer.
        expect(libvirtListing,).toContain('state: vmState.trim(),');
        expect(ovhListing,).toContain('state: instance.status');
        expect(ovhListing,).toContain('.toLowerCase(),');
        expect(hetznerListing,).toContain('state: server.status,');
        expect(LIBVIRT_LISTING_STATES.toSorted(),)
          .toEqual(virshStatesInTheQuotedEnum({ page, },)
            .toSorted(),);
        expect(OVHCLOUD_LISTING_STATES.toSorted(),)
          .toEqual(instanceStatusesInTheUnion({ types: ovhTypes, },)
            .map(function lowercased(status,) {
              return status.toLowerCase();
            },)
            .toSorted(),);
        // Hetzner's status is a bare string in its type: the provider's own document is
        // the only file that lists its words, and that document is not in this
        // repository, so this table is the copy that document's enum is held in.
        expect(HETZNER_LISTING_STATES.toSorted(),)
          .toEqual(THE_STATUSES_HETZNER_ANSWERS.toSorted(),);
        expect(HETZNER_LISTING_STATES.length,)
          .toBe(THE_STATUSES_HETZNER_ANSWERS.length,);
      },
      timeout: 120_000,
    },),
  ],
},);

//endregion The rule's state tables
