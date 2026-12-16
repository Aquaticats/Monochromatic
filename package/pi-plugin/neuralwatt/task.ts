/**
 CI build tasks for @monochromatic-dev/pi-plugin-neuralwatt.

 Mirrors the build tasks in this package's mise.toml for the current pnpr publisher.
 The repository's task-system replacement remains a separate proposal.

 Two generated inputs are read here and neither is committed: Pi's default model
 pair, written from the installed Pi, and the Neuralwatt listing recording,
 written by the listing package's own task. Git ignores both, so the bundling
 task names both generators in its `depends` and the type check names the cheap
 check tasks, which fail with one line naming the task to run.
 */
export default {
  "build": {
    "extends": "build"
  },
  "build:js": {
    "extends": "build:js"
  },
  "build:js:node": {
    "extends": "build:js:node",
    "depends": [
      "generate:pi-default-limits",
      "//package/agent-harness-shared/neuralwatt-listing:generate:listing-recording"
    ]
  },
  "lint:types": {
    "extends": "lint:types",
    "depends": [
      "check:pi-default-limits",
      "//package/agent-harness-shared/neuralwatt-listing:check:listing-recording"
    ]
  },
  "generate:pi-default-limits": {
    "description": "Read Pi's default context window and output cap from the installed Pi and write the module this build bundles; Git ignores it",
    "run": "node src/mise.generate-pi-default-limits.ts"
  },
  "check:pi-default-limits": {
    "description": "Fail with one line that names the task writing the Pi default pair, when this checkout has none",
    "shell": "node --input-type=module-typescript -e",
    "run": "const { existsSync } = await import('node:fs')\nif (!existsSync('src/generated/pi-default-limits.ts')) {\n  process.stderr.write('This checkout has no generated Pi default pair: the build writes it from the installed Pi and Git ignores it. Run `mise run //package/pi-plugin/neuralwatt:generate:pi-default-limits` (the build runs it) to write it.\\n')\n  process.exitCode = 1\n}\n"
  }
} as const;
