import {
  nodeConfig,
  type NodeFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.node.ts';

/**
 Node build for `@monochromatic-dev/pi-shared-subagent-driver`: the library index and the bin.
 */
const config: NodeFlavorConfig = nodeConfig({
  input: {
    'index': './src/index.ts',
    'drive-pi-subagent': './src/drive-pi-subagent.ts',
    // The `podman` a run's unit finds first on its `PATH`, which hands one `podman` command to a service of the account's manager:
    // a confined unit runs in a user namespace of its own, in which rootless containers cannot start.
    'hand-a-podman-command-to-the-manager': './src/hand-a-podman-command-to-the-manager.ts',
    // The extension Pi loads for every run, which masks the secret values of this machine in each tool result. Not a bin: Pi
    // loads the file itself, and the driver hands its path to Pi with `--extension`.
    'secret-value-masking-extension': './src/secret-value-masking-extension.ts',
    // The other extension Pi loads for every run: it refuses an edit or write call that names the repository's main checkout,
    // whose folders the driver hands over on `--extension` and in the environment beside it. Not a bin, for the same reason.
    'main-checkout-guard-extension': './src/main-checkout-guard-extension.ts',
    // The extension Pi loads beside those two: it replaces the result of a shell call the driver ended for silence with the
    // sentence saying it was ended and where long work belongs. Not a bin, for the same reason.
    'ended-command-notice-extension': './src/ended-command-notice-extension.ts',
    // The program a run reaches as `systemctl` and as `systemd-run`: the guard that refuses a call which would ask the system
    // service manager. The driver links it first on the run's PATH, so it is a bin and the build gives it a shebang.
    'system-manager-guard-stand-in': './src/system-manager-guard-stand-in.ts',
    // The entry the shell of a run's guard runs to ask what a call comes to, and the program this package's own tests start in the
    // shell's place: a link never points at it, so a caller reaches it only through that shell.
    'system-manager-guard-of-a-run': './src/system-manager-guard-of-a-run.ts',
    'watch-overdue-pi-runs': './src/watch-overdue-pi-runs.ts',
    'check-in-on-pi-runs': './src/check-in-on-pi-runs.ts',
    'start-pi-run-when-a-pool-has-room': './src/start-pi-run-when-a-pool-has-room.ts',
    'start-pi-run-in-a-worktree': './src/start-pi-run-in-a-worktree.ts',
    // The check a merge owner runs after a merge to this package's `src/`: it starts the launcher and the driver against a stand-in for
    // Pi and refuses when no round started (issue 6747).
    'check-a-start-after-a-merge-to-the-drivers-source': './src/check-a-start-after-a-merge-to-the-drivers-source.ts',
    // The stand-in Pi that check starts the driver against, which is a program of its own rather than a module the check imports: the
    // driver spawns it as `pi`, and the check finds it beside its own entry.
    'a-stand-in-pi-that-takes-a-turn': './src/a-stand-in-pi-that-takes-a-turn.ts',
    'retry-pi-run-start-until-a-pool-has-room': './src/retry-pi-run-start-until-a-pool-has-room.ts',
    'start-pi-runs-from-a-batch-list': './src/start-pi-runs-from-a-batch-list.ts',
    'rewrite-batch-lists-from-cpu-to-cpu-percent': './src/rewrite-batch-lists-from-cpu-to-cpu-percent.ts',
    'save-the-final-message-of-a-review-that-wrote-no-review-file':
      './src/save-the-final-message-of-a-review-that-wrote-no-review-file.ts',
    'list-processes-whose-command-line-holds-text': './src/list-processes-whose-command-line-holds-text.ts',
    'list-running-units-whose-worktree-is-gone': './src/list-running-units-whose-worktree-is-gone.ts',
    'print-the-final-report-of-the-newest-run-of-each-agent':
      './src/print-the-final-report-of-the-newest-run-of-each-agent.ts',
    'list-launchers-whose-unit-has-ended': './src/list-launchers-whose-unit-has-ended.ts',
    'remove-finished-worktrees': './src/remove-finished-worktrees.ts',
    // The command that counts the context a Claude Code subagent reads with each answer, which was a
    // script of the coordinating session's scratch folder until it became this command (issue 6876).
    'report-or-wait-for-the-context-a-claude-subagent-reads-with-an-answer':
      './src/report-or-wait-for-the-context-a-claude-subagent-reads-with-an-answer.ts',
    'start-a-batch-in-its-own-unit': './src/start-a-batch-in-its-own-unit.ts',
    'write-a-brief-for-a-review': './src/write-a-brief-for-a-review.ts',
    'start-reviews-of-finished-branches': './src/start-reviews-of-finished-branches.ts',
    'write-a-fix-brief-for-each-review': './src/write-a-fix-brief-for-each-review.ts',
    // The tools that start, hold and wait for rounds. Each was a script of the coordinating session's scratch folder until
    // 2026-12-02, when the day-old cleaner removed two of them under running work (issue 6893).
    'start-held-batches-at-the-writers-pace': './src/start-held-batches-at-the-writers-pace.ts',
    'start-each-waiting-brief-the-moment-a-place-frees': './src/start-each-waiting-brief-the-moment-a-place-frees.ts',
    'start-batches-in-turn-and-say-which-rounds-did-not-start':
      './src/start-batches-in-turn-and-say-which-rounds-did-not-start.ts',
    'say-whether-a-held-batch-may-start-this-pass': './src/say-whether-a-held-batch-may-start-this-pass.ts',
    'how-many-cut-rounds-to-resume-this-pass': './src/how-many-cut-rounds-to-resume-this-pass.ts',
    'name-held-batches-the-pool-refuses-past-one-pass':
      './src/name-held-batches-the-pool-refuses-past-one-pass.ts',
    'next-free-machine-prefix': './src/next-free-machine-prefix.ts',
    'hold-a-batch-until-every-named-round-has-merged': './src/hold-a-batch-until-every-named-round-has-merged.ts',
    'wait-for-the-rounds-a-session-acts-on': './src/wait-for-the-rounds-a-session-acts-on.ts',
    'resume-one-ended-round-with-a-note-from-the-session':
      './src/resume-one-ended-round-with-a-note-from-the-session.ts',
    'write-a-prompt-and-its-batch-entry-from-a-frame':
      './src/write-a-prompt-and-its-batch-entry-from-a-frame.ts',
    // The three commands the coordinating session's remaining scratch helpers became on 2026-12-03, so no launcher of a
    // session lives in a folder that expires (issue 6370).
    'print-the-whole-final-message-of-a-run': './src/print-the-whole-final-message-of-a-run.ts',
    'list-unmerged-branches-of-finished-rounds': './src/list-unmerged-branches-of-finished-rounds.ts',
    'list-the-notes-a-run-was-sent-and-whether-pi-took-each':
      './src/list-the-notes-a-run-was-sent-and-whether-pi-took-each.ts',
    'send-a-note-to-each-run-named': './src/send-a-note-to-each-run-named.ts',
    // The resume of every round a provider error ended, which was the session's scratch helper
    // `resume-every-round-a-provider-error-ended-four-kinds.py` until this command took its rule (issue 6893).
    'resume-every-round-a-provider-error-ended': './src/resume-every-round-a-provider-error-ended.ts',
    // The hold the search for how many agents this machine carries reads its disk half with: one timed 4 KiB write-and-sync on
    // each of two datasets a minute, with a no-sync arm beside it, as `doc/the-write-and-sync-probe-of-the-search-for-how-many-agents-the-new-drive-carries-2026-12-07.md` records.
    'hold-the-write-and-sync-probe': './src/hold-the-write-and-sync-probe.ts',
    // The loop the session's unit runs every five minutes, which was the scratch script
    // `resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes.sh.txt` until this command took its passes
    // (issue 6893).
    'resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes':
      './src/resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes.ts',
    // The commands the coordinating session's watch and send-back scripts became, so no day-old cleaner stops them
    // (`wait-leaving-out-the-ended.py` and `send-back.py`, `gh issue 6893`).
    'wait-for-ended-silent-or-spinning-agents': './src/wait-for-ended-silent-or-spinning-agents.ts',
    'send-back-an-ended-agent': './src/send-back-an-ended-agent.ts',
    // The landing command the coordinating session's three scratch scripts became, so no day-old cleaner stops a landing.
    'land-a-finished-branch-onto-main-one-at-a-time': './src/land-a-finished-branch-onto-main-one-at-a-time.ts',
    // The writer of the one shared list of GitHub runs, and the waiter that reads it, which a scratch writer's expiry stopped
    // on 2026-12-26.
    'keep-the-list-of-github-runs': './src/keep-the-list-of-github-runs.ts',
    'wait-for-a-github-run': './src/wait-for-a-github-run.ts',
  },
},);

export default config;
