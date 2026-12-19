/**
 Tests for resolving the toml-test release across GitHub's release API.

 The conformance runner authenticates the public release lookup when the
 environment carries a token, and a refusal names its status, likely cause,
 and fixes without ever printing the token.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  resolveRunnerBinary,
} from './runner-release.ts';

//region Fixtures and helpers

/**
 Environment variable names carrying the optional GitHub token.
 */
const TOKEN_VARIABLE_NAMES = ['GH_TOKEN', 'GITHUB_TOKEN',] as const;

/**
 One token-bearing environment variable name.
 */
type TokenVariableName = typeof TOKEN_VARIABLE_NAMES[number];

/**
 Stand-in token value used to assert the header and redaction.
 */
const FIXTURE_TOKEN = 'fixture-github-token-for-runner-release-tests';

/**
 Optional token environment values for one test.
 */
type TokenEnvironment = {
  readonly GH_TOKEN?: string;
  readonly GITHUB_TOKEN?: string;
};

/**
 Set one named token environment variable.

 @param name - token variable to set

 @param value - non-blank value to store
 */
function setTokenVariable({
  name,
  value,
}: {
  readonly name: TokenVariableName;
  readonly value: string;
},): void {
  if (name === 'GH_TOKEN') process.env.GH_TOKEN = value;
  else process.env.GITHUB_TOKEN = value;
}

/**
 Apply the named token environment values and return a disposer restoring the
 ambient values.

 @param values - token variables to set; absent names are deleted

 @returns disposable restoring the ambient token environment

 @example
 ```ts
 using environment = tokenEnvironmentOf({ values: { GH_TOKEN: FIXTURE_TOKEN }, });
 ```
 */
function tokenEnvironmentOf({ values, }: { readonly values: TokenEnvironment; },): Disposable {
  /**
   Ambient token values to restore after the test.
   */
  const previous = new Map<TokenVariableName, string>();
  /**
   Token variables absent from the ambient environment.
   */
  const absent = new Set<TokenVariableName>();
  for (const name of TOKEN_VARIABLE_NAMES) {
    /**
     Ambient value of this token variable before the test changes it.
     */
    const ambient = name === 'GH_TOKEN' ? process.env.GH_TOKEN : process.env.GITHUB_TOKEN;
    if (ambient === undefined) absent.add(name,);
    else previous.set(name, ambient,);
    /**
     Value the test wants this token variable to hold.
     */
    const value = values[name];
    if (value === undefined) Reflect.deleteProperty(process.env, name,);
    else setTokenVariable({ name, value, },);
  }
  return {
    [Symbol.dispose]() {
      for (const name of TOKEN_VARIABLE_NAMES) {
        if (absent.has(name,)) {
          Reflect.deleteProperty(process.env, name,);
          continue;
        }
        /**
         Ambient value that stood before the test changed it.
         */
        const value = previous.get(name,);
        if (value !== undefined) setTokenVariable({ name, value, },);
      }
    },
  };
}

/**
 Resolve the runner and return the error it throws.

 @returns thrown error

 @throws When the resolver unexpectedly succeeds
 */
async function rejectionOfResolve(): Promise<Error> {
  try {
    await resolveRunnerBinary();
  }
  catch (error) {
    return Error.isError(error,) ? error : new Error(String(error,),);
  }
  throw new Error('expected resolveRunnerBinary to reject',);
}

//endregion Fixtures and helpers

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: 'release API authentication',
      children: [
        it({
          name: 'sends GH_TOKEN as a bearer authorization header',
          fn: async (ctx,) => {
            /**
             Stubbed release API response stub.
             */
            const request = ctx.sinon.stub(globalThis, 'fetch',)
              .callsFake(async function refusal() {
                return new Response(null, { status: 403, },);
              },);
            using _environment = tokenEnvironmentOf({ values: { GH_TOKEN: FIXTURE_TOKEN, }, });
            await rejectionOfResolve();
            expect(new Headers(request.firstCall.args[1]?.headers,).get('authorization',),)
              .toBe(`Bearer ${FIXTURE_TOKEN}`,);
          },
        },),
        it({
          name: 'falls back to GITHUB_TOKEN when GH_TOKEN is blank',
          fn: async (ctx,) => {
            /**
             Stubbed release API response stub.
             */
            const request = ctx.sinon.stub(globalThis, 'fetch',)
              .callsFake(async function refusal() {
                return new Response(null, { status: 403, },);
              },);
            using _environment = tokenEnvironmentOf({
              values: {
                GH_TOKEN: '   ',
                GITHUB_TOKEN: FIXTURE_TOKEN,
              },
            },);
            await rejectionOfResolve();
            expect(new Headers(request.firstCall.args[1]?.headers,).get('authorization',),)
              .toBe(`Bearer ${FIXTURE_TOKEN}`,);
          },
        },),
      ],
    },),
    describe({
      name: 'release API refusal diagnostics',
      children: [
        it({
          name: 'names an unauthenticated rate limit with its fixes',
          fn: async (ctx,) => {
            ctx.sinon.stub(globalThis, 'fetch',)
              .callsFake(async function refusal() {
                return new Response(null, { status: 403, },);
              },);
            using _environment = tokenEnvironmentOf({ values: {}, });
            /**
             Diagnostic from the refused unauthenticated request.
             */
            const error = await rejectionOfResolve();
            expect(error.message,)
              .toContain('403',);
            expect(error.message,)
              .toContain('unauthenticated',);
            expect(error.message,)
              .toContain('rate limit',);
            expect(error.message,)
              .toContain('GH_TOKEN',);
            expect(error.message,)
              .toContain('GITHUB_TOKEN',);
            expect(error.message,)
              .toContain('wait',);
          },
        },),
        it({
          name: 'names an authenticated rate limit with its fixes and no token value',
          fn: async (ctx,) => {
            ctx.sinon.stub(globalThis, 'fetch',)
              .callsFake(async function refusal() {
                return new Response(null, { status: 429, },);
              },);
            using _environment = tokenEnvironmentOf({ values: { GH_TOKEN: FIXTURE_TOKEN, }, });
            /**
             Diagnostic from the refused authenticated request.
             */
            const error = await rejectionOfResolve();
            expect(error.message,)
              .toContain('429',);
            expect(error.message,)
              .toContain('token',);
            expect(error.message,)
              .toContain('rate limit',);
            expect(error.message,)
              .toContain('wait',);
            expect(error.message,)
              .not.toContain(FIXTURE_TOKEN,);
          },
        },),
        it({
          name: 'names another client refusal with its likely cause and fixes',
          fn: async (ctx,) => {
            ctx.sinon.stub(globalThis, 'fetch',)
              .callsFake(async function refusal() {
                return new Response(null, { status: 404, },);
              },);
            using _environment = tokenEnvironmentOf({ values: {}, });
            /**
             Diagnostic from the refused release lookup.
             */
            const error = await rejectionOfResolve();
            expect(error.message,)
              .toContain('404',);
            expect(error.message,)
              .toContain('release',);
            expect(error.message,)
              .toContain('GH_TOKEN',);
          },
        },),
        it({
          name: 'names a server failure with retry guidance',
          fn: async (ctx,) => {
            ctx.sinon.stub(globalThis, 'fetch',)
              .callsFake(async function refusal() {
                return new Response(null, { status: 503, },);
              },);
            using _environment = tokenEnvironmentOf({ values: {}, });
            /**
             Diagnostic from the failed release lookup.
             */
            const error = await rejectionOfResolve();
            expect(error.message,)
              .toContain('503',);
            expect(error.message,)
              .toContain('retry',);
          },
        },),
      ],
    },),
  ],
},);
