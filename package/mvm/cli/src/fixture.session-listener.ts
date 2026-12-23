/**
 A private Unix socket for the CLI's hard-link and lifetime checks. The two
 stand-ins model the listener and the user manager independently so a test can
 leave the unit active with a missing or different main process.

 @module
 */

import { once, } from 'node:events';
import { mkdir, } from 'node:fs/promises';
import {
  createServer,
  type Server,
} from 'node:net';
import { join, } from 'node:path';

/**
 Bind the disposable listener used by this test's virsh.

 @param home - runtime directory private to one CLI test

 @returns listener for the sandbox to close

 @example
 ```ts
 await using server = await listenForFixtureGuest(sandbox.home,);
 ```
 */
export async function listenForFixtureGuest(home: string,): Promise<Server> {
  /**
   The fake daemon uses the same relative socket path as virtqemud.
   */
  const folder = join(
    home,
    'libvirt',
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   The harness owns the listening socket through the test's lifetime.
   */
  const server = createServer();
  server.listen(join(
    folder,
    'virtqemud-sock',
  ),);
  await once(
    server,
    'listening',
  );
  return server;
}

/**
 What the test's ss reports. The inode comes from the live socket.
 */
export const fixtureSocketListing: string = [
  'const { statSync } = require("node:fs");',
  'const path = process.env.XDG_RUNTIME_DIR + "/libvirt/virtqemud-sock";',
  'const placement = process.env.MVM_FIXTURE_PLACEMENT;',
  'const pid = process.ppid;',
  'const noOwner = placement === "no-owner" || placement === "no-owner-wrong-inode" || process.env.MVM_FIXTURE_NO_OWNER === "1";',
  String.raw`const owner = noOwner ? "" : "users:((\"virtqemud\",pid=" + pid + ",fd=9))";`,
  'const wrongInode = placement === "wrong-inode" || placement === "no-owner-wrong-inode";',
  'const inode = statSync(path).ino + (wrongInode ? 1 : 0);',
  'const row = "u_str LISTEN 0 1000 " + path + " 345357338 * 0 " + owner + " <-> ino:" + inode + " dev:0/59 peers:";',
  'console.log(row);',
  'if (placement === "ambiguous") console.log(row);',
].join('\n',);

/**
 An unrelated scope and a loaded unit with no daemon each answer the query.
 */
export const fixtureUnitProperties: string = [
  'const { readFileSync } = require("node:fs");',
  'const placement = process.env.MVM_FIXTURE_PLACEMENT;',
  'const reportedPid = process.env.MVM_FIXTURE_UNIT_PID || String(process.ppid);',
  String.raw`const row = readFileSync("/proc/" + reportedPid + "/cgroup", "utf8").split("\n").find(line => line.startsWith("0::"));`,
  'const group = placement === "another-scope" ? "/other.service" : row.slice("0::".length);',
  'const replaced = placement === "changed" && readFileSync(process.env.MVM_FAKE_VIRSH_DIR + "/calls.jsonl", "utf8").includes(\'"define"\');',
  'const main = placement === "no-main-pid" || replaced ? 0 : placement === "another-listener" ? process.pid : reportedPid;',
  'console.log("ActiveState=active");',
  'console.log("MainPID=" + main);',
  'console.log("ControlGroup=" + group);',
].join('\n',);
