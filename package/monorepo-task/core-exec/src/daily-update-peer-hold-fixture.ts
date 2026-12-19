/**
 The peer-dependency block a real night of this repository printed, quoted verbatim, so every control answers from the
 words pnpm really wrote rather than from a made-up string.

 @module
 */

/**
 pnpm's own words for the conflict the 2026-11-30 nightly run met, quoted verbatim.

 Copied from the journal of the `toolchain-daily-update.service` run of 2026-11-30, the block its `pants --no-pantsd export-codegen //:deps.update`
 step printed after `[ERR_PNPM_PEER_DEP_ISSUES]`: the listing `pnpm/crates/deps-inspection-peers/src/render.rs` draws in
 pnpm 12.23.0, then the two hints its `render_error` adds. The same text is quoted in
 `doc/troubleshooting/the-daily-updates-dependency-group-fails-whole-on-one-peer-conflict-luma-gl-10-against-deck-gl-9-4.md`,
 and `doc/troubleshooting`'s copy is compared with this constant by a script before either is committed.
 */
export const RECORDED_CONFLICT: string = `[ERR_PNPM_PEER_DEP_ISSUES] Unmet peer dependencies
package/dependency-catalog/cli-cube
  ✕ unmet peer @luma.gl/engine
    Installed: 10.0.0
    Wanted:
      ~9.4.0:
        @deck.gl/layers@9.4.2
        @deck.gl/mesh-layers@9.4.2
        @luma.gl/gltf@9.4.2
  ✕ conflicting peer @luma.gl/core
    Wanted:
      ~10.0.0:
        @luma.gl/engine@10.0.0
        @luma.gl/graph@10.0.0
      ~9.4.0:
        @deck.gl/layers@9.4.2
        @deck.gl/mesh-layers@9.4.2
        @luma.gl/gltf@9.4.2
  ✕ missing peer @luma.gl/shaders
    Wanted:
      ~10.0.0:
        @luma.gl/engine@10.0.0
        @luma.gl/graph@10.0.0
hint: To auto-install peer dependencies, add the following to "pnpm-workspace.yaml" in your project root:
  autoInstallPeers: true
hint: To disable failing on peer dependency issues, add the following to pnpm-workspace.yaml in your project root:
  strictPeerDependencies: false
`;
