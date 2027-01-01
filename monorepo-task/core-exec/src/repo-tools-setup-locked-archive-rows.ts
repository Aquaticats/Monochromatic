/**
 The lock row of each repository tool whose own row names what to download.

 Caddy's release archive keeps its program at the root beside the license and the readme, age's keeps `age-keygen` beside
 `age` in one folder, and sops's row names the program itself.

 @module
 */

/**
 The lock row of each tool whose own row names what to download.
 */
export const LOCKED_ARCHIVE_ROWS: ReadonlyMap<string, string> = new Map([
  [
    'chromapm',
    'chromapm',
  ],
  [
    'git-policy-cli',
    'cargo:monochromatic-git-policy-cli',
  ],
  [
    'monochromatic-lint',
    'cargo:monochromatic-lint',
  ],
  [
    'caddy',
    'caddy',
  ],
  [
    'uv',
    'uv',
  ],
  [
    'zig',
    'zig',
  ],
  [
    'zizmor',
    'zizmor',
  ],
  [
    'age',
    'age',
  ],
  [
    'sops',
    'sops',
  ],
  [
    'bun',
    'bun',
  ],
  [
    'dprint',
    'dprint',
  ],
  [
    'nested-wayland-session',
    'cargo:monochromatic-nested-wayland-session',
  ],
  [
    'ripgrep',
    'ripgrep',
  ],
  [
    'pwsh',
    'pwsh',
  ],
  [
    'tofu',
    'opentofu',
  ],
],);
