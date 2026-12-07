import { useEffect } from "react";
import { Button } from "../../components/Button";
import { EmptyState } from "../../components/EmptyState";
import { ScreenHeader } from "../../components/ScreenHeader";
import { plural } from "../../lib/format";
import { stepTint } from "../../lib/spectrum";
import { useConfig } from "../../store/config";
import { useLibrary } from "../../store/library";
import { BackupsPanel } from "./BackupsPanel";
import { ReviewPanel } from "./ReviewPanel";
import { SettingRow } from "./SettingRow";
import { CATEGORY_ORDER, categoryLabel, sameAsCurrent } from "./values";

/** Where each profile sits on the spectrum. */
const PROFILE_STEP: Record<string, number> = {
  cinematic: 6,
  balanced: 3,
  performance: 1,
  development: 4,
};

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
        <select
          aria-label="Project"
          className="field max-w-xs flex-1"
          value={projectId ?? ""}
          onChange={(e) => void select(Number(e.target.value))}
        >
          {usable.map((project) => (
            <option key={project.id} value={project.id}>
              {project.name}
            </option>
          ))}
        </select>
        <Button variant="primary" disabled={changing === 0 || busy} onClick={review}>
          {changing === 0 ? "Review changes" : `Review ${plural(changing, "change")}`}
        </Button>
      </ScreenHeader>

      <div className="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-5 pb-5">
        {loading && (
          <p role="status" className="card px-5 py-4 text-muted">
            Reading the project's Config folder.
          </p>
        )}

        {done && (
          <p role="status" className="card px-5 py-3 text-accent">
            {done}
          </p>
        )}

        {overview && (
          <>
            {overview.editorOpen && (
              <p role="status" className="card px-5 py-3 text-warn">
                Unreal Editor has this project open. It can overwrite changed files when it saves,
                so close it before applying.
              </p>
            )}

            <section aria-labelledby="profiles-heading" className="card p-6">
              <h2 id="profiles-heading" className="text-lg font-bold">
                Profiles
              </h2>
              <p className="mt-1 max-w-prose text-muted">
                A profile fills in several settings at once. Nothing is written until you review
                the change, and you can adjust any value first.
              </p>
              <p className="mt-2 max-w-prose">
                <span className="font-semibold">
                  Suggested for this machine:{" "}
                  {overview.profiles.find((p) => p.id === overview.recommendation.profileId)?.name}
                  .
                </span>{" "}
                <span className="text-muted">{overview.recommendation.reason}</span>
              </p>
              <ul className="mt-3 grid gap-3 md:grid-cols-2">
                {overview.profiles.map((profile) => (
                  <li
                    key={profile.id}
                    style={{ background: stepTint(PROFILE_STEP[profile.id] ?? 0) }}
                    className={`flex flex-col gap-2 rounded-2xl p-4 text-tint-ink shadow-[var(--drop)] ${
                      profileName === profile.name ? "outline-2 outline-offset-2 outline-text" : ""
                    }`}
                  >
                    <p className="flex flex-wrap items-center gap-x-2 gap-y-1">
                      <span className="font-semibold">{profile.name}</span>
                      <span className="text-tint-ink/80">{profile.tagline}</span>
                      {profile.id === overview.recommendation.profileId && (
                        <span className="pill">Suggested</span>
                      )}
                    </p>
                    <p className="flex-1 text-tint-ink/80">{profile.summary}</p>
                    <Button
                      variant="dark"
                      className="self-start"
                      aria-label={`Use the ${profile.name} profile`}
                      onClick={() => stageProfile(profile)}
                    >
                      Use this profile
                    </Button>
                  </li>
                ))}
              </ul>
              {changing > 0 && (
                <p className="mt-3 text-muted">
                  {profileName ? `${profileName} loaded. ` : ""}
                  <button
                    type="button"
                    className="cursor-pointer text-text underline underline-offset-2"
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
                <section key={category} aria-labelledby={`cat-${category}`} className="card shrink-0 overflow-hidden">
                  <h2
                    id={`cat-${category}`}
                    className="flex items-baseline gap-2 border-b border-line px-6 py-4 text-lg font-bold"
                  >
                    {categoryLabel[category]}
                    <span className="text-xs font-normal text-muted">{group.length}</span>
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
