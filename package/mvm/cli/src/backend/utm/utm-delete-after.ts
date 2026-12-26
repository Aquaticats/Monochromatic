/**
 `--delete-after` on the Mac: launch agents of the signed-in user that name
 `/opt/homebrew/bin/utmctl` itself, so no program or script of ours stands in
 its place and raises a permission question at the screen.

 Two agents are made per machine: one stops it at the deadline, one deletes it a
 while later. launchd runs a `StartCalendarInterval` job whose time passed while
 the Mac slept once the Mac wakes, so the pair still runs after sleep; whether
 they always run in that order is to be measured on a real Mac.

 @module
 */

import { posixQuote, } from './utmctl.ts';
import { runOnHost, } from '../hosts/index.ts';
import { durationSeconds, } from '../aws/machine-end.ts';

//region Constants

/**
 What launchd runs on the Mac, without any program of ours in between.
 */
const UTMCTL_ON_MAC = '/opt/homebrew/bin/utmctl';

/**
 Seconds between the stop agent's time and the delete agent's time, so stop
 finishes before delete asks UTM to remove a stopped machine.
 */
const DELETE_AFTER_STOP_SECONDS = 15;

/**
 Milliseconds in one second, turning a duration's seconds into JavaScript
 time.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 XML escaping of text put in a plist.

 @param text - text to escape

 @returns text safe inside an XML element
 */
function xmlEscape(text: string,): string {
  return text.replaceAll(
    '&',
    '&amp;',
  )
    .replaceAll(
    '<',
    '&lt;',
    )
    .replaceAll(
    '>',
    '&gt;',
    );
}

//endregion Constants

//region Dates

/**
 One local calendar time launchd reads, from a moment.

 @param at - moment

 @returns the year, month, day, hour and minute in local time

 @example
 ```ts
 calendarOf(new Date());
 ```
 */
export function calendarOf(at: Date,): {
  readonly Year: number;
  readonly Month: number;
  readonly Day: number;
  readonly Hour: number;
  readonly Minute: number;
} {
  return {
    Day: at.getDate(),
    Hour: at.getHours(),
    Minute: at.getMinutes(),
    Month: at.getMonth() + 1,
    Year: at.getFullYear(),
  };
}

//endregion Dates

//region Plists

/**
 Builds the plist of a launch agent that runs `utmctl` with the given words once
 at the given local calendar time.

 @param label - launchd label

 @param args - words after `utmctl`

 @param at - local time it runs

 @returns plist XML

 @example
 ```ts
 utmAgentPlist({ args: ['stop', uuid], at: new Date(), label: 'com.mvm.utm.stop.x' });
 ```
 */
export function utmAgentPlist({
  args,
  at,
  label,
}: {
  readonly args: readonly string[];
  readonly at: Date;
  readonly label: string;
},): string {
  /**
   Calendar time fields launchd matches.
   */
  const calendar = calendarOf(at,);
  return `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>${xmlEscape(label,)}</string>
  <key>ProgramArguments</key>
  <array>
    <string>${UTMCTL_ON_MAC}</string>
${args.map(function arg(word,) {
    return `    <string>${xmlEscape(word,)}</string>`;
  },)
  .join('\n',)}
  </array>
  <key>StartCalendarInterval</key>
  <dict>
    <key>Year</key>
    <integer>${String(calendar.Year,)}</integer>
    <key>Month</key>
    <integer>${String(calendar.Month,)}</integer>
    <key>Day</key>
    <integer>${String(calendar.Day,)}</integer>
    <key>Hour</key>
    <integer>${String(calendar.Hour,)}</integer>
    <key>Minute</key>
    <integer>${String(calendar.Minute,)}</integer>
  </dict>
</dict>
</plist>
`;
}

/**
 Label of the agent that stops one machine.

 @param uuid - machine UUID

 @returns launchd label

 @example
 ```ts
 stopAgentLabel({ uuid: 'A4677F4C-4705-4B34-ABF3-E8FBE2F5377B' });
 ```
 */
export function stopAgentLabel({ uuid, }: { readonly uuid: string; },): string {
  return `com.mvm.utm.stop.${uuid}`;
}

/**
 Label of the agent that deletes one machine.

 @param uuid - machine UUID

 @returns launchd label

 @example
 ```ts
 deleteAgentLabel({ uuid: 'A4677F4C-4705-4B34-ABF3-E8FBE2F5377B' });
 ```
 */
export function deleteAgentLabel({ uuid, }: { readonly uuid: string; },): string {
  return `com.mvm.utm.delete.${uuid}`;
}

//endregion Plists

//region Scheduling

/**
 Writes one launch agent into the signed-in user's LaunchAgents folder and loads
 it into `gui/<uid>`, where `utmctl` answers without a question.

 @param alias - SSH alias of the Mac

 @param label - launchd label

 @param plist - plist content
 */
async function loadAgent({
  alias,
  label,
  plist,
}: {
  readonly alias: string;
  readonly label: string;
  readonly plist: string;
},): Promise<void> {
  /**
   Plist as base64, so no quoting is needed on the Mac.
   */
  const encoded = Buffer.from(
    plist,
    'utf8',
  )
    .toString('base64',);
  /**
   Shell script making the folder, writing the plist and bootstrapping it.
   */
  const script = `set -e
plist="$HOME/Library/LaunchAgents/${label}.plist"
mkdir -p "$HOME/Library/LaunchAgents"
printf %s ${posixQuote(encoded,)} | base64 -d > "$plist"
uid="$(id -u)"
launchctl bootstrap "gui/$uid" "$plist"`;
  /**
   Answer of the Mac.
   */
  const answer = await runOnHost({
    alias,
    words: [
      'sh',
      '-c',
      posixQuote(script,),
    ],
  },);
  if (answer.status !== 0) {
    throw new Error(`loading launch agent ${label} on host ${alias} failed with status ${String(answer.status,)}: ${(answer.stderr
      .trim()
      || answer.stdout
        .trim()
      || 'no output')}`,);
  }
}

/**
 Schedules the stop and delete launch agents of one machine after a duration.

 @param alias - SSH alias of the Mac

 @param uuid - machine UUID

 @param deleteAfter - duration as `30m`, `2h`, `1d2h3m4s`

 @param now - moment the duration starts, default now

 @returns the moment the delete agent runs

 @example
 ```ts
 await scheduleUtmDeleteAfter({ alias: 'm1', deleteAfter: '5m', uuid });
 ```
 */
export async function scheduleUtmDeleteAfter({
  alias,
  deleteAfter,
  now = new Date(),
  uuid,
}: {
  readonly alias: string;
  readonly deleteAfter: string;
  readonly now?: Date;
  readonly uuid: string;
},): Promise<Date> {
  /**
   Seconds the machine lives from now.
   */
  const seconds = durationSeconds(deleteAfter,);
  /**
   Moment the stop agent runs.
   */
  const stopAt = new Date(now.getTime() + (seconds * MILLISECONDS_PER_SECOND),);
  /**
   Moment the delete agent runs, after stop had time to finish.
   */
  const deleteAt = new Date(stopAt.getTime() + (DELETE_AFTER_STOP_SECONDS * MILLISECONDS_PER_SECOND),);
  await loadAgent({
    alias,
    label: stopAgentLabel({ uuid, },),
    plist: utmAgentPlist({
      args: [
        'stop',
        uuid,
      ],
      at: stopAt,
      label: stopAgentLabel({ uuid, },),
    },),
  },);
  await loadAgent({
    alias,
    label: deleteAgentLabel({ uuid, },),
    plist: utmAgentPlist({
      args: [
        'delete',
        uuid,
      ],
      at: deleteAt,
      label: deleteAgentLabel({ uuid, },),
    },),
  },);
  return deleteAt;
}

//endregion Scheduling
