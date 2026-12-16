/**
 Unit tests for the location-fallback creation path against a stubbed
 `fetch`: a 412 `resource_unavailable` advances to the next location, and an
 all-locations-out-of-stock run throws a clear error. No real provisioning.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  BACKENDS,
  createWithFallback,
  hetznerClone,
} from '../../../dist/final/node/index.mjs';

/**
 One recorded fetch invocation.
 */
type Call = {
  readonly url: string;
  readonly body: unknown;
};

/**
 Sets HCLOUD_TOKEN for a `using` scope so requireToken passes, restoring after.
 */
function withToken(): Disposable {
  const prior = process.env.HCLOUD_TOKEN;
  process.env.HCLOUD_TOKEN = 'tok-test';
  return {
    [Symbol.dispose]() {
      if (prior === undefined) {
        delete process.env.HCLOUD_TOKEN;
      }
      else {
        process.env.HCLOUD_TOKEN = prior;
      }
    },
  };
}

/**
 Builds a JSON Response for the stub.
 */
function jsonResponse(body: unknown, status = 200,): Response {
  return Response.json(body, { status, },);
}

/**
 Serves queued responses in order, recording each call; restores on dispose.
 */
function installQueue(responses: Response[],): Disposable & { readonly calls: Call[] } {
  const calls: Call[] = [];
  const original = globalThis.fetch;
  globalThis.fetch = (async function stubFetch(input: unknown, init?: RequestInit,) {
    const rawBody = init?.body;
    calls.push({
      url: String(input,),
      body: ((typeof rawBody) === 'string') ? JSON.parse(rawBody,) : undefined,
    },);
    return responses.shift() ?? jsonResponse({ error: { code: 'x', message: 'unexpected call', }, }, 500,);
  }) as unknown as typeof fetch;
  return {
    calls,
    [Symbol.dispose]() {
      globalThis.fetch = original;
    },
  };
}

/**
 No-op logger satisfying the helper's logger surface.
 */
const RL = {
  debug() {},
  info() {},
};

/**
 412 out-of-stock response.
 */
function outOfStock(): Response {
  return jsonResponse({ error: { code: 'resource_unavailable', message: 'no stock', }, }, 412,);
}

await describe({
  name: 'hetzner createWithFallback',
  concurrency: 1,
  children: [
    it({
      name: 'advances to the next location on a 412 and succeeds there',
      fn: async () => {
        using _t = withToken();
        using mock = installQueue([
          outOfStock(),
          jsonResponse({
            server: { id: 1, name: 'mvm-x', status: 'running', public_net: { ipv4: { ip: '203.0.113.7', }, }, labels: {}, },
            action: { id: 9, status: 'running', },
          },),
        ],);
        const result = await createWithFallback({
          image: 'ubuntu-24.04',
          fullName: 'mvm-x',
          locations: ['fsn1', 'nbg1',],
          rl: RL,
          serverType: 'cx22',
          sshKeyId: 1,
        },);
        expect(result.server.id,).toBe(1,);
        expect(mock.calls.length,).toBe(2,);
        const [, second] = mock.calls;
        if (second === undefined) {
          throw new Error('expected a second create call',);
        }
        expect((second.body as { location: string, }).location,).toBe('nbg1',);
      },
    },),
    it({
      name: 'throws a clear error when every location is out of stock',
      fn: async () => {
        using _t = withToken();
        using _mock = installQueue([
          outOfStock(),
          outOfStock(),
        ],);
        await expect(createWithFallback({
          image: 'ubuntu-24.04',
          fullName: 'mvm-x',
          locations: ['fsn1', 'nbg1',],
          rl: RL,
          serverType: 'cx22',
          sshKeyId: 1,
        },),).rejects.toThrow('no capacity',);
      },
    },),
  ],
},);

await describe({
  name: 'hetzner create and clone asking for no network device',
  concurrency: 1,
  children: [
    it({
      name: 'a create is refused before a server request, naming the backend whose machine always has an interface',
      fn: async () => {
        using _t = withToken();
        using mock = installQueue([],);
        /**
         The backend the registry assembles, which is where `hetznerCreate` reaches a
         caller: this file's create goes through it rather than through an export the
         package's entry does not need.
         */
        const backend = await BACKENDS.hetzner.load();
        /**
         The refusal this call threw, when it threw one.
         */
        let caught: unknown;
        try {
          await backend.create({
            name: 'quiet',
            network: 'none',
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        /**
         What the refusal says: the backend, why its machine cannot lack an
         interface, and the backend that can.
         */
        const message = caughtValueText(caught,);
        expect(message,).toContain('machine on the hetzner backend is an instance the provider starts with a network interface',);
        expect(message,).toContain('--backend libvirt',);
        // Refused before the SSH key or a server request, so nothing was created or billed.
        expect(mock.calls,).toHaveLength(0,);
      },
    },),
    it({
      name: 'a clone is refused before the source is snapshot',
      fn: async () => {
        using _t = withToken();
        using mock = installQueue([],);
        /**
         The refusal this call threw, when it threw one.
         */
        let caught: unknown;
        try {
          await hetznerClone({
            destination: 'dev-02',
            network: 'none',
            source: 'dev-01',
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        const message = caughtValueText(caught,);
        expect(message,).toContain('machine on the hetzner backend is an instance the provider starts with a network interface',);
        expect(mock.calls,).toHaveLength(0,);
      },
    },),
  ],
},);
