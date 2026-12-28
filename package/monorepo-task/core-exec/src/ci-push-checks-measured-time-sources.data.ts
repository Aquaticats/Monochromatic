/**
 Where the measured time of an item came from: the run and the machine kind that recorded it.

 The measured-time lists hold GitHub machine times, because the nightly renewal skips a Namespace machine's line. A
 record without an entry here was renewed before its run was kept, and the plan's log names its machine kind and says
 its run was not recorded.

 @module
 */

import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region The source records

/**
 The kind of machine a measured time was recorded on.
 */
export type MeasuredTimeMachineKind = 'github' | 'namespace';

/**
 The run and machine kind one measured time came from.
 */
export type MeasuredTimeSource = {
  /**
   The GitHub Actions run number whose job printed the measured-time line.
   */
  readonly run: number;
  /**
   The kind of machine the measured time was recorded on.
   */
  readonly machine: MeasuredTimeMachineKind;
};

/**
 The recorded sources by list name and item.
 */
const SOURCES: Readonly<Record<string, Readonly<Record<string, MeasuredTimeSource>>>> = {
  'rust-tests': {
    'package/ide/app': {
      run: 52_367_863_690,
      machine: 'github',
    },
  },
  'rust-lint': {
    'package/ide/app': {
      run: 52_367_863_690,
      machine: 'namespace',
    },
  },
};

//endregion The source records

//region Reading the source records

/**
 One item's recorded source, or nothing when its record never held one.

 @param list - the list name the measured-time line carried

 @param item - the item the line named

 @returns the source run and machine kind, or nothing

 @example
 ```ts
 measuredTimeSourceOf({ list: 'rust-tests', item: 'package/ide/app' });
 ```
 */
export function measuredTimeSourceOf({
  list,
  item,
}: {
  readonly list: string;
  readonly item: string;
},): Absence<MeasuredTimeSource> {
  /**
   The recorded source, when this item has one.
   */
  const source = SOURCES[list]?.[item];
  return source === undefined ? NOTHING_FOUND : present(source);
}

/**
 Where one item's measured time came from, in words the plan's log line reads.

 @param list - the list name the measured-time line carried

 @param item - the item the line named

 @returns the run and machine kind, or that the run was not recorded

 @example
 ```ts
 measuredTimeSourceTextOf({ list: 'rust-tests', item: 'package/ide/app' });
 // 'run 52367863690 on a GitHub machine'
 ```
 */
export function measuredTimeSourceTextOf({
  list,
  item,
}: {
  readonly list: string;
  readonly item: string;
},): string {
  /**
   The item's recorded source.
   */
  const source = measuredTimeSourceOf({
    list,
    item,
  },);
  if (!source.present) return 'an unrecorded run on a GitHub machine';
  /**
   The recorded run and machine kind.
   */
  const {
    run,
    machine,
  } = source.value;
  /**
   The machine kind as the log names it.
   */
  const machineName = machine === 'github' ? 'GitHub' : 'Namespace';
  return `run ${String(run,)} on a ${machineName} machine`;
}

//endregion Reading the source records
