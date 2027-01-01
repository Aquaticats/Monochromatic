/**
 Tests parsing `owner/repo` from a GitHub remote URL.

 Repository names on GitHub may contain dots, such as `next.js`, and the parser
 must keep those dots while still stripping a trailing `.git` suffix.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  ABSENT,
  githubSlugFromRemoteUrl,
} from '../../dist/final/node/index.mjs';

/**
 URL forms the parser must read, with the slug each yields.
 */
const SLUG_CASES = [
  {
    url: 'git@github.com:owner/next.js.git',
    expected: 'owner/next.js',
    reason: 'an SSH remote whose repository name contains a dot and a .git suffix',
  },
  {
    url: 'https://github.com/owner/next.js',
    expected: 'owner/next.js',
    reason: 'an HTTPS remote whose repository name contains a dot',
  },
  {
    url: 'https://github.com/my.org/site.js.git',
    expected: 'my.org/site.js',
    reason: 'dots in both owner and repository names',
  },
  {
    url: 'git@github.com:Aquaticat/Monochromatic.git',
    expected: 'Aquaticat/Monochromatic',
    reason: 'an ordinary repository name with a .git suffix',
  },
  {
    url: 'https://github.com/owner/repo',
    expected: 'owner/repo',
    reason: 'an ordinary HTTPS remote without a .git suffix',
  },
  {
    url: 'https://notgithub.com/owner/repo.git',
    expected: 'owner/repo',
    reason: 'a host whose name ends in github.com, which the unanchored old pattern accepted',
  },
  {
    url: 'git@github.com:owner/😀.js',
    expected: 'owner/😀.js',
    reason: 'an astral character in the repository name',
  },
  {
    url: 'git@github.com:owner/.git',
    expected: 'owner/.git',
    reason: 'a repository segment that is only .git, which cannot be stripped to nothing',
  },
  {
    url: 'github.com:a/b github.com:c/d',
    expected: 'c/d',
    reason: 'several GitHub markers, where only the last leaves one slash before the end',
  },
  {
    url: 'github.com:owner/repo.git\n',
    expected: 'owner/repo.git\n',
    reason: 'a trailing line terminator, which the old end anchor kept in the slug',
  },
] as const;

/**
 URL forms the parser must treat as absent.
 */
const ABSENT_SLUG_CASES = [
  {
    url: 'https://example.invalid/owner/repo.git',
    reason: 'a remote outside github.com',
  },
  {
    url: 'https://github.com:443/owner/repo',
    reason: 'an HTTPS port between the host and the path',
  },
  {
    url: '',
    reason: 'empty text',
  },
] as const;

await describe({
  name: githubSlugFromRemoteUrl.name,
  children: [
    ...SLUG_CASES.map(function slugCase({ url, expected, reason, },) {
      return it({
        name: `reads ${expected} from ${JSON.stringify(url,)} (${reason})`,
        fn: async function readsSlug(): Promise<void> {
          expect(githubSlugFromRemoteUrl(url,),).toBe(expected,);
        },
      },);
    },),
    ...ABSENT_SLUG_CASES.map(function absentCase({ url, reason, },) {
      return it({
        name: `returns absent for ${JSON.stringify(url,)} (${reason})`,
        fn: async function absentSlug(): Promise<void> {
          expect(githubSlugFromRemoteUrl(url,),).toBe(ABSENT,);
        },
      },);
    },),
  ],
},);
