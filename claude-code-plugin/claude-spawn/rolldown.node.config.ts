import {
  perEntryNodeConfig,
  type NodeFlavorConfigs,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Build config for claude-spawn: the hook entry (`index.ts`) and the CLI entry
 (`cli.ts`) are built as separate self-contained bundles.
 
 The hook and the CLI must each run alone, because Claude Code's marketplace
 install copies the package as-is with no build step and no node_modules.
 Both outputs live in the tracked `bundle/node/` directory the hook manifest
 and SessionStart symlink target reference, not gitignored `dist/`; see
 `doc/decision/gitignore-negations.md`.
 */
const config: NodeFlavorConfigs = perEntryNodeConfig({
  entries: [
    './src/index.ts',
    './src/cli.ts',
  ],
  outputDir: 'bundle/node',
},);

export default config;
