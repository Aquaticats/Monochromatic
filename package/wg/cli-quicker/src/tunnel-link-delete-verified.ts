/**
 Deletes the tunnel interface and verifies it is gone.

 @module
 */

import type { WireguardConfig, } from './config.ts';
import { runAllowingFailure, } from './runner.ts';
import { linkExists, } from './tunnel-link.ts';

/**
 Deletes the interface,
 and fails when it is still there afterwards:
 a delete that silently failed left a tunnel that the person believes is gone.

 @param config - Interface lifecycle configuration.

 @throws {@link Error} when the interface still exists after `ip link delete`.

 @example
 ```ts
 await deleteLinkVerified({ config });
 ```
 */
export async function deleteLinkVerified({ config, }: { readonly config: WireguardConfig; },): Promise<void> {
  /**
   What `ip link delete` said.
   */
  const deleted = await runAllowingFailure({
    command: 'ip',
    args: [
      'link',
      'delete',
      'dev',
      config.interfaceName,
    ],
  },);
  if (await linkExists({ interfaceName: config.interfaceName, },))
    throw new Error(`the interface ${config.interfaceName} still exists after \`ip link delete\` (exit code ${String(deleted.exitCode,)}: ${deleted.stderr
      .trim()})`,);
}
