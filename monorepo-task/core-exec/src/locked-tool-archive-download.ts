/**
 Downloads one tool's locked archive, using the Zig community mirrors for Zig and the lock's address for every other
 tool.

 @module
 */

import { download, } from './repo-tools-setup-release-archive.ts';
import { downloadZigArchive, } from './zig-community-mirror-download.ts';

/**
 Downloads one locked tool archive into `output`, checking is the caller's next step.

 @param tool - Tool name, `zig` uses the community mirrors first

 @param url - Address the lock records

 @param output - File that receives the archive

 @param sha256 - SHA-256 the lock records, which a Zig mirror must match

 @example
 ```ts
 await downloadLockedToolArchive({ tool: 'chromapm', url, output: archive, sha256: sum, },);
 ```
 */
export async function downloadLockedToolArchive(
  {
    tool,
    url,
    output,
    sha256,
  }: {
    readonly tool: string;
    readonly url: string;
    readonly output: string;
    readonly sha256: string;
  },
): Promise<void> {
  if (tool === 'zig') {
    await downloadZigArchive({
      url,
      output,
      sha256,
    },);
    return;
  }
  await download({
    url,
    output,
  },);
}
