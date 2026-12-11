# Delivery gate: interface redesign for 0.2.0 (2026-12-11)

antislop, "during" mode. Direction: [DESIGN.md](../DESIGN.md).

Design read: desktop project launcher for Unreal developers, dark and dense like a tool, real
screenshots, dial ENERGY 2 / RHYTHM 2 / MOTION 1.

## How it was checked

- 123 scripted checks in a headless browser against a sample backend, all passing: every button,
  menu, field and toggle clicked, plus empty, error and long-running states, Tab and Enter.
- Screenshots of every screen in the dark theme, the main screens in light, and 720 x 500 (the
  smallest window). No sideways scrolling at 1200 or 720 wide.
- The built app run once on real data: project screenshots and all 26 template previews load, no
  console errors, and the Close button exits.
- Text contrast calculated for 19 colour pairs in each theme.

Not checked: an update from one published release to the next, which needs a release after 0.2.0.

## Block 1: hard gate

| Rule | Result | Evidence |
| --- | --- | --- |
| R-02 em dashes | PASS | None in `src/`, `README.md` or `DESIGN.md`. |
| R-03 responsive | PASS | No overflow down to the 720 x 500 minimum. The 44 px touch target is not applied: this is a mouse-driven Windows app, and controls are 28 to 44 px. |
| R-17 statistics | PASS | Every number is read from disk. |
| R-18 testimonials | PASS | None. |
| R-23 assets | PASS | The icon was requested. No other artwork is made; missing pictures show two letters. |
| R-24 navigation | PASS | Home, Library, Develop and all their tabs open real screens. |
| R-25 contrast | PASS | Lowest pair 6.09:1 dark, 4.69:1 light. Focus ring 5.23:1 or better. |
| R-26 dead controls | PASS | Each control either made its backend call or changed the screen. |
| R-27 states | PASS | Loading, empty, no match, load failure with Try again, error banner. |
| R-28 FAQ | PASS | None. |
| R-32 keyboard | PASS | Tab follows visual order with a visible ring, Enter activates, Escape closes menus. |
| R-33 patch scripts | PASS | All code is in the source files and nothing patches it at build time. Some edits were applied with throwaway scripts during the work; none are in the repository. |
| R-34 themes | PASS | Both themes screenshotted. |
| R-35 verified | PASS | See above. |
| R-36 claims | PASS | No performance, security or customer claims. |
| R-37 direction | PASS | DESIGN.md. |
| R-38 real content | PASS | The README screenshot is labelled sample data. |
| R-39 semantics | PASS | Native controls with names and visible labels, one `h1` per screen, header, nav, main and footer, pointer and not-allowed cursors, motion off under reduced motion. |
| R-40 performance | PASS | Pictures sit in fixed-size boxes, nothing third party loads. Speed was not measured. |

## Block 2: purpose

| Rule | Result | Evidence |
| --- | --- | --- |
| R-01 gradients, glow | PASS | None. |
| R-04 icons | PASS | Only window buttons, history arrows and a chevron. |
| R-06 type | PASS | Segoe UI Variable, Bahnschrift version numbers, Cascadia for paths, each with a reason. No tracked capitals. |
| R-07 background pattern | PASS | None. |
| R-08 button arrows | PASS | None. |
| R-09 badges | PASS | None. A status word shows only when something is wrong. |
| R-10 glass | PASS | None. |
| R-12 shadow | PASS | Menus only, because they float. |
| R-13 glow | PASS | None. |
| R-14 feature cards | PASS | None. |
| R-19 motion | PASS | Hover, one 120 ms fade, and a progress bar that moves only while work runs. |
| R-22 illustrations | PASS | None. |

## Block 3: liveliness

| Question | Result | Evidence |
| --- | --- | --- |
| Dials declared | PASS | ENERGY 2 / RHYTHM 2 / MOTION 1. |
| Output matches dials | PASS | Screens differ by job: focal card, list, large numerals, picture grid, form. |
| A focal point per screen | PASS | One orange action, or the selected template. |
| Structural whitespace | PASS | Lines and space separate sections instead of nested boxes. |
| One accent | PASS | Orange, for the main action and the current place. |
| Identity motif | PASS | The condensed engine version number, and the U mark. |
| Design read declared | PASS | Above. |

## Block 4: craft and consistency

| Check | Result | Evidence |
| --- | --- | --- |
| C-1 intent | PASS | Reasons in the DESIGN.md table. |
| C-2 complete | PASS | See R-26. |
| C-3 content driven | PASS | Charts removed. "Needs a look" appears only when something does. |
| C-4 resilient | PASS | States, both themes, smallest window, keyboard. |
| C-5 evidence | PASS | Nothing invented. |
| R-05 layout | PASS | No template sections. |
| R-11 radius | PASS | 4, 6 and 10. No pills. |
| R-15 buttons | PASS | "Open in Unreal", "Add a folder to scan", "Back up and apply". |
| R-16 buzzwords | PASS | None. |
| R-20 identity | PASS | Built around the person's project screenshots and engine versions. |
| R-21 dark default | PASS | It sits beside Unreal Editor; light is one menu click. |
| R-29 palette | PASS | Neutrals, one accent, and warning and error colours for states. |
| R-30 clone | PASS | The Epic-style layout was the owner's explicit request. No Epic branding. |
| R-31 reasons | PASS | DESIGN.md table. |
