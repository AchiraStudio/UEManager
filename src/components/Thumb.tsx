import { useEffect, useState } from "react";
import * as api from "../lib/api";
import type { Project } from "../lib/types";

// A picture is asked for once per key. The same project appears on several screens.
const cache = new Map<string, Promise<string | null>>();

function usePicture(key: string, load: () => Promise<string | null>): string | null {
  const [found, setFound] = useState<{ key: string; src: string | null } | null>(null);

  useEffect(() => {
    let current = true;
    let request = cache.get(key);
    if (!request) {
      request = load().catch(() => null);
      cache.set(key, request);
    }
    void request.then((src) => current && setFound({ key, src }));
    return () => {
      current = false;
    };
    // `load` is rebuilt on every render, and the key says everything it depends on.
  }, [key]);

  return found?.key === key ? found.src : null;
}

function Thumb({ src, name, className }: { src: string | null; name: string; className: string }) {
  return (
    <span aria-hidden="true" className={`thumb ${className}`}>
      {src ? <img src={src} alt="" /> : <span className="version">{name.slice(0, 2).toUpperCase()}</span>}
    </span>
  );
}

/** The screenshot Unreal saved for a project. `className` sets the size. */
export function ProjectThumb({ project, className }: { project: Project; className: string }) {
  // Opening a project is when Unreal writes a new screenshot.
  const key = `project:${project.id}:${project.modifiedAt}:${project.lastLaunchedAt}`;
  const src = usePicture(key, () => api.projectPicture(project.id));
  return <Thumb src={src} name={project.name} className={className} />;
}

/** The preview an engine ships with a template. */
export function TemplateThumb({
  engineId,
  folder,
  custom,
  name,
  className,
}: {
  engineId: number;
  folder: string;
  custom: boolean;
  name: string;
  className: string;
}) {
  const key = `template:${engineId}:${folder}:${custom}`;
  const src = usePicture(key, () => api.templatePicture(engineId, folder, custom));
  return <Thumb src={src} name={name} className={className} />;
}
