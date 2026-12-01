# UEManager design direction

## Direction (from the project notes)

- A premium desktop utility for Unreal Engine developers, not a generic developer dashboard.
- Dark first. A light mode is optional and not built yet.
- Good typography, soft borders, smooth transitions, little visual clutter.
- Frosted glass and subtle gradients as accents.

## Decisions

- **Glass:** blur is limited to the command palette and dialogs. Panels are solid. Neither of the two exists yet, so the current UI uses no blur.
- **Gradients and shadows:** only where they mark a level of hierarchy, with the reason noted here. None in use.
- **Dials:** ENERGY 2, RHYTHM 2, MOTION 1.

## Current choices and their reasons

| Choice | Reason |
| --- | --- |
| Dark theme only | People use it beside Unreal Editor, which is dark. |
| Neutral surfaces, one teal accent | The accent marks the primary action and keyboard focus, and stays distinct from the amber and red status colors. |
| Amber and red | Reserved for "needs attention" and "broken or missing". Status always has a text label too. |
| Segoe UI Variable | Native to Windows, readable at small sizes, nothing to download. |
| Cascadia Mono | Paths and engine versions, where characters need to line up. |
| Rows, not cards | A library is scanned and compared line by line. |
| Engine version column on the left | The identity motif: the first thing an Unreal developer checks before opening a project. |
| 6px radius on controls | One radius, enough to read as clickable. |
| Motion on hover and press only | A utility that is opened many times a day should not make people wait. |
| No icons or logo yet | No icon set or logo has been chosen. The app icon is the Tauri default placeholder. |

Color and font tokens live in `src/styles.css`.
