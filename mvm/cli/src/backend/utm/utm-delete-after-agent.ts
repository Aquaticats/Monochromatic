/**
 Plists of the launch agents the Mac runs for `--delete-after`: the program
 arguments name `/opt/homebrew/bin/utmctl` itself and no script of ours, the
 calendar holds month, day, hour and minute (launchd has no Year key), and the
 notice line names the whole-minute times the agents run at.

 @module
 */

//region Constants

/**
 One whole-minute local time on the Mac, in the fields
 `StartCalendarInterval` matches.
 */
export type UtmCalendarTime = {
  readonly Month: number;
  readonly Day: number;
  readonly Hour: number;
  readonly Minute: number;
};

/**
 What launchd runs on the Mac, without any program of ours in between.
 */
const UTMCTL_ON_MAC = '/opt/homebrew/bin/utmctl';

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

//region Plists

/**
 Builds the plist of a launch agent that runs `utmctl` with the given words once
 at the given local calendar time on the Mac.

 `StartCalendarInterval` has no `Year` key (man launchd.plist names Minute,
 Hour, Day, Weekday and Month), so the key is left out; an agent nobody clears
 fires again a year later, and the next `mvm list` clears fired agents.

 @param args - words after `utmctl`

 @param calendar - Mac local month, day, hour and minute the agent runs at

 @param label - launchd label

 @returns plist XML

 @example
 ```ts
 utmAgentPlist({ args: ['stop', uuid], calendar, label: 'com.mvm.utm.stop.x' });
 ```
 */
export function utmAgentPlist({
  args,
  calendar,
  label,
}: {
  readonly args: readonly string[];
  readonly calendar: UtmCalendarTime;
  readonly label: string;
},): string {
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

/**
 Builds the line a create prints when it scheduled the two launch agents,
 naming the whole-minute times they really run at.

 @param uuid - machine UUID

 @param stopAt - whole-minute moment the stop agent runs

 @param deleteAt - whole-minute moment the delete agent runs

 @returns the notice line

 @example
 ```ts
 utmDeleteAfterLine({ deleteAt, stopAt, uuid });
 ```
 */
export function utmDeleteAfterLine({
  deleteAt,
  stopAt,
  uuid,
}: {
  readonly deleteAt: Date;
  readonly stopAt: Date;
  readonly uuid: string;
},): string {
  return `scheduled a launch agent of the signed-in user to stop ${uuid} at ${stopAt.toISOString()} and another to delete it at ${deleteAt.toISOString()}`;
}

//endregion Plists
