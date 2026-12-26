# Trials behind the secret store without sops

Throwaway trials of 2026-12-24,
kept so the results on
[the planning page](../the-secret-store-without-sops-reads-and-changes-one-secret-at-a-time.md) can be checked.
Every key in them is made up.
None of this is code to ship.

- `drawn-layout-program.rs.txt` is the trial `secret` program,
  without encryption.
- `drawn-layout-steps.sh.txt` and `drawn-layout-helpers.sh.txt` are the steps it was put through in a container.
- `drawn-layout-output.txt` is what they printed.
- `drawn-layout-memory-reader.rs.txt` starts a listed app and looks for the secret in its memory.
- `drawn-layout-program-that-claims-to-be-another.rs.txt` names the listed app in its arguments and asks with its app password.
- `drawn-layout-first-trial-output.txt` is the first trial,
  with the swapped settings folder and the rewritten app.
- `review-by-deepseek.txt` is DeepSeek's report on how the layout breaks.
- `review-attacks-steps.sh.txt` repeats its main attacks on the trial program,
  `review-attacks-before-the-fixes.txt` and `review-attacks-after-the-fixes.txt` are the results.
- `service-program.rs.txt` is the version where a service holds the key,
  `service-under-systemd-output.txt` and `alpine-output.txt` are its results,
  the second beside the version with the group right.
  The `run0` lines show nothing:
  the container's message bus did not start.
- `macos-caller-and-memory.c.txt` and `macos-output.txt` show what macOS 27 lets a program see.
- The files that begin with `combined-trial-` are one trial of everything together:
  a service,
  the rules file,
  and both ways an app gets its secret.
  `combined-trial-steps.sh.txt` is what was run,
  `combined-trial-cachyos-output.txt` and `combined-trial-alpine-output.txt` are the results.
- The files that begin with `everyday-use-` are ordinary tasks done with real `tofu`,
  `hcloud`,
  `gh` and `node`.
  `real-values` is `secret` handing out real values,
  `thief` is an unlisted program using the listed tools,
  `stand-ins` is the same day with stand-ins,
  `start-when-needed` is the go-between started and stopped the way Bazel does it.
- The files that begin with `macos-service-` and `windows-` are the service started when needed,
  tried on a real Mac and a real Windows computer on 2026-12-24.
  `macos-and-windows-go-between.mjs.txt` is the go-between both used.
- The files that begin with `recordings-`,
  `situations-` and `protocols-` made the recordings of the prototype on 2026-12-24.
  [The page](../the-secret-store-without-sops-recorded-in-use.html) showed them until 2026-12-25.
- The files that begin with `crates-that-moved-` compare four crates with the Git of their projects,
  because the check of the lockfile refused them.
- The files that begin with `real-program-recorded-` made the recordings that the page shows now,
  with the finished program on rented machines with Fedora 45 and Ubuntu 24.04.
  `checks` are the trials that the page mentions without a recording.
  `labels-output` has the thief who takes a label of AppArmor:
  it gets the key with one setting of Linux at 0,
  and not with the setting at 1 or with SELinux.
- The files that begin with `labels-` try AppArmor on Ubuntu 24.04 and SELinux on Fedora 43,
  in virtual machines.
  `that-only-names` gives an app a label,
  `that-restricts` also limits what it may do.
  The `labels-recorded-` files made the two recordings of apps written in Node.js.
- `linux-gh-under-apparmor-output.txt` is `gh` with the certificate in three folders.
- `review-by-gemini-neon.txt` is Gemini Neon's review of the page and the design,
  with what it was asked beside it.
  The files that begin with `attacks-by-gemini-neon-` repeat its attacks before and after the fixes.
- The files that begin with `situations-` put every kind of secret through the prototype.
  In `situations-output.txt` the SSH steps failed,
  because AppArmor on the computer blocked the SSH tools inside the container;
  they worked in the recording made after that.
- The files that begin with `protocols-` are the service in Rust that speaks HTTP/2,
  HTTP/3 and websocket,
  and `secret run` with its exceptions.
  `protocols-output.txt` was made before exceptions could be written in the rules file.
- The files that begin with `group-proof-` show that Linux itself says
  whether the installed `secret` command is asking,
  and that nobody can take control of it.
- The files that begin with `computer-with-a-chip-` try the two master keys of 2026-12-26
  in an emulated computer with a security chip and Secure Boot,
  in a throwaway container.
  `starts-and-restarts` turns it on and off,
  clears the chip as a BIOS update can do,
  and turns Secure Boot or the chip off.
  `stages` is what a person then types,
  with the helpers in the files that begin with `every-new-terminal-`.
  In `output` the command `secret doctor` still has its old name `secret check`.
- The files that begin with `every-new-terminal-` put the program of 2026-12-26 through fish,
  bash and zsh in a throwaway container with systemd,
  after the owner had used it for the first time.
  `steps` starts `scenes`,
  which types into a real terminal with `typing-into-a-shell`.
  `output` is what a person would have seen.
  The group of the command could not be removed in that container.
- The files that begin with `first-version-` are the real program,
  installed,
  used and removed.
  `installed` ran in a virtual machine with CachyOS on 2026-12-24 and 25,
  `real-programs` there as well,
  `on-fedora` on Fedora 43 with SELinux,
  `on-fedora-45` on Fedora 45 with the finished program,
  and `on-ubuntu` on Ubuntu 24.04 with AppArmor,
  on a machine of GitHub.
  `folder-check` makes the same attack twice:
  with a program whose check of the folder was taken out,
  where the made-up key reached the wrong site,
  and with the real one,
  which refused it.
  `apparmor-label` and `selinux-label` are an app that is known by its label,
  and other scripts in the same Python that are refused.
  On Fedora `/usr/bin/wget` leads to `wget2`,
  so the rule for `wget` did not count there,
  as `secret check` says in the output.
  On Fedora 45 `systemd-run` could not start its job ("Bad message"),
  so an app that systemd starts was seen on CachyOS and Ubuntu only.
  `stops-by-itself` is the same program with a wait of six seconds in the place of three hours:
  it stops when nobody needs it,
  starts again when somebody asks,
  and does not cut off a slow answer.
  `helper` files are used by the steps.
  In `real-programs-steps` one made-up key is replaced by a description of it,
  because this repository refuses every text in the shape of a key from GitHub.
- The files that begin with `remaining-checks-` try certificates,
  keys in a file,
  containers and one real website.
- `stand-ins-with-real-programs.txt` and `stand-ins-streaming-delay-container-certificate.txt` are the trials of stand-ins.
