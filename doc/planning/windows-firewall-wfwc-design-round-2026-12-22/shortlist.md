# The three wfwc designs to show the owner

Three reviewers from different vendors ranked all nine designs:
[Muse Ember](review-by-muse-ember.md), which wrote none of them,
[DeepSeek](review-by-deepseek.md), which wrote the B designs,
and [Qwen](review-by-qwen.md), which wrote the C designs.

## Rankings

- Muse Ember: B1, C1, B3, A1, B2, C2, C3, A2, A3.
- DeepSeek: C1, C2, C3, B1, B3, B2, A1, A3, A2.
- Qwen: B1, C1, B2, C3, B3, C2, A1, A2, A3.

Every reviewer shortlisted B1 and C1.
Muse Ember and Qwen gave the remaining place to B2, DeepSeek gave it to C3.

## Recordings

Mock-ups of the screens, made as asciinema recordings, not output of a working program.
Each shows the same situations in the same order.

- [B1, one card per thing](recording/design-b1-one-card-per-thing.cast)
- [C1, say what you want](recording/design-c1-say-what-you-want.cast)
- [B2, plan first, then apply](recording/design-b2-plan-first.cast)

## Corrections made after the reviews

- Success is claimed only after checking for a competing block rule, and the Minecraft situation shows one.
- Lockdown names what stays working and what may stop.
- Blocking says to close and reopen the program, without claiming what happens to open connections.
- Two rules with one name are told apart before either is changed.
- One confirmation rule everywhere: Enter does it, except lockdown, which must be typed.
- After a cold read by Muse Ember as a first-time user:
  "checked" now speaks of the firewall only, not of a connection test,
  and the friend is one at home, because the shown fix covers only the home network.
- B1 always puts the name first, and says "internet" or "visitors" instead of leaving a direction open.
- The router limit from A1 is stated in all three.

## Not shown in the recordings

- The one-time setup, which would be the same in all three.
- Windows sudo switched off, or set to open its own window.
- A server that is not running, and Store apps or services that share one program file.

## Needs the owner's yes

- B2, if chosen: whether every change goes on a plan, or only large and dangerous ones.

## Owner's answers

- 2026-12-22, short questions inside a command: "Allow short questions".
- 2026-12-22, which design: not chosen yet.
  "I will need a lot of time to review this, considering it's bedtime."
  No code until the owner chooses.

## Tell the README recordings session when the commands settle

The session named "CLI asciinema recordings in READMEs" records `package/windows-firewall/cli` last
and does not touch it before.
Once the chosen design is built and its commands have settled,
tell that session,
or note it in [its handover](../../handover/readme-terminal-recordings.md).
