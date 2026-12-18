// environment for inspect-language-confinement.
import { join } from 'node:path';
import {
  cp,
  mkdir
} from 'node:fs/promises';
import { pathExists } from './async-file-system.ts';
import {
  createServer,
  type Server
} from 'node:net';
import {
  base,
  realHome
} from './inspect-language-confinement.fixtures.ts';
import {
  snapshot,
  type SnapshotEntry
} from './inspect-language-confinement.observation-helpers.ts';
/**
 region environment: a disposable home, application state in a disposable cache, the real toolchains read-only.
 */
export const home: string = join(
  base,
  'home'
);
(await mkdir(
  join(
    home,
    '.cargo'
  ),
  { recursive: true }
));
(await mkdir(join(
  home,
  '.cache'
)));
(await mkdir(join(
  home,
  '.npm'
)));
if ((await pathExists(join(
  realHome,
  '.cargo',
  'config.toml'
)))) (await cp(
  join(
    realHome,
    '.cargo',
    'config.toml'
  ),
  join(
    home,
    '.cargo',
    'config.toml'
  )
));
/**
 The outside value.
 */
export const outside: string = join(
  base,
  'outside'
);
(await mkdir(outside));
/**
 The environment value.
 */
export const environment: {
  HOME: string;
  CARGO_HOME: string;
  RUSTUP_HOME: string;
  XDG_CACHE_HOME: string
} = {
  ...process.env,
  HOME: home,
  CARGO_HOME: join(
    home,
    '.cargo'
  ),
  RUSTUP_HOME: process.env
    .RUSTUP_HOME
    ?? join(
      realHome,
      '.rustup'
    ),
  XDG_CACHE_HOME: join(
    base,
    'app-cache'
  ),
};
/**
 The home before value.
 */
export const homeBefore: Record<string, SnapshotEntry> = await snapshot(home);
/**
 A loopback listener: reachable without a network namespace, unreachable with one.
 */
export const listener: Server = createServer(function socketCallback(socket) {
  socket.destroy(); 
});
/**
 The listener ready promise.
 */
const listenerReady = Promise.withResolvers<void>();
listener.listen(
  0,
  '127.0.0.1',
  function listenerListening() { listenerReady.resolve(); }
);
await listenerReady.promise;
/**
 The address value.
 */
const address = listener.address();
if ((address === null) || ((typeof address) === 'string')) throw new Error('The loopback listener has no port');
/**
 The anonymous value.
 */
export const port: number = address.port;
// endregion
