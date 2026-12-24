# macbook-like-capslock

Small Windows tray app that makes CapsLock work like on a MacBook: tap it to switch keyboard layout, hold it for 400 ms to toggle actual Caps Lock. Right Ctrl still toggles Caps Lock right away. Written as one Rust file (`langswitch.rs`) calling the Win32 API directly, with no external crates.

## Download

Get `langswitch.exe` from [Releases](https://github.com/pui-enjoyer/macbook-like-capslock/releases/latest), or compile it yourself.

## How it works

I replaced an AutoHotkey script with this because AHK scripts kept getting dropped by Windows hooks or overridden in certain apps. The binary is around 150 KB and does a few things to stay reliable:

- Keeps the `WH_KEYBOARD_LL` callback fast by posting messages to its own window instead of calling `SendInput` or sleeping inside the hook.
- Re-installs the keyboard hook on `EVENT_SYSTEM_FOREGROUND` whenever the active window changes, so apps that register their own hooks later (GPUI/Zed windows like `gravecord`, for example) don't swallow CapsLock before it arrives here.
- Sends `WM_INPUTLANGCHANGEREQUEST` (`0x0050`) to `GetGUIThreadInfo().hwndFocus` in normal windows, and sends `Win+Space` split across a 15 ms `SetTimer` for `Zed::Window` or anywhere `0x0050` fails.
- Drops any pending tap or hold timer when you switch windows, so switching focus mid-press won't fire a stray toggle.
- Re-adds the tray icon if Explorer restarts (`TaskbarCreated`).

## Build

Needs Rust (`rustc`) with the MSVC toolchain on Windows:

```cmd
rustc --edition 2021 -O langswitch.rs -o langswitch.exe
```

## Autostart

Run this from an elevated PowerShell in the folder with `langswitch.exe`:

```powershell
.\install-autostart.ps1
```

It creates a Task Scheduler entry at highest privileges (so the hook still sees input when an admin window has focus), removes the default 72-hour execution limit (`PT0S`), turns off battery stop flags, and retries 3 times on failure (`PT1M` apart).

## Exit

Right-click the tray icon and pick Exit, or run:

```cmd
langswitch.exe --kill
```

## Debug log

Put an empty `langswitch.debug` file next to `langswitch.exe` and it will append re-hook, hold, and layout-switch events to `langswitch.log`. Delete `langswitch.debug` to stop logging.

## Tweaking

Requires Windows 10 or 11 with at least two keyboard layouts configured. If 400 ms feels too quick (macOS sits closer to 500 ms), change `CAPS_HOLD_MS` in `langswitch.rs` and rebuild.

## License

[MIT](LICENSE)
