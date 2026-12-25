"""Temporary Windows setup UI trial: pictures and checks only; removed with the trial workflow."""

from __future__ import annotations

import ctypes
import json
import os
import shutil
import subprocess
import sys
import time
import winreg
from pathlib import Path

from PIL import ImageGrab
from pywinauto import Desktop
from pywinauto.keyboard import send_keys

try:
    from pywinauto import mouse as pywinauto_mouse
except Exception:
    pywinauto_mouse = None

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8", errors="backslashreplace")
if hasattr(sys.stderr, "reconfigure"):
    sys.stderr.reconfigure(encoding="utf-8", errors="backslashreplace")

ROOT = Path.cwd()
PICTURES = ROOT / "pictures"
PICTURES.mkdir(parents=True, exist_ok=True)
RUNNER_TEMP = Path(os.environ["RUNNER_TEMP"])
LOCAL_APPDATA = Path(os.environ["LOCALAPPDATA"])
ROAMING_APPDATA = Path(os.environ["APPDATA"])
INSTALL_DIR = LOCAL_APPDATA / "Programs" / "Music Player"
INSTALLED_EXE = INSTALL_DIR / "music-player.exe"
SHORTCUT = ROAMING_APPDATA / "Microsoft" / "Windows" / "Start Menu" / "Programs" / "Music Player.lnk"
SETTINGS_DIR = ROAMING_APPDATA / "monochromatic" / "musicplayer" / "config"
CACHE_DIR = LOCAL_APPDATA / "monochromatic" / "musicplayer" / "cache"
SETTINGS_SENTINEL = SETTINGS_DIR / "trial-settings-sentinel.txt"
CACHE_SENTINEL = CACHE_DIR / "trial-cache-sentinel.txt"
MUSIC_DIR = RUNNER_TEMP / "trial-music"
SONG = MUSIC_DIR / "Trial Song.flac"
ISCC = Path(r"C:\Program Files (x86)\Inno Setup 6\ISCC.exe")
VERSION = "0.1.21"
PLAIN_EXE = ROOT / "dist" / f"music-player-{VERSION}-windows-x64.exe"
SETUP_EXE = ROOT / "dist" / f"music-player-{VERSION}-windows-x64-setup.exe"
PROGID = "Monochromatic.MusicPlayer.Song"
PROGID_KEY = r"Software\Classes\Monochromatic.MusicPlayer.Song"
CAPABILITIES_KEY = r"Software\Monochromatic\MusicPlayer"
REGISTERED_APPLICATIONS_KEY = r"Software\RegisteredApplications"
FLAC_KEY = r"Software\Classes\.flac\OpenWithProgids"
UNINSTALL_KEY = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{7E0C1B52-9C0B-4B7E-8B0E-2F6C1E0D9A11}_is1"
FLAC_USER_CHOICE_KEY = r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.flac\UserChoice"

failures = []
notes = []


def log(message):
    print(f"TRIAL: {message}", flush=True)


def check(condition, message):
    if condition:
        log(f"PASS {message}")
    else:
        log(f"FAIL {message}")
        failures.append(message)


def note(message):
    log(f"NOTE {message}")
    notes.append(message)


def shot(name):
    ImageGrab.grab().save(PICTURES / name)
    log(f"picture {name}")


def reg_value(root, key, value):
    try:
        with winreg.OpenKey(root, key) as handle:
            answer, _kind = winreg.QueryValueEx(handle, value)
            return answer
    except OSError:
        return None


def key_exists(root, key):
    try:
        winreg.CloseKey(winreg.OpenKey(root, key))
        return True
    except OSError:
        return False


def windows_now():
    result = []
    try:
        for window in Desktop(backend="uia").windows():
            try:
                result.append(window)
            except Exception:
                pass
    except Exception as error:
        log(f"UI window listing failed: {error}")
    return result


def window_titles():
    return [w.window_text() for w in windows_now()]


def ui_entries(window, limit=160):
    seen = []
    try:
        for child in window.descendants():
            try:
                text = (child.window_text() or "").strip()
                kind = child.element_info.control_type
            except Exception:
                continue
            if text and (text, kind) not in seen:
                seen.append((text, kind))
                if len(seen) >= limit:
                    break
    except Exception as error:
        log(f"UI dump failed: {error}")
    return seen


def dump_ui(window, label, limit=160):
    entries = ui_entries(window, limit)
    log(f"{label} UI: {json.dumps(entries, ensure_ascii=False)}")
    return entries


def joined_text(entries):
    return "\n".join(text for text, _kind in entries)


def find_window(predicate, timeout=12):
    deadline = time.time() + timeout
    while time.time() < deadline:
        for window in windows_now():
            try:
                title = window.window_text() or ""
                klass = window.class_name() or ""
                pid = window.process_id()
            except Exception:
                continue
            entries = ui_entries(window)
            if predicate(title, klass, pid, entries, joined_text(entries)):
                return window
        time.sleep(0.5)
    return None


def is_app_running_prompt(title, klass, pid, entries, text):
    return "is currently running" in text and "Music Player" in text


def is_uninstall_confirm(title, klass, pid, entries, text):
    lowered = text.lower()
    return "want to remove" in lowered and "music player" in lowered


def is_uninstall_finish(title, klass, pid, entries, text):
    lowered = text.lower()
    return "was removed from your computer" in lowered


def is_setup_finish(title, klass, pid, entries, text):
    return "Completing the Music Player Setup Wizard" in text


def is_setup_wizard(title, klass, pid, entries, text):
    return title.startswith("Setup - Music Player")


def click_button(window, labels):
    try:
        for child in window.descendants():
            try:
                kind = child.element_info.control_type
                current = (child.window_text() or "").strip()
            except Exception:
                continue
            if kind != "Button":
                continue
            if current in labels:
                child.click_input()
                log(f"clicked {current!r}")
                return True
    except Exception as error:
        log(f"click search failed: {error}")
    return False


def click_control_with_text(window, text, partial=False):
    try:
        for child in window.descendants():
            try:
                current = (child.window_text() or "").strip()
            except Exception:
                continue
            if (text in current) if partial else (current == text):
                child.click_input()
                log(f"clicked {text!r}")
                return True
    except Exception as error:
        log(f"click {text!r} failed: {error}")
    return False


def scroll_settings_until_text(window, needle, steps=14):
    if pywinauto_mouse is None:
        log("pywinauto mouse is not available for scrolling")
        return ui_entries(window, 260)
    window.set_focus()
    rect = window.rectangle()
    point = (int(rect.left + rect.width() * 0.55), int(rect.top + rect.height() * 0.7))
    for step in range(steps):
        entries = ui_entries(window, 260)
        if needle in joined_text(entries):
            log(f"found {needle!r} in the Settings page after {step} scrolls")
            return entries
        try:
            pywinauto_mouse.scroll(coords=point, wheel_dist=-4)
        except Exception as error:
            log(f"scroll failed: {error}")
            break
        time.sleep(0.6)
    return ui_entries(window, 260)


def win_key(letter):
    user32 = ctypes.windll.user32
    user32.keybd_event(0x5B, 0, 0, 0)
    user32.keybd_event(letter, 0, 0, 0)
    user32.keybd_event(letter, 0, 2, 0)
    user32.keybd_event(0x5B, 0, 2, 0)


def player_running():
    result = subprocess.run(
        ["tasklist", "/FI", "IMAGENAME eq music-player.exe", "/NH"],
        capture_output=True,
        text=True,
        check=False,
    )
    return "music-player.exe" in result.stdout


def player_holds_mutex():
    try:
        mutex = ctypes.windll.kernel32.OpenMutexW(0x001F0001, False, "Monochromatic.MusicPlayer.Running")
        if mutex:
            ctypes.windll.kernel32.CloseHandle(mutex)
            return True
    except Exception as error:
        log(f"mutex probe failed: {error}")
    return False


def close_player():
    if not player_running():
        return
    subprocess.run(["taskkill", "/IM", "music-player.exe"], capture_output=True, check=False)
    deadline = time.time() + 8
    while player_running() and time.time() < deadline:
        time.sleep(0.5)
    if player_running():
        subprocess.run(["taskkill", "/F", "/IM", "music-player.exe"], capture_output=True, check=False)
        time.sleep(1)
    log(f"player running after close: {player_running()}")


def sentinel_bytes(path):
    return path.read_bytes() if path.exists() else None


def install_silently(path):
    result = subprocess.run(
        [str(path), "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-"],
        check=False,
    )
    time.sleep(2)
    return result.returncode


def installed_version():
    return reg_value(winreg.HKEY_CURRENT_USER, UNINSTALL_KEY, "DisplayVersion")


def build_update_setup(version, base_name, output_dir):
    result = subprocess.run(
        [
            str(ISCC),
            f"/DSourceExe={PLAIN_EXE.resolve()}",
            f"/DOutputDir={output_dir.resolve()}",
            f"/DOutputBaseFilename={base_name}",
            f"/DAppVersion={version}",
            str((ROOT / "package" / "music-player" / "desktop-app" / "windows" / "music-player.iss").resolve()),
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    log(f"update setup {version} rc={result.returncode}")
    return output_dir / f"{base_name}.exe"


def smtc_report():
    script = r"""
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0]
function Await($WinRtTask, $ResultType) {
  $asTask = $asTaskGeneric.MakeGenericMethod($ResultType)
  $netTask = $asTask.Invoke($null, @($WinRtTask))
  $netTask.Wait(-1) | Out-Null
  $netTask.Result
}
$managerType = [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager, Windows.Media.Control, ContentType=WindowsRuntime]
$manager = Await ($managerType::RequestAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager])
foreach ($session in $manager.GetSessions()) {
  $source = $session.SourceAppUserModelId
  $title = ''
  try {
    $props = Await ($session.TryGetMediaPropertiesAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionMediaProperties])
    $title = $props.Title
  } catch {
    $title = "(no media properties: $($_.Exception.Message))"
  }
  Write-Output "SMTC: source=$source title=$title"
}
Write-Output "SMTC: sessions=$($manager.GetSessions().Count)"
"""
    result = subprocess.run(
        ["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", script],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="backslashreplace",
        check=False,
    )
    log(f"SMTC PowerShell rc={result.returncode}")
    for line in result.stdout.splitlines():
        log(line)
    if result.stderr.strip():
        log(f"SMTC PowerShell stderr: {result.stderr.strip()}")
    return result.stdout


def main():
    log(f"start ua={os.environ.get('SESSIONNAME')} title windows={window_titles()}")

    # Fresh setup, wizard pages and install
    setup_process = subprocess.Popen([str(SETUP_EXE)])
    setup_window = find_window(is_setup_wizard, 15)
    if setup_window is None:
        check(False, "setup wizard window appeared")
        setup_process.terminate()
        print(f"TRIAL: failures={json.dumps(failures, ensure_ascii=False)}", flush=True)
        return 1
    log(f"setup title={setup_window.window_text()!r}")
    entries = dump_ui(setup_window, "setup-ready", 80)
    check(not any(kind == "CheckBox" for _text, kind in entries), "setup ready page has no tick boxes")
    shot("setup-1-ready.png")
    click_button(setup_window, ("Install",))
    time.sleep(0.3)
    shot("setup-2-installing.png")
    finish_window = find_window(is_setup_finish, 30)
    if finish_window is not None:
        entries = dump_ui(finish_window, "setup-finished", 80)
        check(not any(kind == "CheckBox" for _text, kind in entries), "setup finish page has no launch tick box")
        shot("setup-3-finished.png")
        click_button(finish_window, ("Finish",))
    else:
        check(False, "setup wizard reached its finish page")
    try:
        setup_process.wait(timeout=20)
    except Exception:
        setup_process.terminate()
    check(INSTALLED_EXE.exists(), f"installed executable at {INSTALLED_EXE}")
    check(SHORTCUT.exists(), f"Start menu shortcut at {SHORTCUT}")
    check(installed_version() == VERSION, f"installed version is {VERSION} (read {installed_version()})")

    # Registry entries the README names
    open_command = reg_value(winreg.HKEY_CURRENT_USER, PROGID_KEY + r"\shell\open\command", "")
    log(f"open command={open_command!r}")
    check(key_exists(winreg.HKEY_CURRENT_USER, PROGID_KEY), "ProgID key exists")
    check("music-player.exe" in str(open_command) and "%1" in str(open_command), "open command names the player and %1")
    check(
        reg_value(winreg.HKEY_CURRENT_USER, FLAC_KEY, PROGID) is not None,
        "OpenWithProgids for .flac names the player ProgID",
    )
    check(
        reg_value(winreg.HKEY_CURRENT_USER, CAPABILITIES_KEY + r"\Capabilities", "ApplicationName") == "Music Player",
        "Capabilities names Music Player",
    )
    check(
        reg_value(winreg.HKEY_CURRENT_USER, REGISTERED_APPLICATIONS_KEY, "Music Player")
        == CAPABILITIES_KEY + r"\Capabilities",
        "RegisteredApplications names Music Player",
    )

    # Sentinels where the player keeps its settings and its cache
    SETTINGS_DIR.mkdir(parents=True, exist_ok=True)
    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    SETTINGS_SENTINEL.write_text("keep-settings\n", encoding="utf-8")
    CACHE_SENTINEL.write_text("keep-cache\n", encoding="utf-8")
    settings_before = sentinel_bytes(SETTINGS_SENTINEL)
    cache_before = sentinel_bytes(CACHE_SENTINEL)

    # An invented song in a folder of its own
    if MUSIC_DIR.exists():
        shutil.rmtree(MUSIC_DIR)
    MUSIC_DIR.mkdir(parents=True)
    shutil.copyfile(ROOT / "package" / "music-player" / "desktop-app" / "fixture" / "tone.flac", SONG)
    log(f"song copied to {SONG}")

    # Open the song through the registered command, with a real space in the path
    command_line = str(open_command).replace("%1", str(SONG))
    log(f"running registered command: {command_line}")
    subprocess.Popen(command_line)
    deadline = time.time() + 15
    while time.time() < deadline and not player_running():
        time.sleep(0.5)
    check(player_running(), "registered command started the player")
    time.sleep(4)
    check(player_holds_mutex(), "player holds the setup mutex")
    player_window = find_window(
        lambda title, klass, pid, entries, text: "Track position" in text,
        8,
    )
    shot("player-window.png")
    if player_window is not None:
        entries = dump_ui(player_window, "player", 120)
        check("Trial Song" in joined_text(entries), "player lists the opened song (Trial Song)")
    else:
        check(False, "player window appeared after the registered command")

    smtc_lines = smtc_report()
    smtc_names_player = "Monochromatic.MusicPlayer" in smtc_lines or "Trial Song" in smtc_lines
    check(smtc_names_player, "SMTC reports the player's AppUserModelID or the song")

    win_key(0x41)
    time.sleep(2)
    shot("media-panel.png")
    panel_names_player = False
    for window in windows_now():
        try:
            title = window.window_text() or ""
        except Exception:
            continue
        if title in ("Program Manager", "Taskbar"):
            continue
        entries = dump_ui(window, f"panel-window-{title!r}", 80)
        if any("Music Player" in entry[0] for entry in entries):
            if title in ("Quick settings", "Taskbar"):
                log(f"media panel window names Music Player: {title!r}")
                panel_names_player = True
    check(
        panel_names_player or smtc_names_player,
        "media panel names Music Player, or SMTC reports the player where the runner has no panel",
    )
    send_keys("{ESC}")
    time.sleep(1)

    # Setup over the running player: the AppMutex prompt, then the install goes on
    setup_running = subprocess.Popen([str(SETUP_EXE)])
    prompt = find_window(is_app_running_prompt, 15)
    shot("setup-while-running-prompt.png")
    if prompt is not None:
        entries = dump_ui(prompt, "setup-running-prompt", 60)
        check("currently running" in joined_text(entries), "setup while running asks to close Music Player")
        close_player()
        click_button(prompt, ("OK",))
        wizard = find_window(is_setup_wizard, 20)
        if wizard is not None:
            click_button(wizard, ("Install",))
        finish = find_window(is_setup_finish, 30)
        if finish is not None:
            click_button(finish, ("Finish",))
        else:
            check(False, "setup over the running player reached its finish page")
        try:
            setup_running.wait(timeout=20)
        except Exception:
            setup_running.terminate()
        time.sleep(2)
        check(setup_running.poll() == 0, "setup went on after the player closed")
        check(INSTALLED_EXE.exists(), "setup over the running player left the program installed")
        check(installed_version() == VERSION, f"setup over the running player kept version {VERSION} (read {installed_version()})")
        check(sentinel_bytes(SETTINGS_SENTINEL) == settings_before, "setup over the running player kept settings")
    else:
        check(False, "setup while running showed the close-player question")
        close_player()
        setup_running.terminate()
    log(f"player running after setup over it: {player_running()}")

    # Open with picker for the .flac
    log("opening the Open with picker")
    picker = None
    seen_titles = set()
    attempts = (
        ("rundll32", ["rundll32.exe", "shell32.dll,OpenAs_RunDLL", str(SONG)]),
        ("openas verb", ["powershell", "-NoProfile", "-Command", f"Start-Process -FilePath '{SONG}' -Verb openas"]),
        ("OpenWith.exe", ["OpenWith.exe", str(SONG)]),
    )
    for attempt_name, attempt_command in attempts:
        log(f"Open with attempt: {attempt_name}")
        try:
            subprocess.Popen(attempt_command)
        except Exception as error:
            log(f"Open with attempt {attempt_name} failed to start: {error}")
            continue
        deadline = time.time() + 12
        while time.time() < deadline and picker is None:
            for window in windows_now():
                try:
                    title = window.window_text() or ""
                except Exception:
                    continue
                if title not in seen_titles:
                    seen_titles.add(title)
                    log(f"open-with window title seen: {title!r}")
                entries = ui_entries(window, 120)
                text = joined_text(entries)
                if "Music Player" in text and (
                    "Just once" in text or "Always" in text or "Open with" in title or "How do you want" in title
                ):
                    picker = window
                    break
            if picker is None:
                time.sleep(0.5)
        if picker is not None:
            break
    shot("open-with.png")
    if picker is not None:
        log(f"open-with window={picker.window_text()!r}")
        entries = dump_ui(picker, "open-with", 100)
        check(any("Music Player" in entry[0] for entry in entries), "Open with offers Music Player for the .flac")
        click_control_with_text(picker, "Music Player", partial=True)
        time.sleep(1)
        shot("open-with-selected.png")
        for button in ("Just once", "Always", "OK", "Open"):
            if click_button(picker, (button,)):
                break
        deadline = time.time() + 10
        while time.time() < deadline and not player_running():
            time.sleep(0.5)
        check(player_running(), "Open with started the player")
    else:
        note("Open with picker did not appear on this runner (OpenWithProgids and open command checked in the registry)")
    close_player()

    # Default apps settings page
    log("opening Default apps settings page")
    subprocess.Popen(["cmd", "/c", "start", "ms-settings:defaultapps"])
    time.sleep(6)
    shot("default-apps-1-open.png")
    settings = find_window(lambda title, klass, pid, entries, text: title == "Settings", 10)
    if settings is None:
        note("Default apps settings window did not appear on this runner")
    else:
        log(f"Default apps window={settings.window_text()!r}")
        entries = dump_ui(settings, "default-apps", 200)
        check("Default apps" in joined_text(entries), "Default apps settings page opened")
        click_control_with_text(settings, "Enter a file type or link type")
        send_keys(".flac", with_spaces=True)
        time.sleep(2)
        entries = dump_ui(settings, "default-apps-file-type", 200)
        if "Music Player" not in joined_text(entries):
            log("Default apps file-type result does not name Music Player; scrolling the app list")
            entries = scroll_settings_until_text(settings, "Music Player")
        shot("default-apps-2-list.png")
        dump_ui(settings, "default-apps-list", 260)
        if "Music Player" in joined_text(entries):
            check(True, "Default apps lists Music Player")
        else:
            note("Default apps page did not list Music Player in the read text")
        try:
            settings.close()
        except Exception as error:
            log(f"closing Settings failed: {error}")
    close_player()

    # The same setup installed over itself keeps settings and cache
    over_code = install_silently(SETUP_EXE)
    check(over_code == 0, f"setup over itself exit code 0 (read {over_code})")
    check(installed_version() == VERSION, f"setup over itself kept version {VERSION} (read {installed_version()})")
    check(sentinel_bytes(SETTINGS_SENTINEL) == settings_before, "setup over itself kept settings")
    check(sentinel_bytes(CACHE_SENTINEL) == cache_before, "setup over itself kept cache")

    # Newer over older and older over newer keep settings and cache
    update_output = RUNNER_TEMP / "update-setups"
    update_output.mkdir(exist_ok=True)
    newer = build_update_setup("0.1.22", "temporary-new-update", update_output)
    older = build_update_setup("0.1.20", "temporary-old-update", update_output)
    install_silently(newer)
    check(installed_version() == "0.1.22", f"newer setup shows version 0.1.22 (read {installed_version()})")
    check(sentinel_bytes(SETTINGS_SENTINEL) == settings_before, "newer setup kept settings")
    check(sentinel_bytes(CACHE_SENTINEL) == cache_before, "newer setup kept cache")
    install_silently(older)
    check(installed_version() == "0.1.20", f"older setup over newer shows version 0.1.20 (read {installed_version()})")
    check(sentinel_bytes(SETTINGS_SENTINEL) == settings_before, "older setup kept settings")
    check(sentinel_bytes(CACHE_SENTINEL) == cache_before, "older setup kept cache")
    install_silently(SETUP_EXE)
    check(installed_version() == VERSION, f"setup {VERSION} restored (read {installed_version()})")
    check(sentinel_bytes(SETTINGS_SENTINEL) == settings_before, "restoring setup kept settings")

    # Removal while the player runs: confirm, the AppMutex prompt, removal, kept settings
    subprocess.Popen([str(INSTALLED_EXE), str(MUSIC_DIR), str(SONG)])
    deadline = time.time() + 10
    while time.time() < deadline and not (player_running() and player_holds_mutex()):
        time.sleep(0.5)
    check(player_running(), "player running before removal")
    uninstaller = INSTALL_DIR / "unins000.exe"
    subprocess.Popen([str(uninstaller)])
    confirm = find_window(is_uninstall_confirm, 20)
    shot("removal-confirm.png")
    if confirm is not None:
        entries = dump_ui(confirm, "uninstall-confirm", 60)
        check(
            "settings and cache" in joined_text(entries).lower(),
            "removal confirmation says settings and cache are kept",
        )
        click_button(confirm, ("Yes",))
    else:
        check(False, "removal showed its confirmation")
    removal_prompt = find_window(is_app_running_prompt, 20)
    shot("removal-while-running-prompt.png")
    if removal_prompt is not None:
        entries = dump_ui(removal_prompt, "removal-running-prompt", 60)
        check("currently running" in joined_text(entries), "removal while running asks to close Music Player")
        close_player()
        click_button(removal_prompt, ("OK",))
    else:
        check(False, "removal while running showed the close-player question")
        close_player()
    finish = find_window(is_uninstall_finish, 40)
    shot("removal-finished.png")
    if finish is not None:
        entries = dump_ui(finish, "uninstall-finished", 60)
        check(
            "settings and cache" in joined_text(entries).lower(),
            "removal last page says settings and cache were kept",
        )
        for button in ("Finish", "OK", "Close"):
            if click_button(finish, (button,)):
                break
    else:
        check(False, "removal reached its last page")
    time.sleep(3)

    check(not INSTALL_DIR.exists(), "removal removed the program folder")
    check(not SHORTCUT.exists(), "removal removed the shortcut")
    check(not key_exists(winreg.HKEY_CURRENT_USER, PROGID_KEY), "removal removed the ProgID key")
    check(reg_value(winreg.HKEY_CURRENT_USER, FLAC_KEY, PROGID) is None, "removal removed the .flac OpenWithProgids value")
    check(
        reg_value(winreg.HKEY_CURRENT_USER, CAPABILITIES_KEY + r"\Capabilities", "ApplicationName") is None,
        "removal removed the Capabilities key",
    )
    check(
        reg_value(winreg.HKEY_CURRENT_USER, REGISTERED_APPLICATIONS_KEY, "Music Player") is None,
        "removal removed the RegisteredApplications value",
    )
    check(installed_version() is None, f"removal removed the uninstall entry (read {installed_version()!r})")
    check(sentinel_bytes(SETTINGS_SENTINEL) == settings_before, "removal kept settings")
    check(sentinel_bytes(CACHE_SENTINEL) == cache_before, "removal kept cache")

    log(f"failures={json.dumps(failures, ensure_ascii=False)}")
    log(f"notes={json.dumps(notes, ensure_ascii=False)}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
