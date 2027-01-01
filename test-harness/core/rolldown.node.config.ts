import {
  nodeConfig,
  type NodeFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node build with the platform-neutral root entry plus the Node-only
 `scratch-root` subpath that gives tests disposable fixture directories, the
 `process-state` subpath that restores process-global state for a scope,
 the `fuzz-run-count` subpath that reads one fuzz run budget from the
 environment, the `count-disk-work-of-a-run` and `expect-disk-work-of-a-run` subpaths that count the files and
 programs one run touches for a test of its disk work, the `time-a-program-run` subpath that times one run of a program for a speed test,
 the `time-against-control-of-a-built-page` subpath that times a built or served page until its first use is answered against an empty page in Chromium,
 the `node-v8-coverage-child-environment` subpath that hands a
 coverage child the inspector grant its session's permission flag withholds,
 and the `list-files-with-git` subpath that answers which files a repository holds without walking its folders.
 */
const config: NodeFlavorConfig = nodeConfig({
  input: {
    index: './src/index.ts',
    'scratch-root': './src/scratch-root.ts',
    'list-files-with-git': './src/list-files-with-git.ts',
    'time-a-program-run': './src/time-a-program-run.ts',
    'time-against-control-of-a-built-page': './src/time-against-control-of-a-built-page.ts',
    'count-disk-work-of-a-run': './src/count-disk-work-of-a-run.ts',
    'expect-disk-work-of-a-run': './src/expect-disk-work-of-a-run.ts',
    'process-state': './src/process-state.ts',
    'fuzz-run-count': './src/fuzz-run-count.ts',
    'node-v8-coverage-child-environment': './src/node-v8-coverage-child-environment.ts',
  },
},);

export default config;
