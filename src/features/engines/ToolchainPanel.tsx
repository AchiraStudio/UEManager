import { useEffect, type ReactNode } from "react";
import { useEngines } from "../../store/engines";

/** One thing a build needs: its name, whether it is there, and what that means. */
function Tool({ name, ready, children }: { name: string; ready: boolean; children: ReactNode }) {
  return (
    <li className="card flex flex-col overflow-hidden">
      <div className="flex items-center justify-between gap-3 border-b border-line px-4 py-3">
        <h3 className="card-title">{name}</h3>
        <span className={`chip ${ready ? "text-ok" : "text-warn"}`}>{ready ? "Ready" : "Not ready"}</span>
      </div>
      <div className="flex flex-col items-start gap-2 px-4 py-3">{children}</div>
    </li>
  );
}

/** What Unreal needs on this machine to build C++ projects. */
export function ToolchainPanel() {
  const { toolchain, toolchainChecked, checkToolchain } = useEngines();

  useEffect(() => {
    void checkToolchain();
  }, [checkToolchain]);

  return (
    <section aria-labelledby="toolchain-heading">
      <h2 id="toolchain-heading" className="text-xl font-bold">
        C++ toolchain
      </h2>
      <p className="mt-0.5 mb-3 text-muted">Only C++ projects need this. Blueprint projects do not.</p>

      {!toolchainChecked && <p className="text-muted">Checking.</p>}

      {toolchain && (
        <ul className="grid items-start gap-3 @2xl:grid-cols-2">
          {toolchain.visualStudio.length === 0 && (
            <Tool name="Visual Studio" ready={false}>
              <p>
                {toolchain.installerFound
                  ? "The Visual Studio installer is present, but nothing is installed."
                  : "Visual Studio was not found."}
              </p>
              <p className="text-muted">
                C++ projects need Visual Studio with the Desktop development with C++ workload.
              </p>
            </Tool>
          )}
          {toolchain.visualStudio.map((vs) => (
            <Tool key={vs.path} name={vs.name} ready={vs.hasCppTools}>
              <p>
                {vs.hasCppTools
                  ? "C++ x64 build tools installed"
                  : "C++ x64 build tools missing. Add the Desktop development with C++ workload."}
              </p>
              <p className="text-muted">Version {vs.version}</p>
              <p className="selectable path">{vs.path}</p>
            </Tool>
          ))}
          <Tool name="Windows SDK" ready={toolchain.windowsSdks.length > 0}>
            {toolchain.windowsSdks.length === 0 ? (
              <p>No Windows 10 or 11 SDK found.</p>
            ) : (
              <>
                <p>Installed versions</p>
                <p className="flex flex-wrap gap-1.5">
                  {toolchain.windowsSdks.map((version) => (
                    <span key={version} className="selectable path">
                      {version}
                    </span>
                  ))}
                </p>
              </>
            )}
          </Tool>
          {toolchain.platformSdks.map((sdk) => (
            <Tool key={sdk.platform} name={sdk.platform} ready={sdk.found}>
              <p className="selectable break-words">{sdk.detail}</p>
            </Tool>
          ))}
        </ul>
      )}
    </section>
  );
}
