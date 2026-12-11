# Delivery gate: card layout restored, text sections reworked (11 December 2026)

Design read: desktop launcher for Unreal developers, dial ENERGY 2 / RHYTHM 2 / MOTION 1
(DESIGN.md). Owner's direction: bring back the earlier launcher look and make text sections stop
blending together. The coloured gradient tiles (R-01) and the resemblance to the Epic Games
Launcher (R-30) are the owner's explicit choice; no Epic logo, name or artwork is used.

Checked with the built UI and sample data in a headless Chromium browser, not by hand in the
Windows app.

## Hard gate

- R-02 PASS: no em dash in `src` or DESIGN.md.
- R-03 PASS: no horizontal overflow on six screens at 1200 and 720 px. Desktop app with pointer controls.
- R-17 PASS: every number shown is read from the machine.
- R-18 PASS: no testimonials.
- R-23 PASS: no new images. Five simple line icons were added for navigation, matching the earlier look.
- R-24 PASS: every navigation entry opens a screen.
- R-25 PASS: 24 text pairs per theme, all at least 4.5:1 (lowest 6.11 dark, 4.55 light). Chips at least 4.6:1.
- R-26 PASS: 68 + 56 + 20 click checks, all pass.
- R-27 PASS: empty, loading and error states exercised in the click checks.
- R-28 PASS: no FAQ.
- R-32 PASS: Tab, Enter and Escape checks pass, focus ring 5.07:1 or better.
- R-33 PASS: changes are written in source.
- R-34 PASS: light and dark screenshots reviewed; the faint selected tab found in light was fixed.
- R-35 PASS: built and clicked, no page errors.
- R-36 PASS: no claims.
- R-37 PASS: direction given by the owner and recorded in DESIGN.md.
- R-38 PASS: no invented content in the app.
- R-39 PASS: native buttons with names, visible field labels, one h1 per screen, landmarks present.
- R-40 PASS: pictures sit in fixed-size tiles. Performance not measured.

## Purpose gate

- R-01 PASS: gradient only on the tile that stands in for a missing screenshot, colour set by engine version.
- R-04 PASS: house, books, code brackets, clock and plus, each beside the word it stands for.
- R-06, R-07, R-08, R-09, R-10, R-13, R-22 PASS: no monospace headings, background pattern, button arrows, marketing badges, glass, glow or illustrations. Chips mark real states or the engine version.
- R-12 PASS: only menus cast a shadow.
- R-14 PASS: cards differ by content: projects lead with a picture, tools with a state, profiles with a choice.
- R-19 PASS: hover states and one fade.

## Liveliness

PASS: dials declared and matched; each screen has one leading item; section headings and spacing
separate groups; blue is the one accent; the engine-version tile is the repeated motif.

## Craftsmanship and quality locks

PASS: C-1 to C-5, R-05, R-11, R-15, R-16, R-20, R-21, R-29, R-30 (owner asked), R-31 (DESIGN.md).
