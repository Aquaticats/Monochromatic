/**
 What `mvm list` prints: one line per machine, and with a round's prefix only that
 round's machines and a count of the others. Split out of `cli.ts`, which reads
 the command line and dispatches.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { ReadonlyDeep, } from 'type-fest';

import { createProviderRecordStore, } from './backend/provider-records.ts';
import type { Backend, } from './backend/types.ts';
import { IncompleteListingError, } from './incomplete-listing.ts';
import type { VmInfo, } from './list.ts';
import { machinesOfRound, } from './machines-of-round.ts';
import { isAbsentPathError, } from './path-exists.ts';

/**
 Smallest column width for aligned machine names.
 */
const NAME_COL_WIDTH = 24;

/**
 Columns kept free beside the name column for state, size and the rest.
 */
const OTHER_COLUMNS_WIDTH = 50;

/**
 Terminal width assumed when standard output is not a terminal.
 */
const DEFAULT_TERMINAL_COLUMNS = 120;

/**
 Apply the same prefix and identity rules to full and partial lists.

 @param vms - readable machines independent of any failure

 @param prefix - names this caller may see

 @param complete - whether an empty result proves absence

 @returns the machines this listing showed
 */
function showRows({
  vms,
  prefix,
  complete,
  worktrees,
}: {
  readonly vms: readonly VmInfo[];
  readonly prefix?: string;
  readonly complete: boolean;
  readonly worktrees: ReadonlyMap<string, string>;
},): readonly VmInfo[] {
  /**
   This round's own machines and the count left out: a round that names its own
   prefix reads only its own, and the count says how many machines of other
   rounds shared the listing without naming one of them.
   */
  const listing = (prefix === undefined)
    ? {
      leftOut: 0,
      shown: vms,
    }
    : machinesOfRound({
      machines: vms,
      prefix,
    },);
  /**
   The machines this listing shows, which is every machine of the backend's when
   the caller named no prefix.
   */
  const { shown, } = listing;
  if (shown.length === 0) {
    if (complete)
      console.error((prefix === undefined) ? 'no VMs found' : 'no VM begins this round\'s prefix',);
    return shown;
  }
  {
    /**
     Widest machine name in this listing plus one space.
     */
    const naturalWidth = Math.max(
      ...shown.map(function nameWidthOf(vm,) {
        /**
         Name of this machine.
         */
        const { name, } = vm;
        return name.length + 1;
      },),
    );
    /**
     Terminal width this listing may use, or the default when output is not a terminal.
     */
    const { columns, } = process.stdout;
    /**
     Terminal width this listing may use.
     */
    const terminalColumns = columns ?? DEFAULT_TERMINAL_COLUMNS;
    /**
     Column width used: never wider than the terminal leaves room for, and one space when narrow.
     */
    const nameColWidth = (terminalColumns >= (naturalWidth + OTHER_COLUMNS_WIDTH))
      ? Math.max(
        NAME_COL_WIDTH,
        naturalWidth,
      )
      : 1;
    /**
     How many rows of this listing carry each name, so a row whose name another
     row also holds can say which machine it is and no other row does.
     */
    const rowsPerName = new Map<string, number>();
    for (const vm of shown) {
      rowsPerName.set(
        vm.name,
        (rowsPerName.get(vm.name,) ?? 0) + 1,
      );
    }
    shown.forEach(function printVm(vm: ReadonlyDeep<(typeof shown)[number]>,) {
      /**
       The place the machine stands in, when the backend has more than one, so
       one listing says where each machine is.
       */
      const region = (vm.region === undefined) ? '' : `  in ${vm.region}`;
      /**
       The size the machine was made with, as two clauses the terminal can
       compare down the column, empty when the backend cannot tell.
       */
      const size = [
        ...((vm.vcpus === undefined) ? [] : [`${String(vm.vcpus,)} vCPUs`,]),
        ...((vm.memoryGiB === undefined) ? [] : [`${String(vm.memoryGiB,)} GiB`,]),
      ].join(', ',);
      /**
       When the provider says it will delete the machine by itself, empty when
       the machine has no such limit.
       */
      const goneAt = (vm.terminatesAt === undefined) ? '' : `  gone at ${vm.terminatesAt}`;
      /**
       The provider's identifier, printed at the end of a row whose name another
       row also holds and on no other row: that is the one listing where a person
       has to tell two machines of a name apart.
       */
      const identifier = (
        (vm.identifier === undefined) || ((rowsPerName.get(vm.name,) ?? 0) < 2)
      )
        ? ''
        : `  ${vm.identifier}`;
      /**
       The provider holding the machine, printed after the state so the name
       remains the row's first word.
       */
      const provider = (vm.provider === undefined) ? '' : ` ${vm.provider}`;
      /**
       Who made the machine, printed when the backend records it.
       */
      const owner = (vm.owner === undefined) ? '' : `  made by ${vm.owner}`;
      /**
       Worktree whose record names this machine, empty when no record of this computer names it.
       */
      const worktree = worktrees.get(vm.name,);
      /**
       Clause naming the worktree whose record names this machine, empty when none does.
       */
      const fromWorktree = (worktree === undefined) ? '' : `  made in ${worktree}`;
      /**
       Machine name this row starts with.
       */
      const { name, } = vm;
      /**
       Name cell, padded in a wide terminal and one space wide in a narrow one.
       */
      const nameCell = (nameColWidth === 1)
        ? `${name} `
        : name.padEnd(nameColWidth,);
      console.log(
        `${nameCell}${vm.state}${provider}${(size === '') ? '' : `  (${size})`}${region}${goneAt}${fromWorktree}${owner}${identifier}`,
      );
    },);
    if (listing.leftOut > 0) {
      console.error(
        `other rounds' machines are not shown: their names do not begin this round's prefix (${String(
          listing.leftOut,
        )} left out)`,
      );
    }
  }
  return shown;
}

/**
 What a listing print asks for.
 */
type ListingRequest = {
  readonly backend: Backend;
  readonly host?: string;
  readonly prefix?: string;
};

/**
 Prints the readable rows and answers what it showed, keeping why a listing was incomplete.

 @param backend - backend whose machines are listed

 @param host - computer asked, or omitted for every one

 @param prefix - prefix of one round, or omitted for every machine

 @returns machines shown and, when a provider failed, the error naming the missing listing

 @example
 ```ts
 const { incomplete, machines } = await printListingOutcome({ backend, prefix: 'yd-' });
 ```
 */
export async function printListingOutcome({
  backend,
  host,
  prefix,
}: ListingRequest,): Promise<{
  readonly incomplete?: IncompleteListingError;
  readonly machines: readonly VmInfo[];
}> {
  /**
   Keep the display filter identical on success and failure.
   */
  const filter = prefix === undefined ? {} : { prefix, };
  /**
   Worktree name each local provider record carries, by machine name.
   */
  const worktrees = new Map<string, string>();
  try {
    for (const record of await createProviderRecordStore()
      .list()) {
      if (record.worktree !== undefined)
        worktrees.set(
          record.name,
          record.worktree,
        );
    }
  }
  catch (error: unknown) {
    // The annotation is optional and must never hide or replace the listing itself.
    if (!isAbsentPathError(error)) {
      process.stderr
        .write(`mvm: could not read the provider records for the listing: ${caughtValueText(error,)}\n`,);
    }
  }
  try {
    return {
      machines: showRows({
        vms: await backend.list(host === undefined ? {} : { host, },),
        ...filter,
        complete: true,
        worktrees,
      },),
    };
  }
  catch (error: unknown) {
    if (!(error instanceof IncompleteListingError))
      throw error;
    return {
      incomplete: error,
      machines: showRows({
        vms: error.machines,
        ...filter,
        complete: false,
        worktrees,
      },),
    };
  }
}

/**
 Prints the machines a backend lists.

 @param args - backend, host and round prefix to list

 @returns the machines this listing showed, after the same prefix filter

 @throws IncompleteListingError after displaying readable rows when the inventory remains uncertain

 @example
 ```ts
 await printListing({ backend, prefix: 'yd-' });
 ```
 */
export async function printListing(args: ListingRequest,): Promise<readonly VmInfo[]> {
  /**
   Machines shown, and why the listing is not whole when it is not.
   */
  const {
    incomplete,
    machines,
  } = await printListingOutcome(args,);
  if (incomplete === undefined)
    return machines;
  if (args.prefix !== undefined) {
    // A provider's detailed error can include another round's machine names.
    throw incomplete.forPrefix();
  }
  throw incomplete;
}
