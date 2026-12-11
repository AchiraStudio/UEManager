# UEManager design direction

## Direction

A desktop launcher for people who make things in Unreal Engine and open this to get back to work.
It keeps the shape the owner chose from the Epic Games Launcher (a title bar with three sections,
a main panel, a side panel, a bottom bar) and drops everything that only decorated it.

The one colourful thing on a screen should be the person's own work: the screenshots Unreal saved
for their projects. Around them the app is neutral graphite, with one orange for the action that
matters.

The layout is borrowed. Epic's logo, name and artwork are not.

Design read: desktop project launcher for Unreal developers, dark and dense like a tool, real
screenshots. Dial: ENERGY 2 / RHYTHM 2 / MOTION 1. Motion is hover states and one 120 ms fade
between screens, and it stops under reduced motion.

## Layout

- Title bar: app mark (opens the app menu), back and forward, the three sections, window buttons.
  The system title bar is off, and the empty parts of this bar drag the window.
- Home: the last project large, with its picture and one orange button. Then recent projects as
  rows, then anything that needs a look. The side panel shows engines and the largest projects.
- Library: a list and a detail panel, separated by a line. Scan folders is a second tab.
- Develop: engines as rows led by a large version number, new project as a grid of template
  previews with a form beside it, configuration as one long column.
- Bottom bar: recent projects, progress of whatever is running (with Stop), version and updates.

Screens differ because their jobs differ: a focal card, a list, large numerals, a picture grid, a
form.

## Themes

Dark is the designed default, because the app sits beside Unreal Editor, which is dark. Light is
the same layout on warm grey, switched from the app menu, and the choice is remembered. Both use
the tokens in `src/styles.css`.

## Decisions and their reasons

| Choice | Reason |
| --- | --- |
| Real project screenshots (`Saved/AutoScreenshot.png`, or `<Name>.png`) | People recognise their level faster than any generated art. |
| Two letters where there is no picture | An honest gap. No invented artwork. |
| Engine template previews on New project | The engine already ships them, and they show what you will get. |
| Neutral graphite, no gradients, no glow | Colour belongs to the screenshots. |
| One orange (`#f7941d`) | Unreal Editor outlines your selection in orange. Here it means the main action and where you are. |
| Large condensed version numbers (Bahnschrift) | The engine version decides everything in Unreal work, so it is set the same way everywhere and found by shape. |
| Segoe UI Variable | Native to Windows. |
| Cascadia Mono for paths | Characters in file paths need to line up. |
| Radius 4, 6 and 10 | Labels, controls and panels. Nothing is a pill. |
| Lines between rows, boxes only for panels | A box around every item made everything look equally important. |
| A status word only when something is wrong | "Fine" on every row is noise. |
| No charts | The library question is "what was I doing", which a list answers. Disk use is the one comparison, as a short ranked list. |
| Icons only for window buttons, arrows, a chevron and search | Words are clearer for everything else. |
| On, Off and Keep as one segmented control | A three way choice is visible and one click. |
| Updates have no banner | They download in the background and install when the app closes. The bottom bar says so and offers Restart now. |
| App mark: a U holding an orange block | The U is Unreal, the block is your project. Two shapes still read at 16 px. Source: `src-tauri/icons/icon.svg`. |
