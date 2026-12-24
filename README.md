# macbook-like-capslock

Single-file Windows keyboard layout switcher written in Rust with zero external crates (`WH_KEYBOARD_LL` + Win32 API). Brings MacBook/macOS-style CapsLock behavior to Windows:

- **CapsLock tap** switches keyboard layout on key release
- **CapsLock hold (400 ms)** toggles real CapsLock (LED flips while holding, no layout swap on release)
- **Right Ctrl** also toggles CapsLock immediately

## Download

Grab the prebuilt `langswitch.exe` from the [Releases](https://github.com/pui-enjoyer/macbook-like-capslock/releases/latest) page, or build it yourself below.

## Why not just AutoHotkey?

- Tiny native binary (~150 KB), no interpreter overhead
- Never calls `SendInput` or sleeps inside the `WH_KEYBOARD_LL` callback (avoids silent Windows hook drops)
- Re-anchors `WH_KEYBOARD_LL` at the top of the LIFO hook chain on every `EVENT_SYSTEM_FOREGROUND` change, so apps that install their own keyboard hooks (e.g. GPUI/Zed windows like `gravecord`) cannot preempt it
- Uses `WM_INPUTLANGCHANGEREQUEST` targeting `GetGUIThreadInfo().hwndFocus` for standard windows, and falls back to non-blocking `Win+Space` (15 ms `SetTimer` split) for `Zed::Window` and windows that reject `0x0050`
- Clears pending tap/hold state on foreground switches so no stray CapsLock or layout swap fires
- Restores the tray icon automatically on `TaskbarCreated`

## Build

Requires Rust (`rustc`) on Windows (MSVC toolchain):

```cmd
rustc --edition 2021 -O langswitch.rs -o langswitch.exe
```

## Autostart

Run in an elevated PowerShell from the folder containing `langswitch.exe`:

```powershell
.\install-autostart.ps1
```

This registers a Task Scheduler job with:

- `RunLevel: Highest` (so hooks still work when elevated apps are focused)
- `ExecutionTimeLimit: PT0S` (overrides the default 72-hour kill limit)
- `RestartCount: 3`, `RestartInterval: PT1M`
- Battery stop flags disabled

## Stop / Exit

Right-click the tray icon and choose **Exit**, or run:

```cmd
langswitch.exe --kill
```

## Debug logging

Create an empty `langswitch.debug` file next to `langswitch.exe` to log foreground re-hooks, CapsLock holds, and layout switches to `langswitch.log`. Delete `langswitch.debug` to turn logging off.

## Notes

- Built for Windows 10/11 with two or more configured keyboard layouts.
- To change the hold threshold, edit `CAPS_HOLD_MS` in `langswitch.rs` (default `400` ms; macOS is roughly `500` ms) and rebuild.

## License

[MIT](LICENSE)
