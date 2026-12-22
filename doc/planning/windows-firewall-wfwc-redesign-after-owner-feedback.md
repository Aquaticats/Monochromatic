# wfwc redesign after owner feedback

## The feedback

On 2026-12-22 the owner picked "The design / commands" and "Quality of the result" and wrote:

> "The code quality and architecture too.
> This would be really embarrassing to show to anyone,
> even people who don't know how to code,
> don't know what a terminal is,
> and think gcloud has perfect UI/UX.
> Please do better!
> I know you can!
> In every way."

## What the output showed on the owner's computer

Run on 2026-12-22 with the build then in the temporary folder.

- `wfwc` counts rules and "kinds of connection" and names nothing a person can act on.
- `wfwc rules chrome` printed four identical rows with no path.
- `wfwc why 6739` answered "blocked" for the port SSH was in use on,
  printed raw address ranges and suggested switching off a sandbox's protection.
  A later commit leaves account-limited rules out;
  it was not yet run there.
- `wfwc blocked` printed one row per server address,
  identified by hexadecimal codes.
- `wfwc allow` on an allowed folder was an error.
- `wfwc ports` printed a long column of "closed" for Windows' own services.

## Code shape

Comment lines and code lines,
tests included:
engine 7312 and 7500,
command 6939 and 4279,
service 3046 and 724.

- Folder rules and Windows rules are still two models underneath;
  commands test which one a query means.
- Each command file both decides and prints,
  so output differs from command to command.

## Proposed direction, not yet accepted

- Answer first,
  in names a person knows;
  numbers,
  ids and addresses only on request.
- One rule model:
  what (program,
  folder or port),
  which way,
  which networks,
  allow or block,
  who made it.
  Windows rules are what that model produces.
- Three layers:
  model,
  engine (Windows) and terminal (one renderer for every command).
- Screens agreed before code.
