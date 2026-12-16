import {
  nodeConfig,
  type NodeFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';
import {
  importAttributesPlugin,
} from '@monochromatic-dev/rolldown-plugin-import-attributes/ts';

/**
 Node-side rolldown build for the Done postcss variant's server library.

 Three entries: `src/index.ts` re-exports the request parsing and schema
 migration modules the unit tests load, `src/testing.ts` re-exports the task
 REST handlers, whose module opens the database on import and therefore stays
 out of the `index` entry, and the section-heading component entry lets its unit
 test load the built disclosure rather than sibling source, with the
 import-attributes plugin resolving its CSS mixin text import. Output lands in
 `dist/final/node/` as `.mjs` and `.d.mts`, the directory the
 `test-import/require-eventual-artifact` rule reads as this package's built
 artifact.

 The server keeps running from source (`node src/server.ts`), the postcss
 client bundle stays in `rolldown.client.config.ts`, and the stylesheet build
 stays in `mise.toml`; this build exists so unit tests exercise a bundle
 instead of sibling source.
 */
const config: NodeFlavorConfig = nodeConfig({
  input: {
    index: './src/index.ts',
    testing: './src/testing.ts',
    sectionHeading: './src/client/component/section-heading.ts',
    taskDetail: './src/client/component/task-detail.ts',
    autofill: './src/client/component/task-detail-autofill.ts',
    settingGroup: './src/client/component/setting-group.ts',
    focusDropdown: './src/client/component/focus-dropdown.ts',
    toastMessage: './src/client/component/toast-message.ts',
    searchBar: './src/client/component/search-bar.ts',
    inboxSuggested: './src/client/inbox-suggested.ts',
    prompts: './src/lib/ai/prompts.ts',
    settings: './src/client/settings.ts',
    server: './src/server.ts',
  },
  extraPlugins: [importAttributesPlugin(),],
},);

export default config;
