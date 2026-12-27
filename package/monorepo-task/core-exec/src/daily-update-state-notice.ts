/**
 The sentence a session or a person meets when the daily update is broken: which state holds, what it has cost so far as
 the age of the toolchain lock, whether the service's last run failed and when it ended, and the one command that
 restores the state or shows why that run failed.

 Silence is the healthy answer: the timer is enabled and running, the lock moved inside the period the timer's own
 settings allow, and the service's last run either succeeded or is still going. Every other answer names what it read, so
 a machine with no service manager, or one where the units were never installed, is told what could not be read rather
 than called faulty.

 @module
 */

import {
  type DailyUpdateState,
  type LastUpdate,
  type ServiceLastRun,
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

//region The service's last run

/**
 Builds the one command that shows why the service's last run failed: the journal of that unit, bounded to that run by
 the invocation the manager recorded for it, so a reader never opens a journal of every run.

 @param invocation - `InvocationID` as the service manager printed it

 @returns the command, in backticks
 */
function journalCommand(invocation: string,): string {
  return `journalctl --user --unit ${SERVICE_UNIT} --invocation=${invocation}`;
}

/**
 Says the service's last run as the sentence names it.

 A run in progress is not a failed run, and a run that succeeded needs no line. The manager's own failed state is what
 makes a failure, so neither of those is called one here. A service that has never run says that, a service unit that is
 not installed says that with the command that installs it, and an answer the manager could not give says what stopped
 it.

 @param service - what the service manager said about the service

 @returns the lines this state adds to the sentence, empty when the last run succeeded or is still going
 */
function lastRunLines(service: ServiceLastRun,): readonly string[] {
  if (service.kind === 'failed') {
    /**
     The status the manager recorded for the run's main process, when it recorded one.
     */
    const statusClause = (service.status === '')
      ? ''
      : ` with main process status ${service.status}`;
    /**
     When the run ended, or the fact that the manager recorded no exit time for it.
     */
    const endClause = (service.endedAt === '')
      ? 'no main process exit time was recorded for it'
      : `that run ended ${service.endedAt}`;
    return [
      `The daily update's last run failed: the service manager reports result ${service.result}${statusClause}, and ${endClause}.`,
      `Read why with: \`${journalCommand(service.invocation,)}\``,
    ];
  }
  if (service.kind === 'never-ran')
    return ['The daily update service has not run yet, so no run of it is known here.',];
  if (service.kind === 'not-installed') {
    return [
      'The daily update\'s service unit is not installed on this account, so the timer has nothing to start.',
      `Install it from the main checkout with: \`${INSTALL_COMMAND}\``,
    ];
  }
  if (service.kind === 'unread')
    return [`The daily update's last run could not be read: ${service.reason}.`,];
  // A run that succeeded and a run that is still going add no line: neither is a failure, and neither needs naming.
  return [];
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

 Silence means every state holds: the timer is enabled and running, the lock moved inside the period the timer allows,
 and the service's last run either succeeded or is still going.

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
   That clause as a line of its own, or no line when the history gave no record.
   */
  const moveLines = (clause === '')
    ? []
    : [`The toolchain lock last moved ${clause}.`,];
  /**
   What the service's last run adds to the sentence, beside every state the timer itself leaves readable.
   */
  const serviceLines = lastRunLines(state.service,);
  if (state.timer
    .kind
    === 'unread') {
    return [
      `The daily update timer could not be read: ${state.timer
        .reason}. Nothing is known about it here, and that is not counted as a fault.`,
      ...moveLines,
    ].join('\n',);
  }
  if (state.timer
    .state
    === 'not-installed') {
    return [
      'The daily update timer is not installed on this account, so nothing updates the toolchain, the machine-global tools or the dependency locks here. That is not counted as a fault.',
      ...moveLines,
      `Install and enable it from the main checkout with: \`${INSTALL_COMMAND}\``,
    ].join('\n',);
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
    return [
      `The daily update timer is off: the service manager reports the timer unit ${word}, so nothing has updated the toolchain, the machine-global tools or the dependency locks.`,
      ...moveLines,
      ...serviceLines,
      (state.timer
        .unitFileState
        === 'disabled')
        ? `Restore it with: \`systemctl --user enable --no-reload --now ${TIMER_UNIT}\``
        : `Restore it with: \`${INSTALL_COMMAND}\` (from the main checkout)`,
    ].join('\n',);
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
    return [
      `The daily update timer is armed but idle: the service manager reports the timer unit enabled and its state ${word}, so no run has started from it.`,
      ...moveLines,
      ...serviceLines,
      `Restore it with: \`systemctl --user start ${TIMER_UNIT}\``,
    ].join('\n',);
  }
  if (state.lastUpdate
    .kind
    === 'unread') {
    return [
      `The daily update timer is enabled and active, but the toolchain lock's last daily update could not be read: ${state.lastUpdate
        .reason}.`,
      ...serviceLines,
    ].join('\n',);
  }
  if (state.schedule
    .kind
    === 'unread') {
    return [
      `The daily update timer is enabled and active, but the period it allows could not be read: ${state.schedule
        .reason}.`,
      `The toolchain lock last moved ${clause}.`,
      ...serviceLines,
    ].join('\n',);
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
    return serviceLines.join('\n',);
  return [
    `The daily update is not landing: the timer is enabled and active, but the toolchain lock last moved ${clause}, longer than the timer's own ${humanDuration(state.schedule
      .microseconds,)} allows.`,
    ...serviceLines,
    `Restore it with: \`systemctl --user start ${SERVICE_UNIT}\``,
  ].join('\n',);
}

//endregion
