import { useEffect, useState } from "react";
import { Button } from "../../components/Button";
import * as api from "../../lib/api";
import type { Project } from "../../lib/types";
import { useCreator } from "../../store/creator";

/** Copies a project into UEManager's saved templates, which new projects can start from. */
export function SaveAsTemplate({ project }: { project: Project }) {
  const { creating, saveTemplate } = useCreator();
  const [open, setOpen] = useState(false);
  const [displayName, setDisplayName] = useState(project.name);
  const [description, setDescription] = useState("");
  const [problem, setProblem] = useState<string | null>(null);

  // Another project was selected, so start over.
  useEffect(() => {
    setOpen(false);
    setDisplayName(project.name);
    setDescription("");
    setProblem(null);
  }, [project.id, project.name]);

  useEffect(() => {
    if (!open) return;
    let current = true;
    api
      .checkSaveTemplate(project.id)
      .then((found) => current && setProblem(found))
      .catch((error) => current && setProblem(String(error)));
    return () => {
      current = false;
    };
  }, [open, project.id]);

  const unavailable = project.status === "missing" || project.status === "broken";

  if (!open) {
    return (
      <div className="flex flex-col items-start gap-1">
        <Button variant="quiet" disabled={unavailable} onClick={() => setOpen(true)} className="-ml-3.5">
          Save as template
        </Button>
        <p className="text-xs text-muted">Start future projects from a copy of this one.</p>
      </div>
    );
  }

  return (
    <form
      aria-label="Save as template"
      className="flex flex-col gap-3 border-t border-line pt-4"
      onSubmit={(e) => {
        e.preventDefault();
        if (!problem && !creating) {
          void saveTemplate(project.id, project.name, displayName.trim(), description.trim());
          setOpen(false);
        }
      }}
    >
      <h3 className="font-semibold">Save as template</h3>
      <label className="flex flex-col gap-1">
        <span>Template name</span>
        <input
          type="text"
          value={displayName}
          onChange={(e) => setDisplayName(e.target.value)}
          className="h-9 min-w-0 rounded-md border border-line bg-bg px-3"
        />
      </label>
      <label className="flex flex-col gap-1">
        <span>Description</span>
        <textarea
          value={description}
          rows={2}
          placeholder="Optional"
          onChange={(e) => setDescription(e.target.value)}
          className="min-w-0 resize-none rounded-md border border-line bg-bg px-3 py-2 placeholder:text-muted"
        />
      </label>
      {problem && (
        <p role="alert" className="text-warn">
          {problem}
        </p>
      )}
      <p className="text-xs text-muted">
        Copies Content, Config, Source and Plugins into UEManager's data folder. Binaries,
        Intermediate, Saved and DerivedDataCache are left out. This project is only read.
      </p>
      <div className="flex gap-2">
        <Button variant="primary" type="submit" disabled={creating || problem !== null}>
          Save template
        </Button>
        <Button variant="quiet" onClick={() => setOpen(false)}>
          Cancel
        </Button>
      </div>
    </form>
  );
}
