/**
 The sign-in at Google without a key, and what a leg decides about its rented machines.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  afterAMachine,
  googleSignInConfigurationOf,
  isSafeInACommandLine,
  MACHINE_GONE_STATUS,
  MOST_MACHINES,
  valuesOfRunnerFile,
} from '../dist/final/node/ci-rented-machine-testing.mjs';

/**
 A provider as Google names one.
 */
const PROVIDER = 'projects/1/locations/global/workloadIdentityPools/pool/providers/provider';

await describe({
  name: '',
  children: [
    describe({
      name: googleSignInConfigurationOf.name,
      children: [
        it({
          name: 'asks GitHub for a note to Google and keeps what its address already asked',
          fn: async () => {
            const { credential_source: source, } = googleSignInConfigurationOf({
              provider: PROVIDER,
              account: 'account@example.com',
              requestUrl: 'https://github.example/token?api-version=2',
              requestToken: 'asks',
            },);
            const url = new URL(source.url,);
            expect(url.searchParams.get('api-version',),).toBe('2',);
            expect(url.searchParams.get('audience',),).toBe(`https://iam.googleapis.com/${PROVIDER}`,);
            expect(source.headers.Authorization,).toBe('Bearer asks',);
          },
        },),
        it({
          name: 'becomes the named account and holds no key',
          fn: async () => {
            const configuration = googleSignInConfigurationOf({
              provider: PROVIDER,
              account: 'account@example.com',
              requestUrl: 'https://github.example/token',
              requestToken: 'asks',
            },);
            expect(configuration.audience,).toBe(`//iam.googleapis.com/${PROVIDER}`,);
            expect(configuration.service_account_impersonation_url,).toContain('/account@example.com:generateAccessToken',);
            expect(JSON.stringify(configuration,),).not.toContain('private_key',);
          },
        },),
      ],
    },),
    describe({
      name: isSafeInACommandLine.name,
      children: [
        it({
          name: 'takes package folders and a shard',
          fn: async () => {
            expect(isSafeInACommandLine('package/fy/cli-rust package/mvm/cli',),).toBe(true,);
            expect(isSafeInACommandLine('1/2',),).toBe(true,);
          },
        },),
        ...["package/a'; id; '", 'package/$(id)', 'package/a\nid', 'package/a;id', 'package/`id`', '',]
          .map(function refused(value,) {
            return it({
              name: `refuses ${JSON.stringify(value,)}`,
              fn: async () => {
                expect(isSafeInACommandLine(value,),).toBe(false,);
              },
            },);
          },),
      ],
    },),
    describe({
      name: afterAMachine.name,
      children: [
        it({
          name: 'keeps the status of tests that ended, green or red',
          fn: async () => {
            expect(afterAMachine({
              status: 0,
              machine: 1,
            },),).toBe('ended',);
            expect(afterAMachine({
              status: 1,
              machine: MOST_MACHINES,
            },),).toBe('ended',);
          },
        },),
        it({
          name: 'rents the next machine until the last one is gone too',
          fn: async () => {
            expect(afterAMachine({
              status: MACHINE_GONE_STATUS,
              machine: MOST_MACHINES - 1,
            },),).toBe('rent-the-next',);
            expect(afterAMachine({
              status: MACHINE_GONE_STATUS,
              machine: MOST_MACHINES,
            },),).toBe('give-up',);
          },
        },),
      ],
    },),
    describe({
      name: valuesOfRunnerFile.name,
      children: [
        it({
          name: 'keeps a value with spaces and equals signs whole, and the last of two',
          fn: async () => {
            expect(valuesOfRunnerFile('tools=nextest pwsh\nflag=a=b\n\ntools=nextest\n',),).toEqual({
              tools: 'nextest',
              flag: 'a=b',
            },);
          },
        },),
        it({
          name: 'refuses a value over several lines instead of cutting it',
          fn: async () => {
            expect(function readSeveral() {
              valuesOfRunnerFile('note<<END\nfirst\nEND\n',);
            },).toThrow('over several lines',);
          },
        },),
      ],
    },),
  ],
},);
