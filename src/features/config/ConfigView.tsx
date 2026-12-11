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

      <div className="@container flex min-h-0 flex-1 flex-col gap-8 overflow-y-auto px-6 pb-6">
        {loading && (
          <p role="status" className="text-muted">
            Reading the project's Config folder.
          </p>
        )}

        {done && (
          <p role="status" className="card px-4 py-3 text-accent">
            {done}
          </p>
        )}

        {overview && (
          <>
            {overview.editorOpen && (
              <p role="status" className="card px-4 py-3 text-warn">
                Unreal Editor has this project open. It can overwrite changed files when it saves,
                so close it before applying.
              </p>
            )}

            <section aria-labelledby="profiles-heading">
              <h2 id="profiles-heading" className="text-xl font-bold">
                Profiles
              </h2>
              <p className="mt-1 max-w-prose text-muted">
                A profile fills in several settings at once. Nothing is written until you review
                the change, and you can adjust any value first.
              </p>
              <p className="mt-2 max-w-prose text-muted">{overview.recommendation.reason}</p>
              <ul className="mt-3 grid gap-3 @2xl:grid-cols-3">
                {overview.profiles.map((profile) => {
                  const loaded = profileName === profile.name;
                  return (
                    <li
                      key={profile.id}
                      className={`card flex flex-col items-start gap-2 p-4 ${loaded ? "border-accent" : ""}`}
                    >
                      <h3 className="card-title">{profile.name}</h3>
                      <p className="font-semibold">{profile.tagline}</p>
                      <p className="flex-1 text-muted">{profile.summary}</p>
                      {profile.id === overview.recommendation.profileId && (
                        <span className="chip text-accent">Suggested for this machine</span>
                      )}
                      <Button
                        aria-label={`Use the ${profile.name} profile`}
                        aria-pressed={loaded}
                        onClick={() => stageProfile(profile)}
                        className="mt-1 w-full"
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
                <section key={category} aria-labelledby={`cat-${category}`}>
                  <h2 id={`cat-${category}`} className="mb-3 text-xl font-bold">
                    {categoryLabel[category]}
                  </h2>
                  <ul className="card divide-y divide-line overflow-hidden">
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
