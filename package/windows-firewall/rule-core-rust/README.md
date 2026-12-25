# windows-firewall rule core

The rule decisions of `wfwc`,
with no Windows dependency,
so they are tested on Linux.
It holds one kind of rule for programs,
folders and ports,
finds what a typed word means,
and writes every sentence a person reads.
[The commands](../command-app/README.md) and [the service](../service-app/README.md) use it.

## One kind of rule

A [`Rule`](src/rule.rs) has a caller-given id,
one action,
`allow` or `block`,
one target,
and one expiry.
The id is kept in the rules file,
kept when a program follows an update,
and kept when an answer is changed.
Rule-core never makes random numbers.

A target is one program file,
a folder with everything under it,
or visitors on a port.
A program or folder target is outgoing traffic.
A program target may be limited to one other-side port with TCP or UDP,
or one address;
a folder target never carries a limit,
because no command and no pop-up answer limits a folder.
A visitors target is incoming traffic on this PC's local port,
with TCP or UDP required.
Direction and port side come from the target,
so a rule cannot state a direction that contradicts it,
and a port cannot be written without a protocol.

A rule lasts until a Unix time in seconds,
until the PC restarts,
or forever.
The time and the current boot id are passed in to every check,
and this crate never reads a clock or the registry.
An answer until restart stores the Windows boot id it was given with,
the registry value `BootId`,
and a check compares that with the current boot id passed in for equality.
The boot id grows by one on each restart and does not move with clock corrections.

## Which answers apply

[`answers_for_program`](src/precedence.rs) returns every active answer for one program,
with all places it is found in.
Every program answer that matches its path,
or follows its signed update,
applies.
A program answer with no limit beats its folder answer.
A limited program answer still applies beside the deepest folder answer,
and inner folder answers beat outer ones.

A lasting answer is replaced only by another lasting answer.
An answer with an end replaces only earlier answers with an end,
and stays beside the lasting one.
While an answer with an end is active it hides the lasting answer for the same program and limit,
folder,
or port,
so Windows gets one rule and no conflict between the two.
When it ends the lasting answer decides again.

A program rule whose stored path differs only in version folders follows the file
when both sides have a valid signer naming the same company.
Version folders are names whose every dot-separated group has digits,
the same with `app-` before them,
and the version field of a WindowsApps package folder directly under `WindowsApps`.
Without a valid signature on both sides there is no following.

Windows paths are text in [`WindowsPath`](src/windows_path.rs),
compared part by part without regard to letter case,
so `C:\Games` does not cover `C:\Games2\a.exe`,
and non-ASCII letters compare too.

A [`PresentFile`](src/windows_rules.rs) carries both the path as found and its real path links resolve to.
Folder rules are judged by the path as found,
while the exact Windows rule names the real path,
because Windows compares a rule with a program's real path rather than the path through a junction or symbolic link.

## Exact Windows rules

[`compute_windows_rules`](src/windows_rules.rs) expands active stored rules and the
files present with their signers into the exact Windows Firewall rules that must exist.
Every rule carries its direction,
its protocol,
its network profiles,
and either this PC's local port or the other side's remote port.

Program and folder rules apply on every network,
so their network set is domain,
private and public.
A program's port limit is the other side's port.
A visitors rule names this PC's local port,
TCP or UDP,
the private network profile,
and the local subnet address `LocalSubnet`.

Every Windows rule made for one stored answer carries the same name,
`wfwc <id>` followed by the action and what it is about in readable words,
made from characters safe in COM names,
command arguments and script lines.
That name is part of each exact `WindowsRule`,
so comparing what exists with what must exist sees which answer owns each rule.
All applying answers count.
A limited block beside a wider allow gives both Windows rules,
and a limited allow with no wider block gives the allow.
A limited allow under a block of the same program or a folder around it cannot be expressed,
because a block beats an allow in Windows.
In that case the block is kept,
the allow is not emitted,
and the result names both rules in a `RuleConflict` for a screen to explain.
The same real file found twice gives one rule.
All paths that lead to one real file are decided together.
An answer about the program or about an inner folder then holds for all of them.
Where two unrelated folders lead to it,
a block wins over an allow,
and the clash is returned as a `RuleConflict`
([why](doc/decision/an-inner-folder-wins.md)).

A program's unlimited allow inside a blocked folder replaces that file's folder block,
so the program's own rule survives any number of later checks.
Folder rules hold no exception list.

[`plan_changes`](src/windows_rules.rs) gives the smallest list of additions and removals against the rules that exist.
[`reconcile`](src/windows_rules.rs) does both steps and returns the conflicts.

## Speed test

`tests/time_grows_with_rules.rs` times `answers_for_program` over a list of lasting port rules,
at one size and at four times that size.
How many stored rules a person has is not the caller's choice,
so the growth of thread processor time is measured against the helper's bound of eight.
The active rules with an end are collected once per call;
a scan of the whole list for every rule grew with its square.
With that scan planted,
the same test grew 15.76 times for four times the rules
and failed its bound of eight (2 vCPUs,
n2-standard-2,
Intel Xeon CPU @ 2.80 GHz).
After the change,
five runs on 2026-12-25 on a rented Google Cloud machine (4 vCPUs,
n4-standard-4,
16 GiB,
Intel Xeon Platinum 8581C CPU @ 2.10 GHz)
measured 3.70 to 3.96 times for four times the rules.

## Stored file

[`read_rules_file`](src/store.rs) and [`write_rules_file`](src/store.rs) use one versioned JSON file.
A newer format version,
an older unsupported version,
and an existing file that cannot be read or parsed are refused with a plain message.
Writing never overwrites one of those files.
A save writes a new `.new` file beside the old one,
flushes and syncs it to disk,
then renames it over the old file,
so a failed save leaves the old rules whole.
[`StoredRules`](src/store.rs) and [`StoreError`](src/store.rs) carry the value and the refusal.

## Finding what a word means

[`resolve_word`](src/word_lookup.rs) decides what one word typed after `allow` or `block` means,
from lists the caller passes in,
with no Windows,
file or clock read inside.
A word can be a line number,
a path,
or a name:

- A number picks the line of the last shown list passed in,
  even when the sources have changed since.
- A path means exactly the path the caller checked,
  and the caller says whether it exists and whether it is a file or a folder.
  A missing path and a file that is not a `.exe` program are results of their own.
- A name matches a file name with or without `.exe`,
  or a product name,
  without regard to letter case.
  Sources count in order:
  refused programs,
  running programs,
  App Paths and Start menu shortcuts.
  The same file from several sources is one match that keeps the best source,
  adds up refusals and fills a missing product name or signer.
  Program entries and results carry the signer the stored rule needs.
  Versions of one program signed by the same company merge into one match,
  keeping the best source by the existing order,
  adding up refusals,
  and choosing the path of the newest version by comparing version folders as numbers,
  so `4327.10` is newer than `4231.2` and `5.10` is newer than `5.9`.
  Unsigned copies,
  copies by different companies,
  and `cargo.exe` under nightly and stable stay separate choices.

One match is `Program`.
Several matches are `Choices`,
best first by source,
then more refusals first,
then path,
and the program never guesses between them.
When nothing has the typed name,
`Suggestions` offers the programs whose file or product name contains the word as choices only,
and `NoMatch` says there are none.
`svchost.exe` carries `runs_many_services` because allowing it allows every service it hosts.
[`windows_program_role`](src/windows_programs.rs) is the one classifier for the two programs that are Windows itself:
`svchost.exe`,
which runs many services,
and `System`,
the core of Windows reported without a file path.
`System` matches the typed word `System`,
while a real file called `System` or `system.exe` in a folder stays an ordinary program.
A folder answer never covers `System`,
and no pop-up question is asked about it.
`WaitingProgram` keeps nothing waiting,
an unnamed waiting program and a named one apart;
`waiting_program_display_name` names the Windows service or services after `svchost.exe` when Windows tells them,
and falls back to the refused list's `(a Windows service)` when it does not.
An empty word and a number outside the list each have their own result.
This crate returns values only;
the `screen` module writes their words.

## The screens

This crate is the one place that writes every word a person reads,
in [`screen`](src/screen.rs) for the commands and [`pop_up_text`](src/pop_up_text.rs) for the pop-up window,
its choice lists and its standard-error lines.
A command screen is lines plus,
where it asks,
a question at the end.
Every screen builder takes a plain value from the value types in [`src/screen/values.rs`](src/screen/values.rs) and returns a `Screen`.
No screen prints,
reads files,
reads a clock or calls Windows.
The current time is passed in to screens that speak elapsed or remaining time,
and [`RenderOptions`](src/screen/layout.rs) passes the terminal width and whether colour is shown.
The width is kept between 40 and 90 columns.

Emphasis carries meaning:
a heading,
a name,
a command to type,
done,
or a warning.
It becomes weight and colour only at the final render,
so the same screen prints plain without colour,
and no meaning rests on colour alone.
Lines wrap at spaces,
and a path is never cut:
when it does not fit it stays whole on its own line.
A wrapped row detail continues under its own column;
when that column leaves fewer than 20 characters,
the whole detail moves to its own line indented like a path.
Columns align by display width,
so names with non-ASCII letters still line up.

A question owns every answer it takes and what each answer means,
so the command loop needs no words of its own.
[`Question::interpret`](src/screen/question.rs) returns `Leave`,
`Confirm`,
`Choose`,
`Delete`,
`Change` or `NewPort { port }`,
and Enter alone always returns `Leave`.
A lasting answer in the rules list shows no duration.
The rules list puts the person's own answers first.
Answers nobody gave follow in one compact group with one sentence saying they are blocked until the PC restarts,
and each row shows its full path on one line.
The newest `MAX_UNANSWERED_SHOWN` of them are listed,
the newest on top;
a line names how many older ones exist and `wfwc rules <words>` finds them.
Rules this wfwc left as it was are grouped by reason,
each reason once as a heading with its count,
shown as compact numbered rule rows,
with a line naming hidden rules and `wfwc rules <words from its path>` to find them;
folders left as they were show `wfwc allow` and `wfwc block` with the folder path.

Counts and times read like speech:
`once`,
`655 times`,
`20 seconds ago`,
`last 2 minutes ago`,
and `for 12 more minutes`.
Names from other programs are escaped,
so a control character or line break cannot change a screen or fake a line.
A program is shown by its product name when it has one,
otherwise by its file name;
a question about a change always shows the full path.
A folder question carries the full folder path on its looking line,
and undoing a program's answer puts its full path on a line of its own.

The tests compare every accepted screen as whole text with
[`testdata/approved-screens-from-the-recording.txt`](testdata/approved-screens-from-the-recording.txt)
and [`testdata/further-screens.txt`](testdata/further-screens.txt),
which also holds the offer to take an older `wfwc`'s place and what it refuses.
The pop-up's button labels,
sentences and diagnostics are compared with [`testdata/pop-up-text.txt`](testdata/pop-up-text.txt).
The sentences shown when a folder's owner and rights are checked or repaired live in
[`folder_permission_text`](src/folder_permission_text.rs) and are compared with
[`testdata/folder-permission-text.txt`](testdata/folder-permission-text.txt).

## Public functions

- `resolve_word(input, word)`:
  the program,
  folder,
  choice list or own result for one typed word,
  using only the passed-in lists.
- `follows_update(old_path, old_signer, new_path, new_signer)`:
  whether a signed update keeps a program rule.
- `answers_for_file(rules, path, signer, now, current_boot_id)`:
  every active stored answer that applies for one file.
- `put_answer(rules, answer)`:
  puts a new answer into the stored rules for the same program and limit,
  including a followed older program version,
  same folder or same port and protocol,
  letting a lasting answer replace every earlier answer while an answer with an end replaces only earlier answers with an end.
  It returns an `AnswerReplacement` with the inserted position and each replaced rule and its old position,
  which is everything undo needs to restore the earlier list exactly.
- `remove_ended(rules, now, current_boot_id)`:
  removes rules whose time passed or whose boot id is another boot.
- `compute_windows_rules(rules, present, now, current_boot_id)`:
  the exact Windows rules that must exist and the conflicts found.
- `plan_changes(desired, existing)`:
  the smallest list of additions and removals.
- `reconcile(rules, present, existing, now, current_boot_id)`:
  both steps and the conflicts in one call.
- `read_rules_file(path)`:
  reads the versioned JSON rules file.
- `write_rules_file(path, stored)`:
  writes it through a new file beside it and refuses to overwrite refused files.

### Screens

Every screen builder returns a [`Screen`](src/screen.rs) whose `render` takes `RenderOptions`.
The answer and emphasis helpers are `Question::interpret`,
`RenderOptions::new`,
`RenderOptions::plain`,
`RenderOptions::colored`,
`sanitize_external`,
`display_width`,
`format_count`,
`format_plural`,
`format_ago`,
`format_remaining`,
`count_word`,
`parent_text`,
`Line::new`,
`Line::plain`,
`Line::empty`,
`Line::push`,
`Line::plain_text`,
`Span::plain`,
`Span::styled`,
`Span::unbreakable` and `render_screen`.
- `notices_screen(notices)`:
  the status warning lines for a missing service or refusal log.
- `service_not_running_screen()` and `refusals_not_recorded_screen()`:
  each warning block on its own.
- `stopped_list_screen(list, now)`:
  the refused programs with their counts,
  grouped under the true headings for programs nothing allows yet and programs a rule blocks.
  A rule-blocked row names the blocking rule and says `wfwc rules <rule>`,
  or names whoever manages the PC when a policy rule blocks it.
  When a blocking rule is not policy-managed,
  the list offers `wfwc allow` for the first program.
  signers,
  last times and folders,
  or the empty-list line and notices.
- `stopped_empty_screen()`:
  the nothing-stopped line and its hint.
- `program_choices_screen(word, choices)` and `program_suggestions_screen(word, suggestions)`:
  numbered program lists with their questions.
- `no_match_screen(word)`,
  `other_rules_empty_screen(words)` (naming the rule name and program path searched),
  `number_not_in_list_screen(typed, list_length)`,
  `missing_path_screen(path)`,
  `not_program_screen(path)`,
  `not_a_port_screen(typed)` and `unknown_command_screen(typed, suggestion)`:
  lookup and typing problems.
- `shown_rule_positions(nobody_answered)` and `hidden_unanswered_count(nobody_answered)`:
  the shown positions with the person's own answers first and at most `MAX_UNANSWERED_SHOWN` unanswered answers,
  and how many unanswered answers stay off the screen.
- `rules_list_screen(list, now)`,
  `rules_list_screen_with_left_alone(list, now, folders_left, rules_left)` and `rules_empty_screen()`:
  the person's stored rules with own answers first and the compact unanswered group,
  or the empty-list line,
  with the split entry point counting left-alone folders and rules apart.
- `rule_choices_screen(list)`,
  `rule_action_screen()` and `delete_rule_confirmation_screen(deletion)`:
  choosing and deleting one existing rule,
  with the deletion sentence naming another rule that still lets the same visitors in or the program out,
  or what Windows does with the program when no rule remains.
- `rules_search_hint_screen()`:
  the hint after leaving the rules list.
- `program_change_confirmation_screen(change)`:
  allowing or blocking one program,
  including the blocked-folder,
  signer and `svchost.exe` cases,
  and every whole-program blocking rule an allow deletes,
  naming each rule,
  saying that a Windows update may bring a Windows rule back,
  and saying yes deletes those rules and lets the program use the internet.
- `folder_block_confirmation_screen(request)` and `folder_allow_confirmation_screen(request)`:
  blocking or allowing a whole folder,
  with its full path and an empty-folder variant;
  each says that none or all of its programs follow the folder decision,
  or how many keep what the person decided about them.
  A folder allow also reports how many programs are kept blocked by other rules,
  names up to three rules,
  says that allowing the folder deletes none,
  and shows `wfwc allow` for one blocked program.
- `delete_own_answer_confirmation_screen(deletion)`:
  forgetting one of the person's own program,
  folder or port decisions,
  using whether programs without a decision may use the internet or that this could not be read,
  saying how many folder programs keep their own decision,
  and naming a rule of Windows or another program that still decides about the program or a folder program,
  another rule that still lets visitors in,
  or that other rules could not be read.
- `open_port_confirmation_screen(request)`:
  opening a port,
  with or without a waiting program and blocking rule,
  naming another rule that also lets visitors in on that port.
- `already_holds_screen(value)` and `block_conflict_screen(value)`:
  answers that change nothing and the block-over-allow conflict.
- `undo_confirmation_screen(undo, now)`:
  the last change that `wfwc undo` would take back,
  with a program's full path on its own line,
  `UndoAfter` saying whether the earlier decision returns with its action and duration,
  whether nobody has decided and what Windows does with such a program on this PC after removing an allow or a block,
  or that a rule of Windows or another program still decides about the program or its folder's programs,
  whether another rule still lets visitors in on an undone port,
  the blocking rules an undone allow puts back with their names,
  a changed or deleted decision or rule of Windows saying what its program or visitors can do again and for how long,
  or a rule of Windows still blocking a restored allow,
  a folder saying what its programs do,
  or that an older record did not keep that part and only says what you decided is taken back.
- `own_rule_change_screen(change, now)` and `other_rule_change_screen(change)`:
  what follows `c` for the person's own rule or for a rule that came with Windows or another program.
- `change_expiry_screen()`,
  `change_port_screen()` and `change_audience_screen()`:
  the duration,
  port and audience choices,
  where a protocol without a port offers no `change the port` choice.
- `rule_change_confirmation_screen(change)`:
  the question before changing an existing rule.
- `managed_rule_screen(rule_name)` and `program_blocked_by_policy_screen(program, rule_names)`:
  the refusal for a rule set by whoever manages this PC,
  and the refusal when such a rule keeps a program off the internet.
- `takeover_offer_screen(plan, elevated)`:
  what taking an older `wfwc`'s place keeps,
  leaves alone and costs,
  the other setup steps,
  the administrator sentence and one question.
- `takeover_refusal_screen(offer)` and `takeover_unreadable_screen(offer, elevated)`:
  refused plans and what could not be read,
  in plain words with what to do and no question.
- `takeover_declined_screen()`,
  `takeover_nonterminal_screen()`,
  `takeover_no_older_screen()` and `takeover_failed_screen(detail)`:
  leaving the older version in place,
  a non-terminal run and planner failures.
- `takeover_put_back_screen(elevated)`,
  `takeover_put_back_nonterminal_screen()`,
  `takeover_put_back_declined_screen()`,
  `takeover_put_back_doctor_reason()`,
  `takeover_put_back_doctor_detail()`,
  `takeover_untouched_doctor_reason()` and
  `takeover_untouched_doctor_detail()`:
  the cut-off take-over question that asks to finish putting the older version back,
  its non-terminal and declined screens and doctor words for put-back and untouched older versions.
- `takeover_starting_screen()`,
  `takeover_put_back_starting_screen()`,
  `takeover_progress_screen(line, rolling_back)`,
  `takeover_still_working_screen(last, rolling_back)`,
  `setup_step_progress_screen(step, position, total)`,
  `service_start_text(rolling_back, seconds, limit)`,
  `takeover_failure_phrase(what)`,
  `takeover_failure_phrase_with_direction(what, putting_back)`,
  `takeover_safely_phrase()`,
  `takeover_done_screen(plan)`,
  `setup_still_working_screen()`,
  `takeover_put_back_done_screen(older, program)`,
  `takeover_put_back_failed_screen(older, old_was_running, program)`,
  `takeover_run_failed_screen(report, program)`,
  `takeover_plan_changed_screen(program)`,
  `takeover_service_changed_screen(program)`,
  `takeover_interrupted_screen(program)` and
  `takeover_unknown_ending_screen(older, program)`:
  the running take-over's and put-back's progress,
  counted service-start waiting and heartbeat lines,
  the done and put-back-finished screens,
  the failure screens with the looked-up older-version state,
  the refusals,
  the interruption and the screen saying the service gave no ending;
  retry lines use the full-path started program where the older programs may be back.
- `program_invocation(program, arguments_text)`:
  one started program as a typable command,
  quoted when its path contains spaces.
- `TakeoverFailureReason`,
  `TakeoverFailureReport.reason` and
  `TakeoverFailureReport.going_back_reason`:
  the structured why below `What failed` and a differing reason why putting back failed,
  naming an open file and its holders,
  a service start failure,
  a Windows shutdown,
  or what Windows said.
- `TakeoverProgressLine` and `TakeoverProgressState`:
  one parsed service progress line and the screen state that counts in place,
  begins rollback wording and produces heartbeats.
- `OlderVersionState`,
  `TakeoverFailureReport` and `TakeoverResult`:
  the looked-up older-version state,
  what failed and the ending the raised part reports back to the console.
- `TakeoverEnding`,
  `TAKEOVER_ENDING_WHAT`,
  `format_takeover_ending_line`,
  `TakeoverEndingDetails`,
  `parse_takeover_ending_details` and
  `parse_takeover_ending_line`:
  every structured take-over ending name,
  its JSON line and its reader.
- `FileFingerprint`,
  `fingerprint_bytes` and `fingerprint_file`:
  the checked length and SHA-256 digest of a program file,
  with `INSTALL_LAYOUT_MARKER_FILE`,
  `INSTALL_LAYOUT_MARKER_TEXT`,
  `INSTALL_LAYOUT_TAKEOVER_TEXT`,
  `InstallMarker`,
  `classify_install_marker`,
  `install_marker_leads_to_plan` and `KEPT_OLDER_SUFFIX`
  naming the install marker states and kept older files.
- `takeover_duration_phrase(rules)` and `classify_takeover_alerts(messages)`:
  the measured duration scaled to the rules at hand and the plain alert kinds.
- `OlderTakeover` and `Alert`:
  the plain older-version plan value with its own `rolling_back` field and the plain problem kinds.
- `SetupStep::TakeOverOlder { plan, service_fingerprint }` and
  `SetupStep::PutOlderBack { plan, service_fingerprint }`:
  the confirmed setup steps that carry the numbers and checked service bytes the person saw.
- `permission_window_screen()`,
  `nothing_changed_screen()`,
  `permission_denied_screen()` and `change_failed_screen(message)`:
  the permission and failure outcomes.
- `done_after_program_change_screen(action, program)`,
  `done_after_folder_change_screen()`,
  `done_after_open_port_screen()`,
  `done_after_rule_delete_screen()` and `done_after_undo_screen()`:
  the done screens and their undo hints.
- `nothing_to_undo_screen()` and `undo_too_late_screen()`:
  undo when there is no change or its minute passed.

## Checks

```sh
# package/windows-firewall/rule-core-rust/
cargo nextest run
```
