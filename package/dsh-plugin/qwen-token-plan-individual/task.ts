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
    "run": [
      "mise run //package/agent-harness-shared/qwen-token-plan-individual-listing:build:generate",
      "mise run build:js:node"
    ]
  },
  "build:js:node": {
    "extends": "build:js:node"
  },
  "lint:types": {
    "description": "Write the listing core's generated Pi facts, then type-check",
    "run": [
      "mise run //package/agent-harness-shared/qwen-token-plan-individual-listing:build:generate",
      "mise run lint:types:check"
    ]
  },
  "lint:types:check": {
    "extends": "lint:types"
  }
} as const;
