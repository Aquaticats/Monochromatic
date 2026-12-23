# Design G: answer what was stopped

One design made from the second round,
after two reviews of all six.
Both reviewers picked F1,
answering what was refused where it is shown,
with parts of the others.
G is F1's idea in D1's words,
with the faults below repaired.

- [The recording](recording/design-g-answer-what-was-stopped.cast)
- [The pop-up, built in Slint and photographed on Windows](recording/pop-up-in-slint.png)
- [Review by DeepSeek](review-of-second-round-by-deepseek.md),
  [review by Muse Ember](review-of-second-round-by-muse-ember.md)

Accepted by the owner on 2026-12-22:
"Build it (Recommended)".
On answering in the pop-up:
"Follow OpenSnitch semantics."
`wfwc doctor` was added by the owner later that day:
"There should be a doctor command."
The command `wfwc setup` was taken out the same day:
"`setup` shouldn't be a dedicated command.
It should offer setup on first run."
`wfwc uninstall` was added on 2026-12-23,
beside an entry in Installed apps in the settings of Windows:
"Also a command".

## Commands

```text
# G commands
wfwc                   what was stopped, most often first
wfwc allow <what>      let it use the internet
wfwc block <what>      keep it off the internet
wfwc open <port>       let in visitors, from the home network
wfwc rules [words]     what you decided, or any rule on this PC; change or delete one
wfwc undo              take back the last change, for one minute
wfwc doctor            check that everything works, and say what to do if not
```

`<what>` is a number from the list,
a file name,
the path of a program,
or a folder.

## Rules it follows

- One kind of rule,
  for a program or a folder.
- Enter never changes anything.
  A change needs `y`.
- A number means the line the person last saw,
  even if the list has changed since.
- The full path is shown before every change.
- When the service is missing or refusals are not recorded,
  the first line says so.
- There is no command for setting up.
  When the service is missing,
  broken or of another version,
  any command except `doctor` offers to set it up,
  and after a yes goes on with what was typed.
  When something else is missing,
  `wfwc` alone offers to mend it,
  below its list.

## What the reviews found, and the answer

- **D forgot a folder's exceptions**,
  so the next check would have undone them.
  They are stored with the folder rule.
- **"The same signer" was undefined.**
  A folder name counts as a version when it is only numbers and dots,
  `app-` before them,
  or the version field of a Store package.
  Every other part of the path must be equal,
  the file name too.
  The signature must be valid and name the same company.
- **Undo had no owner.**
  Only a person's own change can be undone,
  from a command or the pop-up.
  What the service does by itself never replaces it.
  The minute counts until `wfwc undo` is typed.
  Undoing a folder answer takes back everything that rule covers by then.
- **Reading the list needs an administrator today.**
  The service gets a second,
  read-only channel for the signed-in person,
  so `wfwc` opens no permission window.
- **Existing folder rules** are taken over as they are.
  The service already keeps their list.
- **A new program in a folder** can take until the next five-minute check when Windows drops a notice.
  Giving the same folder answer again checks it at once.

## Measured in a throwaway Windows Server 2025, 2026-12-22

- A program started by the system account outside the person's session
  can open a window on that person's screen,
  although one reviewer called it impossible.
- The window never became the active one,
  neither when it opened nor when it was clicked.
- **Its high rights did not protect it.**
  Against [Microsoft's description][ms-sendinput],
  an ordinary program of another user pressed Allow with a fake click and with a window message.
  Setting `EnableUIPI` made no difference.
  Why is not known,
  and Windows 11 was not tried.
- **Asking Windows where a click came from did protect it.**
  `GetCurrentInputMessageSource` said `INJECTED` for the fake click,
  nothing for the message,
  and `HARDWARE` for a click of the virtual mouse.
  The final pop-up ignored the first two and took the third.
- Without Slint's accessibility feature,
  no button could be found by other programs.
  With it none was found either in this test.
- Of two rules with one name,
  exactly one can be deleted.
- A rule limited to a network adapter can be deleted and put back with its adapter.
  `cli/src/cmd_change.rs` says undo cannot do that;
  it can.
- A new block also ended a connection that was already open,
  in one try.

## The pop-up follows OpenSnitch

Read from OpenSnitch's source at commit `a1353848ba1b660320e90cefea782c3fba272c00`,
`ui/opensnitch/dialogs/prompt/`,
`ui/opensnitch/service.py`,
`ui/opensnitch/config.py` and `daemon/main.go`.

- **One click applies the answer.**
  No permission window follows.
- **Two answers**,
  Allow and Block,
  and how long they last:
  30 seconds,
  5,
  15 or 30 minutes,
  1 or 12 hours,
  until the PC restarts,
  or forever.
  It starts at "until the PC restarts".
  OpenSnitch's settings name the same start,
  though its number now points at 12 hours,
  because an entry was added to the list.
- **What the answer covers**:
  this program,
  this program to this port,
  or this program to this address.
  It starts at this program.
- **A 30 second countdown** runs on the Block button.
  At its end Block applies for the time shown,
  and `wfwc` lists it as blocked because nobody answered.
  Closing the window does the same at once.
- Choosing a time or what is covered stops the countdown.
- **One question at a time.**
  Another program stopped meanwhile stays stopped,
  and is asked about when it tries again.
- Answers that end are removed by the service,
  also after a restart.
  `wfwc rules` shows how long is left.

Different from OpenSnitch,
because of Windows:

- The connection has already been refused,
  so the program has to try again.
  There is no "once" for that reason.
- No answer for one command line,
  one process or one user:
  a Windows Firewall rule has no field for the first two,
  and limits by user only for signed-in connections and Store apps.

Different by choice:

- It never takes the keyboard.
  OpenSnitch makes its window the active one.
- It takes only clicks Windows calls `HARDWARE`.
  Any other click,
  such as one through remote control software,
  opens Windows' permission window.
- It is built with Slint,
  as the owner decided:
  "If you need to pick a GUI toolkit,
  it has to be Slint."
- The service starts it and applies the answer.
- Only for people who may administer the PC.
  Others see the list,
  and a change asks for an administrator.
- `svchost.exe` never gets one.

The picture beside the recording shows the test version,
from before these answers were settled.

## Not settled

- The same pop-up test on Windows 11.
- How fast the service notices a refusal.
  Windows can announce new log entries;
  that was not measured.
- A program that runs inside a shared host,
  such as a service or some Store apps.

[ms-sendinput]: https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput
