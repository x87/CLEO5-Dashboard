
## 0.3.1

- fix hook-install errors and duplicate callbacks after a device reset (e.g. Alt+Enter)
- ignore the menu hotkey when Ctrl, Shift or Alt is held

## 0.3.0

- Add a handler for error messages display (requires CLEO 5.6.0 or later) with diagnostics info and additional controls

## 0.2.5

- avoid unnecessary side-effects when processing the callbacks from CLEO 5

## 0.2.4

- add a **Diagnostic Dump** button in the header, writing `CLEO5.Diagnostics-<date>-<time>.txt` with running scripts, loaded modules, CLEO config, game/save info and log excerpts
- fix a crash when opening or closing the overlay in debug builds

## 0.2.3

- fix script pause and resume: a resumed script could skip its remaining wait time, and a paused one could pause itself again later
- disable script stepping while the game is paused (menu, cutscene or a script breakpoint)

## 0.2.2

- fix a crash on game exit

## 0.2.1

- print log messages in `cleo.log` and extra debug messages in `SA.Dashboard.log` with `Dashboard.Debug.Log=1` enabled
- change the way the default hotkey is resolved to support some non-US keyboards

## 0.2.0

- complete UX overhaul with keyboard navigation
- script debugger with stepping feature
- script list displays game's own scripts (main.scm, script.img)
- libraries tab displays all modules loaded in the process (ASI, CLEO, system libs)
- added search in the log content with highlighting
- added more options to customize script log output

## 0.1.2

- initial release 
