# UEManager design direction

## Direction

A desktop launcher for people who make things in Unreal Engine and open this to get back to work.
It takes the look the owner chose from the Epic Games Launcher: rounded panels, large cards with a
picture on the left, a blue button for the thing you came to do, tabs with a blue underline.

Content is read in blocks. Every project, engine, tool and group of settings is its own card with a
bold title, so no paragraph runs into the next one.

The layout is borrowed. Epic's logo, name and artwork are not.

Design read: desktop project launcher for Unreal developers, dark, roomy cards, real screenshots.
Dial: ENERGY 2 / RHYTHM 2 / MOTION 1. Motion is hover states and one 120 ms fade between screens,
and it stops under reduced motion.

## Layout

- Title bar: app mark (opens the app menu), back and forward, the three sections with icons, window
  buttons. The system title bar is off, and the empty parts of this bar drag the window.
- Home: the three projects you were last in as large cards, then more as rows, then anything that
  needs a look. A side panel with Recent and Engines tabs sits beside Home and Engines.
- Library: project cards and a detail column made of cards. Scan folders is a second tab.
- Develop: engines as large cards, the C++ toolchain as one card per tool, new project as a grid of
  template previews with a form beside it, configuration as profile cards and setting groups.
- Bottom bar: recent projects, progress of whatever is running (with Stop), version and updates.

## Text

| Level | Style |
| --- | --- |
| Screen name | 24 px bold |
| Section | 17 to 20 px bold |
| Card title | 16 px bold |
| Body | 14 px, full contrast |
| Context | 14 px, muted |
| File paths | monospace, set into a darker well |
| States | a tinted chip with a word: green ready, amber needs something, red missing |

## Themes

Dark is the designed default, because the app sits beside Unreal Editor, which is dark. Light is
the same layout, switched from the app menu, and the choice is remembered. Both use the tokens in
`src/styles.css`.

## Decisions and their reasons

| Choice | Reason |
| --- | --- |
| Three greys: window, panel, card | Each block of content has a visible edge. |
| One blue (`#2cbcff`) | It marks the main action and where you are. |
| Real project screenshots (`Saved/AutoScreenshot.png`, or `<Name>.png`) | People recognise their level faster than any generated art. |
| A coloured tile with the engine version where there is no screenshot | The owner asked for it, and the colour tells versions apart (`src/lib/art.ts`). |
| Engine template previews on New project | The engine already ships them, and they show what you will get. |
| Large condensed version numbers (Bahnschrift) | The engine version decides everything in Unreal work. |
| Segoe UI Variable | Native to Windows. |
| Radius 8, 10 and 16 | Small controls, controls and pictures, panels and cards. |
| Icons beside the sections and panel tabs only | They are found by shape. Everything else is a word. |
| On, Off and Keep as one segmented control | A three way choice is visible and one click. |
| Updates have no banner | They download in the background and install when the app closes. The bottom bar says so and offers Restart now. |
| App mark: a U holding a block in the accent colour | The U is Unreal, the block is your project. Source: `src-tauri/icons/icon.svg`. |
