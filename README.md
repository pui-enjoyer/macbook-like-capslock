# langswitch

Lightweight Windows keyboard layout switcher written in Rust (WH_KEYBOARD_LL + Win32 API).

- CapsLock -> swap keyboard layout
  - Zed::Window (e.g. gravecord): sends Win+Space split across a non-blocking 15 ms SetTimer
  - Other windows: posts WM_INPUTLANGCHANGEREQUEST to the focused window (GetGUIThreadInfo), with Win+Space fallback
- Right Ctrl -> toggle CapsLock
- Re-anchors WH_KEYBOARD_LL at the top of the LIFO hook chain on every EVENT_SYSTEM_FOREGROUND change so apps registering their own keyboard hooks cannot preempt it
- Auto-resets stuck CAPS_DOWN / RCTRL_DOWN flags after focus/UAC transitions
- Restores the tray icon on TaskbarCreated

## Build

``cmd
rustc --edition 2021 -O langswitch.rs -o C:\Users\alaraks\.bin\langswitch.exe
``

## Autostart (Task Scheduler, Highest privileges)

Run langswitch.exe from Task Scheduler with RunLevel: Highest, ExecutionTimeLimit: PT0S, and restart on failure enabled (RestartCount: 3, RestartInterval: PT1M).

## Debug

Create C:\Users\alaraks\.bin\langswitch.debug to log foreground re-hooks and layout switches to C:\Users\alaraks\.bin\langswitch.log. Remove the flag file to disable logging.
