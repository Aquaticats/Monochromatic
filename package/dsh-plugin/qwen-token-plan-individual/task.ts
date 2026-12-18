/**
 CI build tasks for @monochromatic-dev/dsh-plugin-qwen-token-plan-individual.

 Mirrors the build tasks in this package's mise.toml for the current pnpr publisher.
 The repository's task-system replacement remains a separate proposal.
 */
export default {
  "build": {
    "extends": "build"
  },
  "build:js": {
    "description": "Write the listing core's generated Pi facts, then bundle this package",
    "depends": [
      "//package/agent-harness-shared/qwen-token-plan-individual-listing:build:generate"
    ],
    "extends": "build:js"
  },
  "build:js:node": {
    "extends": "build:js:node",
    "depends": [
      "//package/agent-harness-shared/qwen-token-plan-individual-listing:build:generate"
    ]
  },
  "lint:types": {
    "description": "Type check the package, which reads the listing core's generated Pi facts",
    "depends": [
      "lint:types:check"
    ]
  },
  "lint:types:check": {
    "extends": "lint:types",
    "depends": [
      "//package/agent-harness-shared/qwen-token-plan-individual-listing:build:generate"
    ]
  }
} as const;
