import { useEffect } from "react";
import { Button } from "../../components/Button";
import { EmptyState } from "../../components/EmptyState";
import { ScreenHeader } from "../../components/ScreenHeader";
import { plural } from "../../lib/format";
import { useConfig } from "../../store/config";
import { useLibrary } from "../../store/library";
import { BackupsPanel } from "./BackupsPanel";
import { ReviewPanel } from "./ReviewPanel";
import { SettingRow } from "./SettingRow";
import { CATEGORY_ORDER, categoryLabel, sameAsCurrent } from "./values";

export function ConfigView() {
  const projects = useLibrary((state) => state.projects);
  const {
    projectId,
    overview,
    staged,
    plan,
    planError,
    profileName,
    loading,
    busy,
    done,
    select,
    stageProfile,
    clearStaged,
    review,
  } = useConfig();

  const usable = projects.filter((p) => p.status !== "missing" && p.status !== "broken");
  const current = usable.find((p) => p.id === projectId);

  // Start on the first project, and move off one that was removed or went missing.
  useEffect(() => {
    if (!current && usable.length > 0) void select(usable[0].id);
  }, [current, usable, select]);

  if (usable.length === 0) {
    return (
      <EmptyState title="No project to configure">
        <p className="max-w-md text-muted">
          Settings are read from a project's Config folder. Add a project to the library first.
        </p>
      </EmptyState>
    );
  }

  if (plan || planError) return <ReviewPanel />;

  const settings = overview?.settings ?? [];
  const changing = settings.filter(
    (s) => staged[s.id] !== undefined && !sameAsCurrent(s, staged[s.id]),
  ).length;

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <ScreenHeader
        title="Configuration"
        sub={
          overview
            ? overview.engineVersion
              ? `Unreal Engine ${overview.engineVersion}`
              : overview.engineAssociation
                ? "Source build or custom engine, so no setting is hidden by version"
                : "No engine set, so no setting is hidden by version"
            : undefined
        }
      >
        <label className="flex min-w-48 max-w-xs flex-1 items-center gap-2 text-muted">
          Project
          <select
            className="field text-text"
            value={projectId ?? ""}
            onChange={(e) => void select(Number(e.target.value))}
          >
            {usable.map((project) => (
              <option key={project.id} value={project.id}>
                {project.name}
              </option>
            ))}
          </select>
        </label>
        <Button variant="primary" disabled={changing === 0 || busy} onClick={review}>
          {changing === 0 ? "Review changes" : `Review ${plural(changing, "change")}`}
        </Button>
      </ScreenHeader>

      <div className="min-h-0 flex-1 overflow-y-auto border-t border-line">
        {loading && (
          <p role="status" className="px-5 py-4 text-muted">
            Reading the project's Config folder.
          </p>
        )}

        {done && (
          <p role="status" className="border-b border-line px-5 py-3 text-accent">
            {done}
          </p>
        )}

        {overview && (
          <>
            {overview.editorOpen && (
              <p role="status" className="border-b border-line px-5 py-3 text-warn">
                Unreal Editor has this project open. It can overwrite changed files when it saves,
                so close it before applying.
              </p>
            )}

            <section aria-labelledby="profiles-heading" className="px-5 pt-5 pb-2">
              <h2 id="profiles-heading" className="text-lg font-semibold">
                Profiles
              </h2>
              <p className="mt-1 max-w-prose text-muted">
                A profile fills in several settings at once. Nothing is written until you review
                the change, and you can adjust any value first.
              </p>
              <p className="mt-2 max-w-prose text-muted">{overview.recommendation.reason}</p>
              <ul className="mt-3 divide-y divide-line">
                {overview.profiles.map((profile) => {
                  const loaded = profileName === profile.name;
                  return (
                    <li key={profile.id} className="flex items-center gap-4 py-3">
                      <div className="min-w-0 flex-1">
                        <p className="flex flex-wrap items-baseline gap-x-2">
                          <span className="font-semibold">{profile.name}</span>
                          <span className="text-muted">{profile.tagline}</span>
                          {profile.id === overview.recommendation.profileId && (
                            <span className="text-xs font-semibold text-accent">
                              Suggested for this machine
                            </span>
                          )}
                        </p>
                        <p className="mt-0.5 max-w-prose text-xs text-muted">{profile.summary}</p>
                      </div>
                      <Button
                        aria-label={`Use the ${profile.name} profile`}
                        aria-pressed={loaded}
                        onClick={() => stageProfile(profile)}
                        className="w-24"
                      >
                        {loaded ? "Loaded" : "Use"}
                      </Button>
                    </li>
                  );
                })}
              </ul>
              {changing > 0 && (
                <p className="py-2 text-muted">
                  {profileName ? `${profileName} loaded. ` : ""}
                  <button
                    type="button"
                    className="text-text underline underline-offset-2"
                    onClick={clearStaged}
                  >
                    Discard {plural(changing, "pending change")}
                  </button>
                </p>
              )}
            </section>

            {CATEGORY_ORDER.map((category) => {
              const group = settings.filter((s) => s.category === category);
              if (group.length === 0) return null;
              return (
                <section key={category} aria-labelledby={`cat-${category}`} className="border-t border-line">
                  <h2 id={`cat-${category}`} className="px-5 pt-5 pb-1 text-lg font-semibold">
                    {categoryLabel[category]}
                  </h2>
                  <ul className="divide-y divide-line">
                    {group.map((setting) => (
                      <SettingRow key={setting.id} setting={setting} />
                    ))}
                  </ul>
                </section>
              );
            })}

            <BackupsPanel />
          </>
        )}
      </div>
    </div>
  );
}
