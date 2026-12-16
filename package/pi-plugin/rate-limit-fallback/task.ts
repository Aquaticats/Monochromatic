/**
 Build tasks for the workspace publisher.
 */
export default {
  build: {
    depends: ['generate:pi-fallback-limits',],
    extends: 'build',
  },
  'build:js': { extends: 'build:js', },
  'build:js:node': { extends: 'build:js:node', },
  'generate:pi-fallback-limits': {
    description:
      "Write src/pi-fallback-limits.generated.ts from the window and output cap the installed Pi gives a model that declares neither",
    run: 'node src/generate-pi-fallback-limits.ts',
  },
} as const;
