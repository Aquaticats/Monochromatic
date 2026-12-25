/**
 Unit tests for the backend registry: kind resolution, the pure platform
 guard, and lazy selection. No network or filesystem.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  BACKENDS,
  BACKEND_ENV_VAR,
  isBackendAvailable,
  resolveBackendKind,
  RETIRED_LOCAL_BEAM_GCLOUD_BACKEND_KIND,
  selectBackend,
} from '../../dist/final/node/index.mjs';
import * as mvmPackage from '../../dist/final/node/index.mjs';

/**
 The flag a command names its backend on, written as a person types it.
 
 Spelled here rather than read from the package: the words of the refusal are what these cases
 are about, and a package that stopped exporting the flag would otherwise stop the file loading
 instead of failing a claim.
 */
const BACKEND_FLAG = '--backend';

/**
 Sets an env var for the duration of a `using` scope, restoring it after.
 */
function withEnv(key: string, value?: string,): Disposable {
  const prior = process.env[key];
  if (value === undefined) {
    Reflect.deleteProperty(process.env, key,);
  }
  else {
    process.env[key] = value;
  }
  return {
    [Symbol.dispose]() {
      if (prior === undefined) {
        Reflect.deleteProperty(process.env, key,);
      }
      else {
        process.env[key] = prior;
      }
    },
  };
}

/**
 Overrides `process.platform` for the duration of a `using` scope.
 */
function withPlatform(platform: string,): Disposable {
  const original = Object.getOwnPropertyDescriptor(process, 'platform',);
  Object.defineProperty(process, 'platform', { configurable: true, value: platform, },);
  return {
    [Symbol.dispose]() {
      if (original !== undefined) {
        Object.defineProperty(process, 'platform', original,);
      }
    },
  };
}

await describe({
  name: 'hetzner backend registry',
  concurrency: 1,
  children: [
    it({
      name: 'resolveBackendKind refuses a command that names no backend',
      fn: async () => {
        using _env = withEnv(BACKEND_ENV_VAR, undefined,);
        expect(() => resolveBackendKind(),).toThrow('no backend named',);
      },
    },),
    it({
      name: 'the refusal names both ways of naming a backend and every kind there is',
      fn: async () => {
        using _env = withEnv(BACKEND_ENV_VAR, undefined,);
        /**
         What the refusal said, read once, so each claim below rests on the words a person
         reads rather than on a second call.
         */
        let said = '';
        try {
          resolveBackendKind();
        }
        catch (caught) {
          said = String(caught,);
        }
        expect(said,).toContain(BACKEND_ENV_VAR,);
        expect(said,).toContain(BACKEND_FLAG,);
        for (const kind of Object.keys(BACKENDS,)) {
          expect(said,).toContain(kind,);
        }
      },
    },),
    it({
      name: 'resolveBackendKind refuses an empty flag and an empty variable alike',
      fn: async () => {
        using _env = withEnv(BACKEND_ENV_VAR, '',);
        expect(() => resolveBackendKind('',),).toThrow('no backend named',);
      },
    },),
    it({
      name: 'resolveBackendKind declares no default kind of its own',
      fn: async () => {
        // A command that names nothing must be refused rather than filled in, so the module
        // holds no fallback kind a future call site could reach for.
        using _env = withEnv(BACKEND_ENV_VAR, undefined,);
        expect(() => resolveBackendKind(),).toThrow('no backend named',);
        expect(Object.hasOwn(mvmPackage, 'DEFAULT_BACKEND_KIND',),).toBe(false,);
      },
    },),
    it({
      name: 'resolveBackendKind returns the explicit kind',
      fn: async () => {
        using _env = withEnv('MVM_BACKEND', undefined,);
        expect(resolveBackendKind('hetzner',),).toBe('hetzner',);
        expect(resolveBackendKind('libvirt',),).toBe('libvirt',);
      },
    },),
    it({
      name: 'resolveBackendKind falls through an empty flag to MVM_BACKEND',
      fn: async () => {
        using _env = withEnv('MVM_BACKEND', 'hetzner',);
        expect(resolveBackendKind('',),).toBe('hetzner',);
      },
    },),
    it({
      name: 'resolveBackendKind lets an explicit flag override the env',
      fn: async () => {
        using _env = withEnv('MVM_BACKEND', 'hetzner',);
        expect(resolveBackendKind('libvirt',),).toBe('libvirt',);
      },
    },),
    it({
      name: 'resolveBackendKind refuses the retired backend word and names auto for the flag, the variable and a tool call',
      fn: async () => {
        using _env = withEnv('MVM_BACKEND', undefined,);
        /**
         Every way the retired word can arrive: the flag, the variable and a tool argument.
         */
        const answers: string[] = [];
        for (const [what, call,] of [
          ['flag', () => resolveBackendKind(RETIRED_LOCAL_BEAM_GCLOUD_BACKEND_KIND,),],
          ['variable', () => {
            using _var = withEnv('MVM_BACKEND', RETIRED_LOCAL_BEAM_GCLOUD_BACKEND_KIND,);
            return resolveBackendKind(undefined,);
          },],
          ['tool argument', () => resolveBackendKind(RETIRED_LOCAL_BEAM_GCLOUD_BACKEND_KIND,),],
        ] as const) {
          try {
            call();
          }
          catch (error: unknown) {
            answers.push(`${what}: ${String(error,)}`,);
          }
        }
        expect(answers,).toHaveLength(3,);
        for (const said of answers) {
          expect(said,).toContain('is now named "auto"',);
          expect(said,).toContain('--backend auto',);
          expect(said,).toContain('MVM_BACKEND=auto',);
          expect(said,).toContain('MCP backend argument',);
        }
      },
    },),
    it({
      name: 'resolveBackendKind throws on an unknown backend',
      fn: async () => {
        using _env = withEnv('MVM_BACKEND', undefined,);
        expect(() => resolveBackendKind('no-such-backend',),).toThrow('unknown backend',);
      },
    },),
    it({
      name: 'isBackendAvailable gates libvirt to linux',
      fn: async () => {
        expect(isBackendAvailable({ kind: 'libvirt', platform: 'linux', },),).toBe(true,);
        expect(isBackendAvailable({ kind: 'libvirt', platform: 'win32', },),).toBe(false,);
        expect(isBackendAvailable({ kind: 'libvirt', platform: 'darwin', },),).toBe(false,);
      },
    },),
    it({
      name: 'isBackendAvailable allows hetzner on every platform',
      fn: async () => {
        expect(isBackendAvailable({ kind: 'hetzner', platform: 'linux', },),).toBe(true,);
        expect(isBackendAvailable({ kind: 'hetzner', platform: 'win32', },),).toBe(true,);
        expect(isBackendAvailable({ kind: 'hetzner', platform: 'darwin', },),).toBe(true,);
      },
    },),
    it({
      name: 'selectBackend loads the hetzner backend on any platform',
      fn: async () => {
        using _platform = withPlatform('win32',);
        const backend = await selectBackend('hetzner',);
        expect(typeof backend.create,).toBe('function',);
        expect(typeof backend.exec,).toBe('function',);
      },
    },),
    it({
      name: 'selectBackend throws for libvirt on a non-linux platform',
      fn: async () => {
        using _platform = withPlatform('win32',);
        expect(() => selectBackend('libvirt',),).toThrow('not available',);
      },
    },),
  ],
},);
