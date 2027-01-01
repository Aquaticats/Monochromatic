import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  preflightPublication,
  type GitHubApiClient,
} from '../dist/final/node/index.mjs';

await describe({
  name: preflightPublication.name,
  children: [
    it({
      name: 'selects title prefix and verified commit source link',
      fn: async () => {
        /**
         Endpoints observed by fake GitHub API.
         */
        const endpoints: string[] = [];
        /**
         Fake API returning absent label and verified commit.
         */
        const api: GitHubApiClient = async (request,) => {
          endpoints.push(request.endpoint,);
          if (request.endpoint.endsWith('/labels/needs-triage',)) {
            return {
              status: 404,
              headers: {},
              body: { message: 'Not Found', },
            };
          }
          return {
            status: 200,
            headers: {},
            body: {
              sha: 'abcdefabcdefabcdefabcdefabcdefabcdefabcd',
            },
          };
        };

        expect(await preflightPublication({
          repository: {
            owner: 'Aquaticat',
            name: 'issues-api',
            url: 'https://github.com/Aquaticat/issues-api',
          },
          resolvedHead: 'abcdefabcdefabcdefabcdefabcdefabcdefabcd',
          api,
        },),).toStrictEqual({
          needsTriageLabel: false,
          sourceLink: {
            repository: 'Aquaticat/issues-api',
            commit: 'abcdefabcdefabcdefabcdefabcdefabcdefabcd',
          },
        },);
        expect(endpoints,).toStrictEqual([
          'repos/Aquaticat/issues-api/labels/needs-triage',
          'repos/Aquaticat/issues-api/commits/abcdefabcdefabcdefabcdefabcdefabcdefabcd',
        ],);
      },
    },),
    it({
      name: 'pins the canonical commit for an uppercase resolved head',
      fn: async () => {
        /**
         Full lowercase commit GitHub answers with for any case spelling.
         */
        const canonical = 'abcdefabcdefabcdefabcdefabcdefabcdefabcd';
        /**
         Fake API returning absent label and GitHub\'s canonical commit.
         */
        const api: GitHubApiClient = async (request,) => {
          if (request.endpoint.endsWith('/labels/needs-triage',)) {
            return {
              status: 404,
              headers: {},
              body: { message: 'Not Found', },
            };
          }
          return {
            status: 200,
            headers: {},
            body: { sha: canonical, },
          };
        };

        expect(await preflightPublication({
          repository: {
            owner: 'Aquaticat',
            name: 'issues-api',
            url: 'https://github.com/Aquaticat/issues-api',
          },
          resolvedHead: canonical.toUpperCase(),
          api,
        },),).toStrictEqual({
          needsTriageLabel: false,
          sourceLink: {
            repository: 'Aquaticat/issues-api',
            commit: canonical,
          },
        },);
      },
    },),
    it({
      name: 'pins the canonical commit for an abbreviated resolved head',
      fn: async () => {
        /**
         Full lowercase commit GitHub resolves the abbreviation to.
         */
        const canonical = 'abcdefabcdefabcdefabcdefabcdefabcdefabcd';
        /**
         Fake API returning absent label and GitHub\'s canonical commit.
         */
        const api: GitHubApiClient = async (request,) => {
          if (request.endpoint.endsWith('/labels/needs-triage',)) {
            return {
              status: 404,
              headers: {},
              body: { message: 'Not Found', },
            };
          }
          return {
            status: 200,
            headers: {},
            body: { sha: canonical, },
          };
        };

        expect(await preflightPublication({
          repository: {
            owner: 'Aquaticat',
            name: 'issues-api',
            url: 'https://github.com/Aquaticat/issues-api',
          },
          resolvedHead: canonical.slice(0, 12,),
          api,
        },),).toStrictEqual({
          needsTriageLabel: false,
          sourceLink: {
            repository: 'Aquaticat/issues-api',
            commit: canonical,
          },
        },);
      },
    },),
    it({
      name: 'leaves a commit whose sha does not match the resolved head unpinned',
      fn: async () => {
        /**
         Fake API returning absent label and a different commit.
         */
        const api: GitHubApiClient = async (request,) => {
          if (request.endpoint.endsWith('/labels/needs-triage',)) {
            return {
              status: 404,
              headers: {},
              body: { message: 'Not Found', },
            };
          }
          return {
            status: 200,
            headers: {},
            body: { sha: '1111111111111111111111111111111111111111', },
          };
        };

        expect(await preflightPublication({
          repository: {
            owner: 'Aquaticat',
            name: 'issues-api',
            url: 'https://github.com/Aquaticat/issues-api',
          },
          resolvedHead: 'abcdefabcdefabcdefabcdefabcdefabcdefabcd',
          api,
        },),).toStrictEqual({ needsTriageLabel: false, },);
      },
    },),
  ],
},);
