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
] as const;

await describe({
  name: githubSlugFromRemoteUrl.name,
  children: [
    ...SLUG_CASES.map(function slugCase({ url, expected, reason, },) {
      return it({
        name: `reads ${expected} from ${url} (${reason})`,
        fn: async function readsSlug(): Promise<void> {
          expect(githubSlugFromRemoteUrl(url,),).toBe(expected,);
        },
      },);
    },),
    it({
      name: 'treats a non-GitHub remote as absent',
      fn: async function nonGithubIsAbsent(): Promise<void> {
        expect(githubSlugFromRemoteUrl('https://example.invalid/owner/repo.git',),).toBe(ABSENT,);
      },
    },),
  ],
},);
