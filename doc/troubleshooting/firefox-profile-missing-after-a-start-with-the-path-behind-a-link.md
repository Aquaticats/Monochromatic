# Firefox 163 says "Profile Missing" after it was once started with the path behind a profile link

Written by Claude on 2026-12-31.

## Symptom

Firefox Developer Edition 163.0b7 opens a window titled `Profile Missing` and ends when it is closed:

```text
Your Firefox profile cannot be loaded. It may be missing or inaccessible.
```

With `--headless` it prints `Could not find profile folder.` and ends.
The profile's data is whole.
Only its record in `~/.config/mozilla/firefox/profiles.ini` and `installs.ini` is wrong:

```ini
# ~/.config/mozilla/firefox/profiles.ini
[Profile2]
Name=dev-edition-default
IsRelative=0
Path=/run/user/1000/psd/user-firefox-abcd1234.dev-edition-default
```

The profile menu of Firefox shows the same profile a second time,
as "Profile 1".

## Root cause

Three programs take part,
and the fault was in ours.

1. `profile-sync-daemon` keeps browser profiles in memory during a login.
   It puts a link in the profile folder's place that leads below `/run/user/<number>/psd/`.
   After a restart of the computer that folder is gone until the daemon makes it again,
   and it only makes the folders whose records it can read.
2. Our Browser Selector resolved that link,
   and started Firefox with the path behind it,
   `--profile /run/user/1000/psd/…`.
   `profile_directory` in `package/browser-selector/desktop-app/src/profiles.rs` called `fs::canonicalize`
   to recognize two records of one folder,
   and passed the same resolved path on.
3. Firefox believes the path it is started with.
   Once its profile menu has been used,
   it [looks for a profile with that path][look] and,
   when there is none,
   [adds one][add]:

   ```js
   // browser/components/profiles/SelectableProfileService.sys.mjs
   // There are other profiles, re-create the current profile.
   this.#currentProfile = await this.#createProfile(
     ProfilesDatastoreService.constructor.getDirectory("ProfD")
   );
   ```

   Then it [makes that path the group's folder][group]
   (`this.groupToolkitProfile.rootDir = newRootDir;`) and writes `profiles.ini`.
   A folder outside Firefox's own is [written as an absolute path][descriptor],
   which is the `IsRelative=0` of the symptom.

The next restart removes the folder.
The daemon finds no folder under the recorded path and leaves the profile out,
and Firefox finds nothing either.

A first reading blamed Firefox and the daemon alone:
that Firefox resolves the link itself at every start.
A replay disproved it:
started without `--profile`,
Firefox left the record as it was for 45 seconds.

## Verification

Tried on 2026-12-31 with `firefox-developer-edition` 163.0b7 and `profile-sync-daemon` 8.1,
with an empty profile in a folder of its own below `~/.config/mozilla`,
`XDG_CONFIG_HOME` pointing there and `--headless --new-instance`:

- Works:
  the record is relative and the folder is on the disk.
- Works,
  and the record stays relative:
  the record is relative and the folder is a link.
- Fails with `Could not find profile folder.`:
  the record names a folder below `/run/user` that is gone.
- Writes the wrong record and the second menu entry:
  the folder is a link and Firefox is started with `--profile <the path behind the link>`.

The tests `firefox_starts_with_the_recorded_name_of_a_linked_profile` and
`helium_starts_with_the_name_of_a_linked_folder` in `package/browser-selector/desktop-app/src/tests.rs` hold the repair.

## Verified workarounds

Browser Selector now starts a browser with the folder name the browser recorded,
and uses the resolved one only to recognize duplicates.
A record that leads around Firefox's folder no longer replaces one below it.

A record that is already wrong is put right by hand while that Firefox is closed:

1. Copy `profiles.ini` and `installs.ini` away.
2. In the profile's section of `profiles.ini` write `IsRelative=1` and `Path=<folder name>`.
3. Write the same folder name after `Default=` in the matching `[Install…]` section of both files.
4. In `Profile Groups/<StoreID>.sqlite` delete the row of `Profiles` whose `path` leads to `run/user`.
   This also removes the name and picture given to that second entry.

Tradeoff:
another program that starts Firefox with the path behind the link writes the wrong record again.

## What does not work

- Removing the profile from `FIREFOX_PROFILES` in `~/.config/psd/psd.conf` hides the fault for that profile only,
  and takes it out of memory.
- Rewriting `profiles.ini` at every login would repair the record each time and leave its cause.

## Upstream filing decision

Not filed:
the wrong path came from our own program,
and Firefox and `profile-sync-daemon` did with it what they say.

[look]: https://github.com/mozilla-firefox/firefox/blob/9f9ce24f2bd4843a302fd601da91bace075624a1/browser/components/profiles/SelectableProfileService.sys.mjs#L624-L629
[add]: https://github.com/mozilla-firefox/firefox/blob/9f9ce24f2bd4843a302fd601da91bace075624a1/browser/components/profiles/SelectableProfileService.sys.mjs#L650-L654
[group]: https://github.com/mozilla-firefox/firefox/blob/9f9ce24f2bd4843a302fd601da91bace075624a1/browser/components/profiles/SelectableProfileService.sys.mjs#L1405-L1417
[descriptor]: https://github.com/mozilla-firefox/firefox/blob/9f9ce24f2bd4843a302fd601da91bace075624a1/toolkit/profile/nsToolkitProfileService.cpp#L1414-L1448
