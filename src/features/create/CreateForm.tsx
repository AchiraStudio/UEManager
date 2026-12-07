import { useState } from "react";
import { Button } from "../../components/Button";
import type { ConfigProfile, Engine, Renderer, TemplateInfo } from "../../lib/types";

interface Props {
  template: TemplateInfo;
  engines: Engine[];
  engineId: number;
  onEngine: (id: number) => void;
  useCpp: boolean;
  onUseCpp: (value: boolean) => void;
  cppToolsMissing: boolean;
  name: string;
  onName: (value: string) => void;
  parentDir: string;
  onChooseLocation: () => void;
  problem: string | null;
  renderer: Renderer;
  onRenderer: (value: Renderer) => void;
  rayTracing: boolean;
  onRayTracing: (value: boolean) => void;
  maps: string[];
  startMap: string;
  onStartMap: (map: string) => void;
  platforms: string[];
  onPlatforms: (platforms: string[]) => void;
  perforce: boolean;
  onPerforce: (value: boolean) => void;
  profiles: ConfigProfile[];
  profile: string;
  onProfile: (id: string) => void;
  initGit: boolean;
  onInitGit: (value: boolean) => void;
  writeReadme: boolean;
  onWriteReadme: (value: boolean) => void;
  openAfter: boolean;
  onOpenAfter: (value: boolean) => void;
  ready: boolean;
  creating: boolean;
  onCreate: () => void;
  /** Set for a template the person saved, which can be deleted. */
  onDeleteTemplate: (() => void) | null;
}

const PLATFORMS: [string, string][] = [
  ["Windows", "Windows"],
  ["Linux", "Linux"],
  ["Android", "Android"],
  ["IOS", "iOS"],
  ["Mac", "Mac"],
];

const field = "h-9 w-full min-w-0 rounded-md border border-line bg-bg px-3 placeholder:text-muted";

function Check({
  label,
  hint,
  checked,
  onChange,
}: {
  label: string;
  hint?: string;
  checked: boolean;
  onChange: (value: boolean) => void;
}) {
  return (
    <label className="flex cursor-pointer items-start gap-2">
      <input
        type="checkbox"
        checked={checked}
        onChange={(e) => onChange(e.target.checked)}
        className="mt-0.5 size-4 accent-accent"
      />
      <span>
        {label}
        {hint && <span className="block text-xs text-muted">{hint}</span>}
      </span>
    </label>
  );
}

function Choice({
  name,
  label,
  hint,
  checked,
  disabled,
  onChange,
}: {
  name: string;
  label: string;
  hint?: string;
  checked: boolean;
  disabled?: boolean;
  onChange: () => void;
}) {
  return (
    <label className={`flex items-start gap-2 ${disabled ? "opacity-45" : "cursor-pointer"}`}>
      <input
        type="radio"
        name={name}
        checked={checked}
        disabled={disabled}
        onChange={onChange}
        className="mt-0.5 size-4 accent-accent"
      />
      <span>
        {label}
        {hint && <span className="block text-xs text-muted">{hint}</span>}
      </span>
    </label>
  );
}

function DeleteTemplate({ onDelete, disabled }: { onDelete: () => void; disabled: boolean }) {
  const [sure, setSure] = useState(false);
  return (
    <div className="flex flex-col items-start gap-1 border-t border-line pt-4">
      {sure ? (
        <div className="flex items-center gap-2">
          <Button disabled={disabled} onClick={onDelete}>
            Delete this template
          </Button>
          <Button variant="quiet" onClick={() => setSure(false)}>
            Keep it
          </Button>
        </div>
      ) : (
        <Button variant="quiet" disabled={disabled} onClick={() => setSure(true)} className="-ml-3.5">
          Delete template
        </Button>
      )}
      <p className="text-xs text-muted">
        Deletes UEManager's saved copy only. The project it came from is not touched.
      </p>
    </div>
  );
}

export function CreateForm(p: Props) {
  const separator = p.parentDir.includes("/") ? "/" : "\\";
  const target = p.name && p.parentDir ? `${p.parentDir.replace(/[\\/]$/, "")}${separator}${p.name}` : null;

  return (
    <form
      aria-label="New project"
      onSubmit={(e) => {
        e.preventDefault();
        if (p.ready) p.onCreate();
      }}
      className="flex w-96 flex-none flex-col gap-5 overflow-y-auto border-l border-line bg-surface p-6"
    >
      <header>
        <h2 className="text-xl font-semibold">{p.template.displayName}</h2>
        <p className="selectable mt-1 text-muted">{p.template.description}</p>
      </header>

      <label className="flex flex-col gap-1">
        <span className="font-semibold">Engine</span>
        <select
          value={p.engineId}
          disabled={p.creating}
          onChange={(e) => p.onEngine(Number(e.target.value))}
          className={field}
        >
          {p.engines.map((e) => (
            <option key={e.id} value={e.id}>
              {e.version} ({e.path})
            </option>
          ))}
        </select>
      </label>

      <fieldset className="flex flex-col gap-2" disabled={p.creating}>
        <legend className="mb-1 font-semibold">Type</legend>
        <Choice
          name="kind"
          label="Blueprint"
          hint={p.template.blueprint ? "Visual scripting. Nothing to compile." : "Not offered for this template."}
          checked={!p.useCpp}
          disabled={!p.template.blueprint}
          onChange={() => p.onUseCpp(false)}
        />
        <Choice
          name="kind"
          label="C++"
          hint={p.template.cpp ? "Includes source code. Unreal builds it the first time it opens." : "Not offered for this template."}
          checked={p.useCpp}
          disabled={!p.template.cpp}
          onChange={() => p.onUseCpp(true)}
        />
        {p.cppToolsMissing && (
          <p className="text-warn">
            No Visual Studio with the C++ build tools was found, so this project could not be
            built. See Engines.
          </p>
        )}
      </fieldset>

      <label className="flex flex-col gap-1">
        <span className="font-semibold">Project name</span>
        <input
          type="text"
          value={p.name}
          disabled={p.creating}
          autoComplete="off"
          spellCheck={false}
          aria-invalid={p.problem !== null}
          aria-describedby="name-problem"
          onChange={(e) => p.onName(e.target.value)}
          className={`${field} font-mono`}
        />
        <span id="name-problem" role="status" className="min-h-4 text-xs text-danger">
          {p.problem}
        </span>
      </label>

      <div className="flex flex-col gap-1">
        <span className="font-semibold">Location</span>
        <div className="flex items-center gap-2">
          <span className="selectable min-w-0 flex-1 break-all font-mono text-xs">
            {p.parentDir || "No folder chosen"}
          </span>
          <Button disabled={p.creating} onClick={p.onChooseLocation}>
            Choose
          </Button>
        </div>
        {target && <p className="text-xs text-muted">The project goes in {target}</p>}
      </div>

      <fieldset className="flex flex-col gap-2" disabled={p.creating}>
        <legend className="mb-1 font-semibold">Rendering</legend>
        <Choice
          name="renderer"
          label="Deferred"
          hint="The default. Needed for Lumen and Nanite."
          checked={p.renderer === "deferred"}
          onChange={() => p.onRenderer("deferred")}
        />
        <Choice
          name="renderer"
          label="Forward"
          hint="Cheaper on lower-end GPUs and good for VR. Lumen does not run with it."
          checked={p.renderer === "forward"}
          onChange={() => p.onRenderer("forward")}
        />
        <Check
          label="Hardware ray tracing"
          hint="Needs a GPU that supports it, and adds shader compile time."
          checked={p.rayTracing}
          onChange={p.onRayTracing}
        />
      </fieldset>

      {p.maps.length > 1 && (
        <label className="flex flex-col gap-1">
          <span className="font-semibold">Starting level</span>
          <select
            value={p.startMap}
            disabled={p.creating}
            onChange={(e) => p.onStartMap(e.target.value)}
            className={field}
          >
            <option value="">The template's own</option>
            {p.maps.map((map) => (
              <option key={map} value={map}>
                {map.replace(/^\/Game\//, "").split(".")[0]}
              </option>
            ))}
          </select>
          <span className="text-xs text-muted">
            Some templates ship a level for each variant, and every level sets its own game mode.
            The editor opens on this level and the game starts on it.
          </span>
        </label>
      )}

      <fieldset className="flex flex-col gap-2" disabled={p.creating}>
        <legend className="mb-1 font-semibold">Target platforms</legend>
        <div className="flex flex-wrap gap-x-4 gap-y-1">
          {PLATFORMS.map(([id, label]) => (
            <Check
              key={id}
              label={label}
              checked={p.platforms.includes(id)}
              onChange={(on) =>
                p.onPlatforms(on ? [...p.platforms, id] : p.platforms.filter((x) => x !== id))
              }
            />
          ))}
        </div>
        <span className="text-xs text-muted">
          {p.platforms.length === 0
            ? "None chosen keeps the template's own list, which is usually every platform."
            : "Packaging is limited to these."}
        </span>
      </fieldset>

      {p.profiles.length > 0 && (
        <label className="flex flex-col gap-1">
          <span className="font-semibold">Configuration profile</span>
          <select
            value={p.profile}
            disabled={p.creating}
            onChange={(e) => p.onProfile(e.target.value)}
            className={field}
          >
            <option value="">Keep the template's settings</option>
            {p.profiles.map((profile) => (
              <option key={profile.id} value={profile.id}>
                {profile.name}, {profile.tagline.toLowerCase()}
              </option>
            ))}
          </select>
          <span className="text-xs text-muted">
            {p.profiles.find((profile) => profile.id === p.profile)?.summary ??
              "Nothing is changed. You can apply a profile later under Configuration."}
            {p.profile && " The renderer and ray tracing choices above stay as you set them."}
          </span>
        </label>
      )}

      <fieldset className="flex flex-col gap-2" disabled={p.creating}>
        <legend className="mb-1 font-semibold">Also create</legend>
        <Check
          label="Git repository with a .gitignore"
          hint="Skips Binaries, Intermediate, Saved and DerivedDataCache."
          checked={p.initGit}
          onChange={p.onInitGit}
        />
        <Check
          label="Perforce ignore file"
          hint="Writes a .p4ignore. A depot cannot be created from here."
          checked={p.perforce}
          onChange={p.onPerforce}
        />
        <Check label="README.md" checked={p.writeReadme} onChange={p.onWriteReadme} />
        <Check label="Open in Unreal when it is done" checked={p.openAfter} onChange={p.onOpenAfter} />
      </fieldset>

      <Button variant="primary" type="submit" disabled={!p.ready}>
        {p.creating ? "Creating" : "Create project"}
      </Button>

      {p.onDeleteTemplate && <DeleteTemplate onDelete={p.onDeleteTemplate} disabled={p.creating} />}
    </form>
  );
}
