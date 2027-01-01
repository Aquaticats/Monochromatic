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
  decisionsOnARentedMachine,
  googleSignInConfigurationOf,
  isSafeInACommandLine,
  MOST_MACHINES,
  PREPARATION_FAILED_STATUS,
  rentalOf,
  RENTED_CHECK_ID,
  RENTED_MATRIX,
  rentedLineOf,
  valuesOfRunnerFile,
} from '../dist/final/node/ci-rented-machine-testing.mjs';

/**
 A provider as Google names one.
 */
const PROVIDER = 'projects/1/locations/global/workloadIdentityPools/pool/providers/provider';

/**
 One check's answer in the plan.

 @param id - the check

 @param run - whether it runs

 @returns the answer

 @example
 ```ts
 decisionOf({ id: 'rust-lint', run: true });
 ```
 */
function decisionOf({
  id,
  run,
}: {
  readonly id: string;
  readonly run: boolean;
},) {
  return {
    id,
    run,
    fail: false,
    start: '',
    record: 'never',
    reason: 'asked for',
    packages: 'package/a/cli',
    matrix: '[]',
  } as const;
}

await describe({
  name: '',
  children: [
    describe({
      name: decisionsOnARentedMachine.name,
      children: [
        it({
          name: 'gives the Rust tests one rented leg and leaves every other check alone',
          fn: async () => {
            const rust = decisionOf({
              id: RENTED_CHECK_ID,
              run: true,
            },);
            const lint = decisionOf({
              id: 'rust-lint',
              run: true,
            },);
            expect(decisionsOnARentedMachine({
              decisions: [rust, lint,],
              rents: true,
            },),).toEqual([
              {
                ...rust,
                matrix: RENTED_MATRIX,
              },
              lint,
            ],);
            expect(rentedLineOf({
              decisions: [rust,],
              rents: true,
            },),).toBe('check-rust-tests-rented=true',);
          },
        },),
        it({
          name: 'rents nothing for a run that does not rent, or whose Rust tests do not run',
          fn: async () => {
            const runs = [decisionOf({
              id: RENTED_CHECK_ID,
              run: true,
            },),];
            expect(decisionsOnARentedMachine({
              decisions: runs,
              rents: false,
            },),).toEqual(runs,);
            expect(rentedLineOf({
              decisions: runs,
              rents: false,
            },),).toBe('check-rust-tests-rented=false',);
            expect(rentedLineOf({
              decisions: [decisionOf({
                id: RENTED_CHECK_ID,
                run: false,
              },),],
              rents: true,
            },),).toBe('check-rust-tests-rented=false',);
          },
        },),
      ],
    },),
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
          name: 'keeps the status of tests that ended, red on the last machine too',
          fn: async () => {
            expect(afterAMachine({
              status: 0,
              tested: true,
              machine: 1,
            },),).toBe('ended',);
            expect(afterAMachine({
              status: 1,
              tested: true,
              machine: 1,
            },),).toBe('ended',);
            expect(afterAMachine({
              status: 1,
              tested: true,
              machine: MOST_MACHINES,
            },),).toBe('ended',);
          },
        },),
        it({
          name: 'rents no second machine for crates the first one could not be prepared for',
          fn: async () => {
            expect(afterAMachine({
              status: PREPARATION_FAILED_STATUS,
              tested: false,
              machine: 1,
            },),).toBe('cannot-be-prepared',);
          },
        },),
        it({
          name: 'rents the next machine when one brought no result, until the last one brought none either',
          fn: async () => {
            expect(afterAMachine({
              status: 1,
              tested: false,
              machine: MOST_MACHINES - 1,
            },),).toBe('rent-the-next',);
            expect(afterAMachine({
              status: 1,
              tested: false,
              machine: MOST_MACHINES,
            },),).toBe('give-up',);
          },
        },),
      ],
    },),
    describe({
      name: rentalOf.name,
      children: [
        it({
          name: 'takes spot machines first and one nobody takes back last',
          fn: async () => {
            expect(rentalOf(1,),).toBe('spot',);
            expect(rentalOf(MOST_MACHINES - 1,),).toBe('spot',);
            expect(rentalOf(MOST_MACHINES,),).toBe('on-demand',);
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
