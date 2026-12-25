/**
 Telling a download a repository refused apart from a check that failed.

 Maven Central answers `429 Too Many Requests` to some of GitHub's runners, and Gradle then ends before any test runs
 (`doc/troubleshooting/gradle-compose-plugin-rate-limit.md`). A check that ended that way found nothing wrong with the
 app, so the step says so and names the record. The lines matched here are Gradle's own, as run 51676724288 printed them on
 2026-12-24 and as that record holds them.

 @module
 */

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
  return [...downloads.keys(),].map(function lineOf(name: string,): string {
    /**
     The status the repository answered for this download, when the output named one.
     */
    const status = downloads.get(name,) ?? '';
    return status === '' ? name : `${name} (${status})`;
  },);
}
