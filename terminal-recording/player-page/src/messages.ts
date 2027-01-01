/**
 Reader-facing messages for each failure the player page can show.
 
 The page adds the link back to the repository beside each message, so the
 text names the recording and the cause and never claims that the path is
 valid or that a missing file exists.
 
 @module
 */

/**
 Message shown when the page URL names no recording.
 
 @returns plain-text message
 
 @example
 ```ts
 missingRecordingMessage();
 ```
 */
export function missingRecordingMessage(): string {
  return 'No recording was named. Open this page from a CLI README link that includes ?recording=package/.../asset/readme/<name>.cast.';
}

/**
 Message shown when the recording query value is refused.
 
 @param raw - raw parameter value the page received
 
 @param reason - why the path check refused the value
 
 @returns plain-text message naming the refused value and reason
 
 @example
 ```ts
 refusedPathMessage({ raw: 'https://example.test/a.cast', reason: 'only a repository path is accepted' });
 ```
 */
export function refusedPathMessage({
  raw,
  reason,
}: {
  readonly raw: string;
  readonly reason: string;
},): string {
  return `The recording path "${raw}" cannot be loaded: ${reason}.`;
}

/**
 Message shown when the accepted recording file does not exist on `main`.
 
 @param path - accepted repository-relative recording path
 
 @returns plain-text message
 
 @example
 ```ts
 missingFileMessage({ path: 'package/watch-restart/cli/asset/readme/watch.cast' });
 ```
 */
export function missingFileMessage({ path, }: {
  readonly path: string;
},): string {
  return `The recording ${path} is missing from this repository's main branch. Check that the file exists and that the link names it.`;
}

/**
 Message shown when the repository file service refuses or cannot answer.
 
 @param path - accepted repository-relative recording path
 
 @param detail - HTTP status or transport failure description
 
 @returns plain-text message
 
 @example
 ```ts
 loadFailedMessage({ path: 'package/watch-restart/cli/asset/readme/watch.cast', detail: 'HTTP 503' });
 ```
 */
export function loadFailedMessage({
  path,
  detail,
}: {
  readonly path: string;
  readonly detail: string;
},): string {
  return `The recording ${path} could not be loaded from GitHub (${detail}). Try again, or open the file in the repository.`;
}

/**
 Message shown when a cast file is not valid asciicast JSONL or has an
 invalid terminal size or event.
 
 @param path - accepted repository-relative recording path
 
 @param detail - what part of the cast is malformed
 
 @returns plain-text message
 
 @example
 ```ts
 malformedRecordingMessage({ path: 'package/watch-restart/cli/asset/readme/watch.cast', detail: 'the header line is not a JSON object' });
 ```
 */
export function malformedRecordingMessage({
  path,
  detail,
}: {
  readonly path: string;
  readonly detail: string;
},): string {
  return `The recording ${path} is malformed: ${detail}. It was not passed to the player.`;
}

/**
 Message shown when a cast file or one of its bounds exceeds the page's
 limits.
 
 @param path - accepted repository-relative recording path
 
 @param detail - which measured limit the cast exceeds
 
 @returns plain-text message
 
 @example
 ```ts
 tooLargeRecordingMessage({ path: 'package/watch-restart/cli/asset/readme/watch.cast', detail: 'the file is larger than 524288 bytes' });
 ```
 */
export function tooLargeRecordingMessage({
  path,
  detail,
}: {
  readonly path: string;
  readonly detail: string;
},): string {
  return `The recording ${path} is too large for this page: ${detail}. It was not passed to the player.`;
}

/**
 Message shown when the player itself could not display a validated cast.
 
 @param path - accepted repository-relative recording path
 
 @param detail - player failure description
 
 @returns plain-text message
 
 @example
 ```ts
 playerFailedMessage({ path: 'package/watch-restart/cli/asset/readme/watch.cast', detail: 'the player library did not load' });
 ```
 */
export function playerFailedMessage({
  path,
  detail,
}: {
  readonly path: string;
  readonly detail: string;
},): string {
  return `The player could not display ${path}: ${detail}.`;
}
