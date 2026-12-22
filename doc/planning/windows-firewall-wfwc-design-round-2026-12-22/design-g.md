# Design G: answer what was stopped

One design made from the second round, after two reviews of all six.
Both reviewers picked F1, answering what was refused where it is shown, with parts of the others.
G is F1's idea in D1's words, with the faults below repaired.

- [The recording](recording/design-g-answer-what-was-stopped.cast)
- [The pop-up, built in Slint and photographed on Windows](recording/pop-up-in-slint.png)
- [Review by DeepSeek](review-of-second-round-by-deepseek.md),
  [review by Muse Ember](review-of-second-round-by-muse-ember.md)

The owner has not accepted it yet.

## Commands

```text
# G commands
wfwc                   what was stopped, most often first
wfwc allow <what>      let it use the internet
wfwc block <what>      keep it off the internet
wfwc open <port>       let in visitors, from the home network
wfwc rules [words]     what you decided, or any rule on this PC; change or delete one
wfwc undo              take back the last change, for one minute
wfwc setup             install the background service, or repair it
```

`<what>` is a number from the list, a file name, the path of a program, or a folder.

## Rules it follows

- One kind of rule, for a program or a folder.
- Enter never changes anything. A change needs `y`.
- A number means the line the person last saw, even if the list has changed since.
- The full path is shown before every change.
- When the service is missing or refusals are not recorded, the first line says so and names `wfwc setup`.

## What the reviews found, and the answer

- **D forgot a folder's exceptions**, so the next check would have undone them.
  They are stored with the folder rule.
- **"The same signer" was undefined.** A folder name counts as a version when it is only numbers and dots,
  `app-` before them, or the version field of a Store package. Every other part of the path must be equal,
  the file name too. The signature must be valid and name the same company.
- **Undo had no owner.** Only a person's own change can be undone, from a command or the pop-up.
  What the service does by itself never replaces it. The minute counts until `wfwc undo` is typed.
  Undoing a folder answer takes back everything that rule covers by then.
- **Reading the list needs an administrator today.**
  The service gets a second, read-only channel for the signed-in person, so `wfwc` opens no permission window.
- **Existing folder rules** are taken over as they are. The service already keeps their list.
- **A new program in a folder** can take until the next five-minute check when Windows drops a notice.
  Giving the same folder answer again checks it at once.

## Measured in a throwaway Windows Server 2025, 2026-12-22

- A program started by the system account outside the person's session
  can open a window on that person's screen, although one reviewer called it impossible.
- The window never became the active one, neither when it opened nor when it was clicked.
- **Its high rights did not protect it.** Against [Microsoft's description][ms-sendinput],
  an ordinary program of another user pressed Allow with a fake click and with a window message.
  Setting `EnableUIPI` made no difference. Why is not known, and Windows 11 was not tried.
- **Asking Windows where a click came from did protect it.**
  `GetCurrentInputMessageSource` said `INJECTED` for the fake click, nothing for the message,
  and `HARDWARE` for a click of the virtual mouse. The final pop-up ignored the first two and took the third.
- Without Slint's accessibility feature, no button could be found by other programs.
  With it none was found either in this test.
- Of two rules with one name, exactly one can be deleted.
- A rule limited to a network adapter can be deleted and put back with its adapter.
  `cli/src/cmd_change.rs` says undo cannot do that; it can.
- A new block also ended a connection that was already open, in one try.

## The pop-up

- Slint, as the owner decided: "If you need to pick a GUI toolkit, it has to be Slint."
- The service starts it, applies the answer, and takes only clicks Windows calls `HARDWARE`.
- Any other click, such as one through remote control software,
  opens Windows' permission window instead of being ignored.
- Only for people who may administer the PC. Others see the list, and a change asks for an administrator.
- `svchost.exe` never gets one.

## Needs the owner's yes

- A physical click on Allow changes the firewall without Windows' permission window.

## Not settled

- The same pop-up test on Windows 11.
- How fast the service notices a refusal. Windows can announce new log entries; that was not measured.
- A program that runs inside a shared host, such as a service or some Store apps.

[ms-sendinput]: https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput
