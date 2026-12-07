import type { SettingState } from "../../lib/types";
import { useConfig } from "../../store/config";
import { rangeHint, readable, sameAsCurrent } from "./values";

const FIELD =
  "h-9 w-full min-w-0 rounded-md border border-line bg-surface px-2 disabled:opacity-45";

function Editor({ setting, value }: { setting: SettingState; value: string }) {
  const stage = useConfig((state) => state.stage);
  const maps = useConfig((state) => state.overview?.maps ?? []);
  const kind = setting.kind;
  const label = `New value for ${setting.label}`;
  const disabled = !setting.applicable;

  if (kind.type === "map") {
    // The current level stays choosable even when it is not in Content, such as an engine map.
    const options = [...maps];
    if (setting.current && !options.includes(setting.current)) options.unshift(setting.current);
    return (
      <select
        aria-label={label}
        className={FIELD}
        disabled={disabled || options.length === 0}
        value={value}
        onChange={(e) => stage(setting.id, e.target.value === "" ? null : e.target.value)}
      >
        <option value="">{options.length === 0 ? "No levels found" : "Leave as it is"}</option>
        {options.map((map) => (
          <option key={map} value={map}>
            {map.replace(/^\/Game\//, "").split(".")[0]}
          </option>
        ))}
      </select>
    );
  }

  if (kind.type === "bool" || kind.type === "choice") {
    const options =
      kind.type === "bool"
        ? [
            { value: "True", label: "On" },
            { value: "False", label: "Off" },
          ]
        : kind.options;
    return (
      <select
        aria-label={label}
        className={FIELD}
        disabled={disabled}
        value={value}
        onChange={(e) => stage(setting.id, e.target.value === "" ? null : e.target.value)}
      >
        <option value="">Leave as it is</option>
        {options.map((o) => (
          <option key={o.value} value={o.value}>
            {o.label}
          </option>
        ))}
      </select>
    );
  }

  return (
    <input
      aria-label={label}
      className={`${FIELD} font-mono`}
      disabled={disabled}
      inputMode="decimal"
      placeholder="Leave as it is"
      value={value}
      onChange={(e) => stage(setting.id, e.target.value.trim() === "" ? null : e.target.value)}
    />
  );
}

export function SettingRow({ setting }: { setting: SettingState }) {
  const staged = useConfig((state) => state.staged[setting.id]);
  const changing = staged !== undefined && !sameAsCurrent(setting, staged);
  const range = rangeHint(setting.kind);

  return (
    <li
      className={`grid gap-x-6 gap-y-2 border-l-2 px-6 py-3 md:grid-cols-[1fr_16rem] ${
        changing ? "border-accent bg-raised/40" : "border-transparent"
      } ${setting.applicable ? "" : "opacity-60"}`}
    >
      <div className="min-w-0">
        <p className="font-semibold">{setting.label}</p>
        <p className="mt-0.5 max-w-prose text-muted">{setting.summary}</p>
        <p className="selectable mt-1 break-all font-mono text-xs text-muted">
          {setting.file} / {setting.section} / {setting.key}
        </p>
        {!setting.applicable && (
          <p className="mt-1 text-warn">
            Needs Unreal Engine {setting.since[0]}.{setting.since[1]} or newer.
          </p>
        )}
        {setting.restart && setting.applicable && (
          <p className="mt-1 text-xs text-muted">Needs an editor restart.</p>
        )}
      </div>

      <div className="flex min-w-0 flex-col gap-1">
        <p>
          <span className="text-muted">Now: </span>
          <span className="font-semibold">{readable(setting, setting.current)}</span>
          {setting.current === null && setting.engineDefault !== null && (
            <span className="text-muted">
              {" "}
              (engine default {readable(setting, setting.engineDefault)})
            </span>
          )}
        </p>
        <Editor setting={setting} value={staged ?? ""} />
        {range && <p className="text-xs text-muted">{range}</p>}
      </div>
    </li>
  );
}
