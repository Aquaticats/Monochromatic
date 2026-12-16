/**
 What a Hetzner create and clone share: the ownership labels every mvm-created
 resource carries, the public IPv4 a server is reached on, and creating a server
 while advancing through the location fallback list when a location is out of
 stock.

 `lifecycle.ts` reads these for both the create and the clone.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { HetznerApiError, } from './api.ts';
import { createServer, } from './api-resources.ts';
import {
  MVM_LABEL_KEY,
  MVM_LABEL_VALUE,
} from './config.ts';
import type {
  HetznerAction,
  HetznerServer,
} from './types.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Shared helpers

//region Shared helpers

/**
 Hetzner error code returned when a server type is out of stock or not offered
 in a location.
 */
const OUT_OF_STOCK_CODE = 'resource_unavailable';

/**
 Created-server result paired with its boot action.
 */
export type Provisioned = {
  readonly server: HetznerServer;
  readonly action: HetznerAction;
};

/**
 Tagged-logger surface used by the helpers below.
 */
export type RunLogger = {
  readonly debug: (msg: string,) => void;
  readonly info: (msg: string,) => void;
};

/**
 Labels applied to every mvm-created Hetzner resource.
 
 @returns ownership labels including the OS marker
 
 @example
 ```ts
 mvmLabels(); // { mvm: 'true', 'mvm-os': 'linux' }
 ```
 */
export function mvmLabels(): Readonly<Record<string, string>> {
  return {
    [MVM_LABEL_KEY]: MVM_LABEL_VALUE,
    'mvm-os': 'linux',
  };
}

/**
 Extracts the public IPv4 of a server or throws when none is attached.
 
 @param server - server resource
 
 @returns public IPv4 address
 
 @throws Error when the server has no usable public IPv4
 
 @example
 ```ts
 const ip = ipv4OrThrow(server);
 ```
 */
export function ipv4OrThrow(server: HetznerServer,): string {
  /**
   Public IPv4 of the server, when one is attached.
   */
  const ip = server.public_net
    .ipv4
    ?.ip;
  if ((ip === undefined) || (ip === '')) {
    throw new Error(`server ${server.name} has no public IPv4`,);
  }
  return ip;
}

/**
 Creates a server, advancing through the location fallback list when a
 location is out of stock.
 
 @param image - image slug or numeric snapshot id to boot from
 
 @param fullName - full server name including the mvm- prefix
 
 @param locations - ordered location fallback list
 
 @param rl - logger for progress and fallback messages
 
 @param serverType - server type slug
 
 @param sshKeyId - SSH key id to inject
 
 @returns the created server and its boot action
 
 @throws Error when every location is out of stock ({@link HetznerApiError} instances with other codes propagate)
 
 @example
 ```ts
 const created = await createWithFallback({ fullName: 'mvm-dev', image: 'ubuntu-24.04', serverType: 'cx22', sshKeyId: 1, locations: ['fsn1', 'nbg1'], rl });
 ```
 */
export async function createWithFallback(
  {
    image,
    fullName,
    locations,
    rl,
    serverType,
    sshKeyId,
  }: {
    readonly image: number | string;
    readonly fullName: string;
    readonly locations: readonly string[];
    readonly rl: RunLogger;
    readonly serverType: string;
    readonly sshKeyId: number;
  },
): Promise<Provisioned> {
  for (const location of locations) {
    rl.info(`creating ${fullName} (${serverType}, image ${String(image,)}) in ${location}`,);
    try {
      // oxlint-disable-next-line no-await-in-loop -- sequential so out-of-stock can fall through to the next location
      return await createServer({
        image,
        labels: mvmLabels(),
        location,
        name: fullName,
        serverType,
        sshKeyId,
      },);
    }
    catch (error: unknown) {
      if ((error instanceof HetznerApiError) && (error.code === OUT_OF_STOCK_CODE)) {
        rl.info(`${location} unavailable (${error.code}), trying next location`,);
        continue;
      }
      throw error;
    }
  }
  throw new Error(
    `no capacity for ${serverType} in any of: ${locations.join(', ',)} (all out of stock)`,
  );
}

//endregion Shared helpers
