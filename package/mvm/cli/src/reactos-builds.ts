/**
 Finds the newest nightly builds of ReactOS's `master` branch.

 Two requests answer it. GitHub lists the newest commits of `master`, and the
 ReactOS build site's own query service answers a list of commits with the builds
 of exactly those commits, in the order given
 (`www/www.reactos.org/getbuilds/ajax-getfiles-provider.php` in `reactos/web`).
 So the answer is newest first by `master`'s own history, holds no build of an
 unmerged change, and costs about a kilobyte per build instead of the 21.9 MB the
 whole listing measured on 2026-12-18
 (`doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md`).

 @module
 */

import { MS_PER_SECOND, } from '@monochromatic-dev/const-core/ts';

//region Where the answers come from

/**
 Addresses the two answers come from, which a test replaces with a stand-in.

 @example
 ```ts
 const sources: ReactosBuildSources = REACTOS_BUILD_SOURCES;
 ```
 */
export type ReactosBuildSources = {
  /**
   Folder the boot CD archives are downloaded from.
   */
  readonly bootcdFolderUrl: string;
  /**
   The build site's query service.
   */
  readonly buildServiceUrl: string;
  /**
   GitHub's listing of the newest commits of `master`.
   */
  readonly masterCommitsUrl: string;
};

/**
 The public addresses.
 */
export const REACTOS_BUILD_SOURCES: ReactosBuildSources = {
  bootcdFolderUrl: 'https://iso.reactos.org/bootcd/',
  buildServiceUrl: 'https://iso.reactos.org/scripts/ajax-getfiles-provider.php',
  masterCommitsUrl: 'https://api.github.com/repos/reactos/reactos/commits?sha=master&per_page=100',
};

/**
 Start of every boot CD archive's name.
 */
const BOOTCD_PREFIX = 'reactos-bootcd-';

/**
 End of every archive's name.
 */
const ARCHIVE_EXTENSION = '.7z';

/**
 Length of the commit name in a build's name: the build service's own
 `SHORT_HASH_LENGTH`.
 */
const SHORT_COMMIT_LENGTH = 7;

/**
 Seconds in {@link REQUEST_DEADLINE_MS}.
 */
const REQUEST_DEADLINE_SECONDS = 30;

/**
 Characters of a build service error shown in a failure.
 */
const SERVICE_ERROR_SHOWN_CHARACTERS = 200;

/**
 Longest either request may take. Both answered within 3 seconds when measured
 on 2026-12-18; ten times that leaves room for a slow day and still ends a create
 whose network is gone.
 */
const REQUEST_DEADLINE_MS: number = REQUEST_DEADLINE_SECONDS * MS_PER_SECOND;

//endregion Where the answers come from

//region Builds

/**
 One nightly build.

 @example
 ```ts
 const build: ReactosBuild = { archiveName: 'reactos-bootcd-0.4.17-dev-1443-ga9f9b6b-x64-msvc-win-dbg.7z', archiveUrl: '...', id: '0.4.17-dev-1443-ga9f9b6b' };
 ```
 */
export type ReactosBuild = {
  /**
   The archive's file name on the build site.
   */
  readonly archiveName: string;
  /**
   Where the archive is downloaded from.
   */
  readonly archiveUrl: string;
  /**
   The build's own name: version, commit count and commit, as `git describe` gave
   them, which also names the template baked from it.
   */
  readonly id: string;
};

/**
 Thrown when either list cannot be read: no network, a refusal, a rate limit, or
 an answer of an unexpected shape. A create then uses the template it has.

 @example
 ```ts
 throw new ReactosBuildListUnreadableError({ reason: 'GitHub answered 403' });
 ```
 */
export class ReactosBuildListUnreadableError extends Error {
  /**
   @param cause - the failure underneath, when there was one

   @param reason - what went wrong, in words a person reads
   */
  constructor({
    cause,
    reason,
  }: {
    readonly cause?: unknown;
    readonly reason: string;
  },) {
    super(
      `the list of ReactOS nightly builds could not be read: ${reason}`,
      { cause, },
    );
    this.name = 'ReactosBuildListUnreadableError';
  }
}

/**
 Whether every character is one a build name may hold: lower-case letters,
 digits, dots and hyphens.

 @param text - a name from the build service's answer

 @returns whether it holds nothing else

 @example
 ```ts
 holdsOnlyBuildNameCharacters('0.4.17-dev-1443-ga9f9b6b'); // => true
 ```
 */
function holdsOnlyBuildNameCharacters(text: string,): boolean {
  for (const character of text) {
    /**
     Whether this character is allowed.
     */
    const allowed = ((character >= 'a') && (character <= 'z'))
      || ((character >= '0') && (character <= '9'))
      || (character === '.')
      || (character === '-');
    if (!allowed)
      return false;
  }
  return text.length > 0;
}

/**
 Returned for a name that is not one of a flavour's boot CD archives.
 */
export const NOT_A_BUILD: unique symbol = Symbol('an archive name of another flavour or shape',);

/**
 The build an archive name names, or {@link NOT_A_BUILD} when the name is not one
 of this flavour's boot CD archives.

 @param bootcdFolderUrl - folder the archive is downloaded from

 @param flavour - the ending that picks the processor, compiler and build type

 @param name - an archive name from the build service's answer

 @returns the build, or {@link NOT_A_BUILD}

 @example
 ```ts
 reactosBuildOfArchiveName({ bootcdFolderUrl: REACTOS_BUILD_SOURCES.bootcdFolderUrl, flavour: 'x64-msvc-win-dbg', name: 'reactos-bootcd-0.4.17-dev-1443-ga9f9b6b-x64-msvc-win-dbg.7z' });
 ```
 */
export function reactosBuildOfArchiveName({
  bootcdFolderUrl,
  flavour,
  name,
}: {
  readonly bootcdFolderUrl: string;
  readonly flavour: string;
  readonly name: string;
},): ReactosBuild | typeof NOT_A_BUILD {
  /**
   What follows the build's own name.
   */
  const ending = `-${flavour}${ARCHIVE_EXTENSION}`;
  if ((!name.startsWith(BOOTCD_PREFIX,)) || (!name.endsWith(ending,)))
    return NOT_A_BUILD;
  /**
   The build's own name.
   */
  const id = name.slice(
    BOOTCD_PREFIX.length,
    name.length - ending.length,
  );
  if (!holdsOnlyBuildNameCharacters(id,))
    return NOT_A_BUILD;
  return {
    archiveName: name,
    archiveUrl: new URL(
      name,
      bootcdFolderUrl,
    ).href,
    id,
  };
}

/**
 The text between every `<name>` and `</name>` of the build service's answer, in
 order, read in one pass.

 @param answer - the service's XML answer

 @returns the archive names it lists

 @example
 ```ts
 archiveNamesOfAnswer('<fileinformation><file><name>a.7z</name></file></fileinformation>'); // => ['a.7z']
 ```
 */
export function archiveNamesOfAnswer(answer: string,): readonly string[] {
  /**
   Names found so far, and where the search goes on.
   */
  const found: {
    readonly names: string[];
    from: number
  } = {
    from: 0,
    names: [],
  };
  for (;;) {
    /**
     Start of the next opening tag.
     */
    const open = answer.indexOf(
      '<name>',
      found.from,
    );
    /**
     Start of the matching closing tag.
     */
    const close = (open === (-1)) ? -1 : answer.indexOf(
      '</name>',
      open,
    );
    if (close === (-1))
      return found.names;
    found.names
      .push(answer.slice(
        open + '<name>'.length,
        close,
      ),);
    found.from = close + '</name>'.length;
  }
}

//endregion Builds

//region Reading the lists

/**
 Fetches one address and returns its body, or throws the unreadable-list error
 naming what went wrong.

 @param init - what the request sends

 @param url - the address

 @param what - the list being read, named in a failure

 @returns the answer's text

 @throws {@link ReactosBuildListUnreadableError} when the request fails or is refused

 @example
 ```ts
 const text = await fetchText({ url: REACTOS_BUILD_SOURCES.masterCommitsUrl, what: 'GitHub', init: {} });
 ```
 */
async function fetchText({
  init,
  url,
  what,
}: {
  readonly init: RequestInit;
  readonly url: string;
  readonly what: string;
},): Promise<string> {
  /**
   The answer, once one came.
   */
  const response = await (async function request(): Promise<Response> {
    try {
      return await fetch(
        url,
        {
          ...init,
          signal: AbortSignal.timeout(REQUEST_DEADLINE_MS,),
        },
      );
    }
    catch (error) {
      throw new ReactosBuildListUnreadableError({
        cause: error,
        reason: `${what} could not be reached: ${String(error,)}`,
      },);
    }
  })();
  if (!response.ok) {
    throw new ReactosBuildListUnreadableError({
      reason: `${what} answered ${String(response.status,)} ${response.statusText}`,
    },);
  }
  return await response.text();
}

/**
 The short names of the newest commits of `master`, newest first, as the build
 site names commits.

 @param masterCommitsUrl - GitHub's listing

 @returns the short commit names

 @throws {@link ReactosBuildListUnreadableError} when GitHub cannot be read or answers an unexpected shape

 @example
 ```ts
 const commits = await newestMasterCommits({ masterCommitsUrl: REACTOS_BUILD_SOURCES.masterCommitsUrl });
 ```
 */
async function newestMasterCommits({ masterCommitsUrl, }: { readonly masterCommitsUrl: string; },): Promise<readonly string[]> {
  /**
   GitHub's answer, as text.
   */
  const text = await fetchText({
    init: { headers: { accept: 'application/vnd.github+json', }, },
    url: masterCommitsUrl,
    what: 'GitHub\'s list of master commits',
  },);
  /**
   GitHub's JSON answer, parsed.
   */
  const parsed: unknown = (function parse(): unknown {
    try {
      return JSON.parse(text,);
    }
    catch (error) {
      throw new ReactosBuildListUnreadableError({
        cause: error,
        reason: 'GitHub\'s list of master commits is not JSON',
      },);
    }
  })();
  if (!Array.isArray(parsed,)) {
    throw new ReactosBuildListUnreadableError({ reason: 'GitHub\'s list of master commits is not a list', },);
  }
  return parsed.map(function shortCommitOf(entry: unknown,): string {
    /**
     The commit's full name.
     */
    const sha: unknown = ((typeof entry) === 'object') && (entry !== null) ? Reflect.get(
      entry,
      'sha',
    ) : undefined;
    if (((typeof sha) !== 'string') || (!holdsOnlyBuildNameCharacters(sha,))) {
      throw new ReactosBuildListUnreadableError({ reason: 'an entry of GitHub\'s list of master commits names no commit', },);
    }
    return sha
      .slice(
      0,
      SHORT_COMMIT_LENGTH,
      );
  },);
}

/**
 The builds of the newest commits of `master` in one flavour, newest first.

 @param flavour - the ending that picks the processor, compiler and build type

 @param sources - where the lists come from; a test passes a stand-in

 @returns the builds, newest first, which may be none

 @throws {@link ReactosBuildListUnreadableError} when either list cannot be read

 @example
 ```ts
 const [newest, before] = await newestReactosBuilds({ flavour: 'x64-msvc-win-dbg' });
 ```
 */
export async function newestReactosBuilds({
  flavour,
  sources = REACTOS_BUILD_SOURCES,
}: {
  readonly flavour: string;
  readonly sources?: ReactosBuildSources;
},): Promise<readonly ReactosBuild[]> {
  /**
   Commits whose builds are asked for.
   */
  const commits = await newestMasterCommits({ masterCommitsUrl: sources.masterCommitsUrl, },);
  /**
   The form the build service reads.
   */
  const body = new URLSearchParams({
    filelist: '1',
    prefixes: BOOTCD_PREFIX,
    range: commits.join(',',),
    suffixes: `-${flavour}`,
  },);
  /**
   The build service's answer.
   */
  const answer = await fetchText({
    init: {
      body,
      method: 'POST',
    },
    url: sources.buildServiceUrl,
    what: 'the ReactOS build service',
  },);
  if (answer.includes('<error>',)) {
    throw new ReactosBuildListUnreadableError({ reason: `the ReactOS build service answered with an error: ${answer.slice(
      0,
      SERVICE_ERROR_SHOWN_CHARACTERS,
    )}`, },);
  }
  return archiveNamesOfAnswer(answer,)
    .flatMap(function buildOf(name: string,): readonly ReactosBuild[] {
      /**
       The build this name names, when it is one.
       */
      const build = reactosBuildOfArchiveName({
        bootcdFolderUrl: sources.bootcdFolderUrl,
        flavour,
        name,
      },);
      return (build === NOT_A_BUILD) ? [] : [build,];
    },);
}

//endregion Reading the lists
