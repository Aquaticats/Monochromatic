# Trials behind the secret store without sops

Throwaway trials of 2026-12-24,
kept so the results on
[the planning page](../the-secret-store-without-sops-reads-and-changes-one-secret-at-a-time.md)
can be checked.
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
- `stand-ins-with-real-programs.txt` and `stand-ins-streaming-delay-container-certificate.txt` are the trials of stand-ins.
