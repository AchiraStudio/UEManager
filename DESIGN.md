# UEManager design direction

## Direction

A soft, airy dashboard, taken from a reference the owner chose: a pale blue ground, white cards with
large rounded corners, solid ink pills for actions, and pastel tints for items. Every screen is a
set of cards on the ground. Navigation is a pill bar at the top, with the current screen filled in
ink. Color tells you which engine something belongs to.

Dial: ENERGY 2 / RHYTHM 3 / MOTION 2. Cards rise in one after another when a screen opens (380 ms,
38 ms apart), bars grow to their value, a screen change fades in 160 ms, and everything stops under
reduced motion.

## Themes

Light is the designed default. Dark is the same layout on deep navy, switched at the top right, and
the choice is remembered. Both use the tokens in `src/styles.css`, and text meets 4.5:1 in both.

## Decisions and their reasons

| Choice | Reason |
| --- | --- |
| Pale ground, white cards | Cards lifted off a quiet ground show what belongs together without borders or dividers. |
| Soft shadow on cards only | The shadow marks what is a card. Text, rows and buttons sit flat. The owner asked for this softness, which collides with antislop R-12, and approved it. |
| Radius 22 for cards, 18 for tinted items, 12 for inputs, pills for buttons and labels | Larger things are rounder. Buttons are pills because they are the pressable shapes. Inputs stay squarer so they read as fields. |
| Top pill navigation | Six screens fit in one row, and it frees the full width for cards. |
| Solid ink pill for the main action | One clear primary on every card. Secondary actions are white pills with a hairline. |
| Pastel tint per engine version | Each minor version takes the next step of a ten step ramp (`src/lib/spectrum.ts`), so 5.2, 5.3 and 5.4 are neighbours and a library sorts by color. Projects that cannot open, source builds and custom engines are grey. In dark the tints are muted versions of the same hues. Text on a tint is always the ink color. |
| Overview screen | A glance at the library from real data: recent projects, projects by engine, status, disk use, engines, and what needs a look. It is a dashboard shape, so every widget answers a question written in its title, and none shows a number the app has not read. Disk use shows only projects whose size was counted. |
| Donut and bars | Marks carry text labels and values next to them, so color is never the only signal. |
| On, Off and Keep as one segmented control | A three way choice is visible and one click, instead of hidden in a dropdown. |
| Tiles for templates, tinted cards for engines and profiles | Choosing is the job of these screens, so each choice is a large target with its own color. |
| Segoe UI Variable Display for titles | Native to Windows and soft enough for this direction. |
| Bahnschrift for version numerals | Ships with Windows. Its engineered digits suit engine versions. |
| Cascadia Mono for paths | Characters in file paths need to line up. |
| No icons or logo yet | No icon set or logo has been chosen. The wordmark is text. The app icon is the Tauri default placeholder. |
