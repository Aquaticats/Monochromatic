/**
 Telling a download a repository refused apart from a check that failed, and reading what the script that switches
 between the two library sites said (`package/gradle/switch-library-sites`).

 Maven Central answers `429 Too Many Requests` to some of GitHub's runners, and Gradle then ends before any test runs
 (`doc/troubleshooting/gradle-compose-plugin-rate-limit.md`). A check that ended that way found nothing wrong with the
 app, so the step says so and names the record. The lines matched here are Gradle's own, as run 51676724288 printed them on
 2026-12-24 and as that record holds them.

 @module
 */

import { annotationDataOf, } from './github-actions-step-support.ts';

/**
 The record of the refusal, which a reader of a red run is sent to.
 */
export const REFUSED_DOWNLOAD_RECORD = 'doc/troubleshooting/gradle-compose-plugin-rate-limit.md';

/**
 The lines that name the address of a download Gradle gave up on, up to the quote that opens the address.
 */
const DOWNLOAD_LEADS: readonly string[] = [
  'Could not GET \'',
  'Could not HEAD \'',
];

/**
 The words before the status a repository answered.
 */
const STATUS_LEAD = 'Received status code ';

/**
 The words Gradle uses when it could not fetch a plugin, which a refusal causes as much as a wrong version does.
 */
const PLUGIN_LEAD = 'could not resolve plugin artifact \'';

/**
 The words every line of the script that switches between the two library sites starts with.
 */
const LIBRARY_SITES_LEAD = 'library sites: ';

/**
 What follows the lead when a download neither site served ends without the file.
 */
const NOT_SERVED_LEAD = `${LIBRARY_SITES_LEAD}not served: `;

/**
 What the script says when this Gradle is not built the way it expects, so that nothing switches.
 */
const SWITCHED_OFF_LEAD = `${LIBRARY_SITES_LEAD}switching is off`;

/**
 What the script says of a file neither site has, which is no refusal.
 */
const NEITHER_HAS_LEAD = `${LIBRARY_SITES_LEAD}neither site has `;

/**
 What Gradle says when it ends a build for a library it did not get.
 */
const GRADLE_NOT_FOUND_LEAD = 'Could not find ';

/**
 Each distinct line the script printed, from its lead on.

 @param lines - what a task printed

 @returns the lines, without repeats

 @example
 ```ts
 scriptLinesOf(['library sites: a did not serve b']); // ['library sites: a did not serve b']
 ```
 */
function scriptLinesOf(lines: readonly string[],): readonly string[] {
  return [...new Set(lines.flatMap(function fromTheLead(line: string,): readonly string[] {
    /**
     Where the script's words start, after anything a task runner put before them.
     */
    const at = line.indexOf(LIBRARY_SITES_LEAD,);
    return at === (-1) ? [] : [line.slice(at,),];
  },),),];
}

/**
 The line that says the switch between the two library sites is off, which fails the check: a Gradle that changed under
 the script would otherwise lose the switch with nothing red.

 @param lines - what a task printed

 @returns the line, or an empty string when the switch was on

 @example
 ```ts
 switchedOffLineOf(['BUILD SUCCESSFUL']); // ''
 ```
 */
export function switchedOffLineOf(lines: readonly string[],): string {
  /**
   The first such line, when there is one.
   */
  const off = scriptLinesOf(lines,)
    .find(function saysItIsOff(line: string,): boolean {
      return line.startsWith(SWITCHED_OFF_LEAD,);
    },);
  return off ?? '';
}

/**
 What Gradle says when a library does not match what its build recorded.
 */
const UNVERIFIED_WORDS = 'Dependency verification failed';

/**
 What to do when Gradle refused a library because it does not match the build's checksum file. Gradle's own message
 suggests a way of writing the file that keeps every old entry and compares nothing.

 @param lines - what a task printed

 @returns the sentence, or an empty string when Gradle refused no library

 @example
 ```ts
 unverifiedLineOf(["> Dependency verification failed for configuration ':app:debugRuntimeClasspath':"]);
 ```
 */
export function unverifiedLineOf(lines: readonly string[],): string {
  return lines.some(function saysSo(line: string,): boolean {
    return line.includes(UNVERIFIED_WORDS,);
  },)
    ? `${UNVERIFIED_WORDS}: a library does not match the build's gradle/verification-metadata.xml. After a version changed, write the file anew with "pants --no-pantsd export-codegen //package/gradle/write-library-checksums:write" and commit it. With no version changed, find out why the content differs before recording it.`
    : '';
}

/**
 The annotation for the downloads one library site did not serve: a notice, because a download another site served is no
 failure.

 @param name - what ran

 @param lines - what it printed

 @returns one `::notice::` line, or none when every site served

 @example
 ```ts
 librarySiteNoticesOf({ name: '//package/linter/kotlin:test', lines: [] }); // []
 ```
 */
export function librarySiteNoticesOf({
  name,
  lines,
}: {
  readonly name: string;
  readonly lines: readonly string[];
},): readonly string[] {
  /**
   The lines that tell of a site that did not serve.
   */
  const unserved = scriptLinesOf(lines,)
    .filter(function tellsOfARefusal(line: string,): boolean {
      return (!line.startsWith(SWITCHED_OFF_LEAD,)) && (!line.startsWith(NEITHER_HAS_LEAD,));
    },);
  /**
   The first of them, which names a site, a file and what the site answered.
   */
  const [first,] = unserved;
  if (first === undefined) return [];
  return [
    `::notice title=A library site did not serve a download::${
      annotationDataOf({
        text: `${name}: ${first} (${String(unserved.length,)} such line(s) in the log). The build asked the other site. Record: ${REFUSED_DOWNLOAD_RECORD}.`,
      },)
    }`,
  ];
}

/**
 What one line says between a lead and the quote that closes it.

 @param line - one line of output

 @param lead - what stands before the wanted words, its opening quote included

 @returns the words, or an empty string when the line holds no such lead

 @example
 ```ts
 quotedAfter({ line: "> Could not GET 'https://a/b'.", lead: "Could not GET '" }); // 'https://a/b'
 ```
 */
function quotedAfter({
  line,
  lead,
}: {
  readonly line: string;
  readonly lead: string;
},): string {
  /**
   Where the lead stands.
   */
  const leadAt = line.indexOf(lead,);
  if (leadAt === (-1)) return '';
  /**
   Where the quoted words start.
   */
  const from = leadAt + lead.length;
  /**
   Where the closing quote stands.
   */
  const to = line.indexOf(
    '\'',
    from,
  );
  return to === (-1) ? line.slice(from,) : line.slice(
    from,
    to,
  );
}

/**
 Every download the output says Gradle did not get, one line each, without repeats.

 @param lines - what a task printed

 @returns the address or plugin, with the status the repository answered when the output names one

 @example
 ```ts
 refusedDownloadsOf(["> Could not GET 'https://a/b'.", '> Received status code 429 from server: Too Many Requests']);
 // ['https://a/b (429 from server: Too Many Requests)']
 ```
 */
export function refusedDownloadsOf(lines: readonly string[],): readonly string[] {
  /**
   Whether Gradle ended for a library it did not get, which alone makes a download the script could not serve a refused
   one: a passed-over file that only one site refused is a notice.
   */
  const libraryMissed = lines.some(function saysNotFound(line: string,): boolean {
    return line.includes(GRADLE_NOT_FOUND_LEAD,);
  },);
  /**
   Each download, by what the output names it, with the status it answered.
   */
  const downloads = new Map<string, string>();
  /**
   The download the last lines named, which the next status line belongs to.
   */
  const last = { name: '', };
  for (const line of lines) {
    for (const lead of DOWNLOAD_LEADS) {
      /**
       The address this line gives up on, when it does.
       */
      const address = quotedAfter({
        line,
        lead,
      },);
      if (address === '') continue;
      last.name = address;
      if (!downloads.has(address,)) {
        downloads.set(
          address,
          '',
        );
      }
    }
    /**
     The plugin Gradle could not fetch, when this line names one.
     */
    const plugin = quotedAfter({
      line,
      lead: PLUGIN_LEAD,
    },);
    if (plugin !== '') {
      downloads.set(
        `plugin ${plugin}`,
        downloads.get(`plugin ${plugin}`,) ?? '',
      );
    }
    /**
     Where this line names the status a repository answered.
     */
    const statusAt = line.indexOf(STATUS_LEAD,);
    if ((statusAt !== (-1)) && (last.name !== '')) {
      downloads.set(
        last.name,
        line.slice(statusAt + STATUS_LEAD.length,)
          .trim(),
      );
    }
  }
  if (libraryMissed) {
    for (const line of scriptLinesOf(lines,)) {
      if (line.startsWith(NOT_SERVED_LEAD,)) {
        downloads.set(
          line.slice(NOT_SERVED_LEAD.length,),
          '',
        );
      }
    }
  }
  return [...downloads.keys(),].map(function lineOf(name: string,): string {
    /**
     The status the repository answered for this download, when the output named one.
     */
    const status = downloads.get(name,) ?? '';
    return status === '' ? name : `${name} (${status})`;
  },);
}
