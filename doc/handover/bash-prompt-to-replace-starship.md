# Handover: a bash prompt to replace Starship

Nothing is open.
The prompt is [`async-prompt`](../../package/async-prompt/cli/README.md),
and the owner had it finished on 2027-01-01
([decision](../decision/async-prompt-is-finished-and-bash-keeps-readline.md)).

Where to look for what this page held:

- What the owner requires,
  what was measured and what each shell's prototype showed:
  [the planning record](../planning/bash-prompt-to-replace-starship.md).
- The accepted design:
  [the plan](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md).
- The owner's answers:
  [owner answers of 2026-12-20](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md).
- What both outside reviews found and how it was settled:
  [the first](../planning/resolving-the-review-of-async-prompt-0.1.0-alpha.8.md)
  and [the second](../planning/resolving-the-review-of-async-prompt-0.1.0-alpha.11.md).
- The libraries and line editors that were looked at:
  [reading Git status](../audit/tech-a-way-for-a-rust-program-to-read-the-status-vet-2026-12-20.md),
  [Flyline](../audit/tech-a-line-editor-for-bash-that-lets-the-segmen-vet-2026-12-20.md),
  [ble.sh](../audit/evidence-on-ble-sh-as-a-bash-line-editor-for-independent-prompt-segments-2026-12-20.md)
  and [readline](../audit/evidence-on-readline-kept-with-a-repaint-of-our-own-for-independent-prompt-segments-2026-12-20.md).
- Running the tests by hand on Windows:
  [what a bare guest needs](../troubleshooting/rust-tests-on-a-bare-windows-guest-need-dlltool-and-the-visual-cpp-runtime.md).
  The workflow `.github/workflows/push-checks.yml` runs them on every change,
  in its job "Windows crate tests".

One part of a wider task touches this package:
[issue 7146](https://github.com/Aquaticats/Monochromatic/issues/7146) moves its copy of the rule for Windows folders
onto the shared package.
The folders themselves are already right.
