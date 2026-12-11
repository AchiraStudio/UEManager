import type { View } from "../store/nav";

export interface Section {
  label: string;
  /** The first one opens when the section is chosen. */
  views: { view: View; label: string }[];
}

// Only built features get a navigation entry. The rest are listed in plan.md.
export const SECTIONS: Section[] = [
  { label: "Home", views: [{ view: "overview", label: "Home" }] },
  {
    label: "Library",
    views: [
      { view: "projects", label: "Projects" },
      { view: "folders", label: "Scan folders" },
    ],
  },
  {
    label: "Develop",
    views: [
      { view: "engines", label: "Engines" },
      { view: "create", label: "New project" },
      { view: "config", label: "Configuration" },
    ],
  },
];

export const sectionOf = (view: View) =>
  SECTIONS.find((section) => section.views.some((item) => item.view === view)) ?? SECTIONS[0];
