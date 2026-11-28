/**
 The sentence a session or a person meets when the daily update is broken: which state holds, what it has cost so far as
 the age of the toolchain lock, and the one command that restores it.

 Silence is the healthy answer: the timer is enabled and running, and the lock moved inside the period the timer's own
 settings allow. Every other answer names what it read, so a machine with no service manager, or one where the units were
 never installed, is told what could not be read rather than called faulty.

 @module
 */

import {
  type DailyUpdateState,
  type LastUpdate,
  HOURS_PER_DAY,
  INSTALL_COMMAND,
  MICROSECONDS_PER_MINUTE,
  MINUTES_PER_HOUR,
  SERVICE_UNIT,
  TIMER_UNIT,
} from './daily-update-state.ts';

//region Constants

/**
 How many characters of the commit name the sentence shows, Git's own abbreviation length.
 */
const SHORT_COMMIT_LENGTH = 10;

/**
 Microseconds in a millisecond, for the millisecond clock readings the age is measured in.
 */
const MICROSECONDS_PER_MILLISECOND = 1_000;

//endregion

//region Durations

/**
 Says how many of a unit a duration holds, with the unit's plural agreed.

 @param count - how many of the unit the duration holds

 @param name - the unit's singular name

 @returns the count and the unit as a person says them
 */
function counted({
  count,
  name,
}: {
  /**
   How many of the unit the duration holds.
   */
  readonly count: number;
  /**
   The unit's singular name.
   */
  readonly name: string;
},): string {
  return `${String(count,)} ${name}${(count === 1) ? '' : 's'}`;
}

/**
 Reads a duration as the largest two whole units a person says it in.

 @param microseconds - the duration

 @returns the words for it

 @example
 ```ts
 humanDuration(93_600_000_000); // '1 day 2 hours'
 ```
 */
export function humanDuration(microseconds: number,): string {
  /**
   Whole minutes the duration holds, so a shorter one says itself.
   */
  const minutes = Math.floor(microseconds / MICROSECONDS_PER_MINUTE,);
  if (minutes < 1)
    return 'less than a minute';
  /**
   Whole days, then the hours under them, then the minutes under those.
   */
  const days = Math.floor(minutes / (HOURS_PER_DAY * MINUTES_PER_HOUR),);
  /**
   The whole hours the days do not cover.
   */
  const hours = Math.floor((minutes % (HOURS_PER_DAY * MINUTES_PER_HOUR)) / MINUTES_PER_HOUR,);
  /**
   The whole minutes the hours do not cover.
   */
  const rest = minutes % MINUTES_PER_HOUR;
  if (days > 0) {
    /**
     The day count, and the hours beside it when there are any.
     */
    const parts = [counted({
      count: days,
      name: 'day',
    },),];
    if (hours > 0)
      parts.push(counted({
        count: hours,
        name: 'hour',
      },),);
    return parts.join(' ',);
  }
  if (hours > 0) {
    /**
     The hour count, and the minutes beside it when there are any.
     */
    const parts = [counted({
      count: hours,
      name: 'hour',
    },),];
    if (rest > 0)
      parts.push(counted({
        count: rest,
        name: 'minute',
      },),);
    return parts.join(' ',);
  }
  return counted({
    count: rest,
    name: 'minute',
  },);
}

//endregion

//region The sentence

/**
 Says when the toolchain lock last moved, with the commit whose own time that is.

 @param lastUpdate - the history's record

 @param now - the clock the age is measured against

 @returns one clause such as `12 days 5 hours ago (commit 8b6e9c6a33, 2026-11-16T17:05:09.000Z)`, or the empty string
   when the history gave no record
 */
function lastMoveClause({
  lastUpdate,
  now,
}: {
  /**
   The history's record.
   */
  readonly lastUpdate: LastUpdate;
  /**
   The clock the age is measured against.
   */
  readonly now: Date;
},): string {
  if (lastUpdate.kind !== 'record')
    return '';
  /**
   How long ago the commit that moved the lock was made.
   */
  const age = humanDuration(Math.max(
    0,
    now.getTime()
      - lastUpdate.at
        .getTime(),
  ) * MICROSECONDS_PER_MILLISECOND,);
  /**
   The commit's name, abbreviated the way Git abbreviates one.
   */
  const commit = lastUpdate.commit
    .slice(
    0,
    SHORT_COMMIT_LENGTH,
    );
  return `${age} ago (commit ${commit}, ${lastUpdate.at
    .toISOString()})`;
}

/**
 Says the daily update's state in the words a session reads, and names what restores it.

 Silence means both states hold: the timer is enabled and running, and the lock moved inside the period the timer allows.

 @param state - everything the reads gave

 @returns the sentence, or the empty string when nothing is wrong

 @example
 ```ts
 dailyUpdateNotice(state); // '' when the timer runs and the lock is fresh
 ```
 */
export function dailyUpdateNotice(state: DailyUpdateState,): string {
  /**
   When the lock last moved, as a sentence, or the empty string when the history gave no record.
   */
  const clause = lastMoveClause({
    lastUpdate: state.lastUpdate,
    now: state.now,
  },);
  /**
   That clause as a sentence of its own.
   */
  const lastMoveSentence = (clause === '') ? '' : `The toolchain lock last moved ${clause}.`;
  /**
   The lines the answer is made of, top to bottom.
   */
  const lines: string[] = [];
  if (state.timer
    .kind
    === 'unread') {
    lines.push(
      `The daily update timer could not be read: ${state.timer
        .reason}. Nothing is known about it here, and that is not counted as a fault.`,
    );
    if (lastMoveSentence !== '')
      lines.push(lastMoveSentence,);
    return lines.join('\n',);
  }
  if (state.timer
    .state
    === 'not-installed') {
    lines.push(
      'The daily update timer is not installed on this account, so nothing updates the toolchain, the machine-global tools or the dependency locks here. That is not counted as a fault.',
    );
    if (lastMoveSentence !== '')
      lines.push(lastMoveSentence,);
    lines.push(`Install and enable it from the main checkout with: \`${INSTALL_COMMAND}\``,);
    return lines.join('\n',);
  }
  if (state.timer
    .state
    === 'off') {
    /**
     The unit file state as the manager printed it, or a plain word when it printed none.
     */
    const word = (state.timer
      .unitFileState
      === '') ? 'not enabled' : state.timer
        .unitFileState;
    lines.push(
      `The daily update timer is off: the service manager reports the timer unit ${word}, so nothing has updated the toolchain, the machine-global tools or the dependency locks.`,
    );
    if (lastMoveSentence !== '')
      lines.push(lastMoveSentence,);
    lines.push(
      (state.timer
        .unitFileState
        === 'disabled')
        ? `Restore it with: \`systemctl --user enable --now ${TIMER_UNIT}\``
        : `Restore it with: \`${INSTALL_COMMAND}\` (from the main checkout)`,
    );
    return lines.join('\n',);
  }
  if (state.timer
    .state
    === 'inactive') {
    /**
     The active state as the manager printed it, or a plain word when it printed none.
     */
    const word = (state.timer
      .activeState
      === '') ? 'inactive' : state.timer
        .activeState;
    lines.push(
      `The daily update timer is armed but idle: the service manager reports the timer unit enabled and its state ${word}, so no run has started from it.`,
    );
    if (lastMoveSentence !== '')
      lines.push(lastMoveSentence,);
    lines.push(`Restore it with: \`systemctl --user start ${TIMER_UNIT}\``,);
    return lines.join('\n',);
  }
  if (state.lastUpdate
    .kind
    === 'unread') {
    lines.push(
      `The daily update timer is enabled and active, but the toolchain lock's last daily update could not be read: ${state.lastUpdate
        .reason}.`,
    );
    return lines.join('\n',);
  }
  if (state.schedule
    .kind
    === 'unread') {
    lines.push(
      `The daily update timer is enabled and active, but the period it allows could not be read: ${state.schedule
        .reason}.`,
      `The toolchain lock last moved ${clause}.`,
    );
    return lines.join('\n',);
  }
  /**
   How long ago the lock moved, in milliseconds, never negative.
   */
  const age = Math.max(
    0,
    state.now
      .getTime()
      - state.lastUpdate
        .at
        .getTime(),
  );
  if ((age * MICROSECONDS_PER_MILLISECOND)
    <= state.schedule
      .microseconds)
    return '';
  lines.push(
    `The daily update is not landing: the timer is enabled and active, but the toolchain lock last moved ${clause}, longer than the timer's own ${humanDuration(state.schedule
      .microseconds,)} allows.`,
    `Restore it with: \`systemctl --user start ${SERVICE_UNIT}\``,
  );
  return lines.join('\n',);
}

//endregion
