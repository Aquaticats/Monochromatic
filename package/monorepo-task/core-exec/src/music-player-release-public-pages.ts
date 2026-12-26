/**
 The public pages of a release tag: the help page the app's "Learn more" opens, the package's three READMEs and the
 version's changelog entry, each asked for over HTTPS at the tag exactly as the app builds the help address and as a
 reader opens the READMEs.

 @module
 */

import { join, } from 'node:path';

import {
  say,
} from './github-actions-step-support.ts';
import {
  HTTP_OK_STATUS,
  probeHttp,
} from './music-player-release-public-http.ts';
import {
  failureRecorder,
  type ReleaseCheckFailure,
} from './music-player-release-public-result.ts';

/**
 Repository path of the help page the app opens for a folder it cannot write to, which
 `package/music-player/desktop-app/src/folder_write_notice.rs` names as `HELP_PAGE_PATH`.
 */
export const HELP_PAGE_PATH = 'package/music-player/help/music-in-a-folder-the-player-cannot-write-to.md';

/**
 The package's READMEs that a release tag must carry.
 */
export const README_PATHS = [
  'package/music-player/README.md',
  'package/music-player/desktop-app/README.md',
  'package/music-player/android-app/README.md',
] as const;

/**
 Every file at the release tag this check asks for, with the name of what it is.

 @param version - Product version whose changelog entry belongs to the release

 @returns The tag's page paths and a plain description of each

 @example
 ```ts
 const pages = tagPagePaths('0.2.0');
 ```
 */
export function tagPagePaths(version: string,): readonly {
  readonly path: string;
  readonly description: string;
}[] {
  return [
    {
      path: HELP_PAGE_PATH,
      description: 'the help page the app opens for a folder it cannot write to',
    },
    ...README_PATHS.map(function readme(path: string,) {
      return {
        path,
        description: `the README ${path}`,
      };
    },),
    {
      path: `package/music-player/changelog/${version}.md`,
      description: `the changelog entry ${version}`,
    },
  ];
}

/**
 Asks every tag page for HTTP 200 and records a failure naming each that did not answer.

 @param repo - Repository in `owner/name` form

 @param tag - Release tag, such as `music-player-v0.2.0`

 @param version - Product version the tag names

 @param workDir - Scratch folder for response bodies the probe discards

 @param failures - Failure list the check collects into

 @example
 ```ts
 await checkTagPages({ repo, tag, version, workDir, failures });
 ```
 */
export async function checkTagPages(
  {
    repo,
    tag,
    version,
    workDir,
    failures,
  }: {
    readonly repo: string;
    readonly tag: string;
    readonly version: string;
    readonly workDir: string;
    readonly failures: ReleaseCheckFailure[];
  },
): Promise<void> {
  /**
   Records failures for this check.
   */
  const recordFailure = failureRecorder(failures,);
  /**
   File the probe writes each body into, replaced for every page.
   */
  const scratchFile = join(
    workDir,
    'page-probe',
  );
  for (const page of tagPagePaths(version,)) {
    /**
     Address at the tag, built as the app builds the help address.
     */
    const url = `https://github.com/${repo}/blob/${tag}/${page.path}`;
    /**
     The HTTP probe's answer.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- pages are asked one at a time so a failure names its own address.
    const answer = await probeHttp({
      url,
      scratchFile,
      cwd: workDir,
    },);
    if ((answer.httpStatus !== HTTP_OK_STATUS) || (answer.exitStatus !== 0)) {
      recordFailure(`At tag ${tag}, ${page.description} answered HTTP ${String(answer.httpStatus,)} instead of 200: ${url}. The tag must contain ${page.path} for this address to work.`,);
      continue;
    }
    say(`HTTP ${String(answer.httpStatus,)} ${page.path}`,);
  }
}
