# langswitch

Lightweight Windows keyboard layout switcher written in Rust (`WH_KEYBOARD_LL` + Win32 API).

- `CapsLock` (macOS-style):
  - **Short tap** -> swap keyboard layout on release
    - `Zed::Window` (e.g. `gravecord`): sends `Win+Space` split across a non-blocking 15 ms `SetTimer`
    - Other windows: posts `WM_INPUTLANGCHANGEREQUEST` to the focused window (`GetGUIThreadInfo`), with `Win+Space` fallback
  - **Hold (400 ms)** -> toggle real `CapsLock` state (LED toggles while holding)
- `Right Ctrl` -> toggle `CapsLock` (kept as an instant shortcut)
- Re-anchors `WH_KEYBOARD_LL` at the top of the LIFO hook chain on every `EVENT_SYSTEM_FOREGROUND` change so apps registering their own keyboard hooks cannot preempt it
- Resets pending tap/hold state on foreground switches so no stray `CapsLock` or layout swap fires
- Restores the tray icon on `TaskbarCreated`

## Build

```cmd
rustc --edition 2021 -O langswitch.rs -o langswitch.exe
```

## Autostart (Task Scheduler, Highest privileges)

Run `langswitch.exe` from Task Scheduler with `RunLevel: Highest`, `ExecutionTimeLimit: PT0S`, and restart on failure enabled (`RestartCount: 3`, `RestartInterval: PT1M`).

## Debug

Create `langswitch.debug` next to `langswitch.exe` to log foreground re-hooks, holds, and layout switches to `langswitch.log`. Remove the flag file to disable logging.
