import { useEffect, useMemo, useState } from "react";
import { EmptyState } from "../../components/EmptyState";
import * as api from "../../lib/api";
import type { ConfigProfile, Renderer, TemplateInfo } from "../../lib/types";
import { useCreator } from "../../store/creator";
import { useEngines } from "../../store/engines";
import { CreateForm } from "./CreateForm";
import { TemplateList } from "./TemplateList";

const LOCATION_KEY = "uemanager.newProjectLocation";

export function CreateView() {
  const { engines, loaded, toolchain, toolchainChecked, checkToolchain } = useEngines();
  const { creating, create, templatesVersion, deleteTemplate } = useCreator();
  // Newest first, so the default is the engine most people want.
  const usable = useMemo(
    () =>
      engines
        .filter((e) => e.editorReady && e.version)
        .sort((a, b) =>
          (b.version ?? "").localeCompare(a.version ?? "", undefined, { numeric: true }),
        ),
    [engines],
  );

  const [engineId, setEngineId] = useState<number | null>(null);
  const [templates, setTemplates] = useState<TemplateInfo[] | null>(null);
  const [templateKey, setTemplateKey] = useState<string | null>(null);
  const [useCpp, setUseCpp] = useState(false);
  const [name, setName] = useState("");
  const [parentDir, setParentDir] = useState(() => localStorage.getItem(LOCATION_KEY) ?? "");
  const [renderer, setRenderer] = useState<Renderer>("deferred");
  const [rayTracing, setRayTracing] = useState(false);
  const [profiles, setProfiles] = useState<ConfigProfile[]>([]);
  const [profile, setProfile] = useState("");
  const [maps, setMaps] = useState<string[]>([]);
  const [startMap, setStartMap] = useState("");
  const [platforms, setPlatforms] = useState<string[]>([]);
  const [perforce, setPerforce] = useState(false);
  const [initGit, setInitGit] = useState(true);
  const [writeReadme, setWriteReadme] = useState(true);
  const [openAfter, setOpenAfter] = useState(true);
  const [problem, setProblem] = useState<string | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);

  const engine = usable.find((e) => e.id === engineId) ?? usable[0];
  const template = templates?.find((t) => t.key === templateKey) ?? templates?.[0];
  const cpp = useCpp && template?.cpp != null;
  const folder = template ? (cpp ? template.cpp : (template.blueprint ?? template.cpp)) : null;
  const wantsCpp = folder !== null && folder === template?.cpp;

  useEffect(() => {
    api.listConfigProfiles().then(setProfiles).catch(() => setProfiles([]));
  }, []);

  useEffect(() => {
    if (!toolchainChecked) void checkToolchain();
  }, [toolchainChecked, checkToolchain]);

  // Templates belong to an engine, so choosing another engine loads its own.
  useEffect(() => {
    if (!engine) return;
    let current = true;
    setTemplates(null);
    setLoadError(null);
    api
      .listTemplates(engine.id)
      .then((found) => current && setTemplates(found))
      .catch((error) => current && setLoadError(String(error)));
    return () => {
      current = false;
    };
  }, [engine?.id, templatesVersion]);

  // A template's levels are its variants, so they are read again for each template chosen.
  useEffect(() => {
    setStartMap("");
    setMaps([]);
    if (!engine || !folder) return;
    let current = true;
    api
      .templateMaps(engine.id, folder, template?.custom ?? false)
      .then((found) => current && setMaps(found))
      .catch(() => current && setMaps([]));
    return () => {
      current = false;
    };
  }, [engine?.id, folder, template?.custom]);

  // The same rules the backend enforces, asked of it, so they cannot drift apart.
  useEffect(() => {
    if (!name || !parentDir) {
      setProblem(null);
      return;
    }
    let current = true;
    const timer = setTimeout(() => {
      api
        .checkNewProject(name, parentDir, wantsCpp)
        .then((found) => current && setProblem(found))
        .catch((error) => current && setProblem(String(error)));
    }, 200);
    return () => {
      current = false;
      clearTimeout(timer);
    };
  }, [name, parentDir, wantsCpp]);

  const chooseLocation = async () => {
    const path = await api.pickProjectLocation();
    if (!path) return;
    localStorage.setItem(LOCATION_KEY, path);
    setParentDir(path);
  };

  if (!loaded) {
    return (
      <EmptyState title="Looking for engines">
        <p role="status" className="text-muted">
          A project is made from an engine's templates.
        </p>
      </EmptyState>
    );
  }

  if (usable.length === 0) {
    return (
      <EmptyState title="No engine to create a project with">
        <p className="max-w-md text-muted">
          Projects are made from the templates an engine ships with. Add an installed engine under
          Engines first. Unreal Editor does not need to be running.
        </p>
      </EmptyState>
    );
  }

  const cppToolsMissing =
    wantsCpp && toolchain !== null && !toolchain.visualStudio.some((vs) => vs.hasCppTools);
  const ready = Boolean(engine && folder && name && parentDir && !problem && !creating);

  const start = () => {
    if (!engine || !folder) return;
    void create(
      { engineId: engine.id, template: folder, custom: template?.custom ?? false, name, parentDir, renderer, rayTracing, initGit, writeReadme, profile: profile || null, startMap: startMap || null, targetPlatforms: platforms, perforce },
      openAfter,
    );
  };

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className="flex min-h-0 flex-1">
        <section className="flex min-w-0 flex-1 flex-col" aria-label="Templates">
          <div className="border-b border-line px-6 py-3">
            <h1 className="text-base font-semibold">Create project</h1>
            <p className="text-muted">
              Pick a template. Unreal Editor and Epic Games Launcher are not needed.
            </p>
          </div>
          <div className="min-h-0 flex-1 overflow-y-auto">
            {loadError && <p className="selectable px-6 py-4 text-danger">{loadError}</p>}
            {!templates && !loadError && (
              <p role="status" className="px-6 py-4 text-muted">
                Reading templates.
              </p>
            )}
            {templates && templates.length === 0 && (
              <p className="px-6 py-4 text-muted">This engine has no project templates.</p>
            )}
            {templates && templates.length > 0 && (
              <TemplateList
                templates={templates}
                selectedKey={template?.key ?? null}
                onSelect={(key) => {
                  setTemplateKey(key);
                  setUseCpp(false);
                }}
              />
            )}
          </div>
        </section>

        {template && engine && (
          <CreateForm
            template={template}
            engines={usable}
            engineId={engine.id}
            onEngine={(id) => {
              setEngineId(id);
              setTemplateKey(null);
            }}
            useCpp={wantsCpp}
            onUseCpp={setUseCpp}
            cppToolsMissing={cppToolsMissing}
            name={name}
            onName={setName}
            parentDir={parentDir}
            onChooseLocation={chooseLocation}
            problem={problem}
            renderer={renderer}
            onRenderer={setRenderer}
            rayTracing={rayTracing}
            onRayTracing={setRayTracing}
            maps={maps}
            startMap={startMap}
            onStartMap={setStartMap}
            platforms={platforms}
            onPlatforms={setPlatforms}
            perforce={perforce}
            onPerforce={setPerforce}
            profiles={profiles}
            profile={profile}
            onProfile={setProfile}
            initGit={initGit}
            onInitGit={setInitGit}
            writeReadme={writeReadme}
            onWriteReadme={setWriteReadme}
            openAfter={openAfter}
            onOpenAfter={setOpenAfter}
            ready={ready}
            creating={creating}
            onCreate={start}
            onDeleteTemplate={template.custom && folder ? () => deleteTemplate(folder) : null}
          />
        )}
      </div>
    </div>
  );
}
