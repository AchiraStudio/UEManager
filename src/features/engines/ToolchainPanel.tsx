import { useEffect } from "react";
import { useEngines } from "../../store/engines";

/** What Unreal needs on this machine to build C++ projects. */
export function ToolchainPanel() {
  const { toolchain, toolchainChecked, checkToolchain } = useEngines();

  useEffect(() => {
    void checkToolchain();
  }, [checkToolchain]);

  return (
    <section aria-labelledby="toolchain-heading" className="border-t border-line px-5 py-5">
      <h2 id="toolchain-heading" className="section-title">
        C++ toolchain
      </h2>
      <p className="mb-3 text-muted">Only C++ projects need this. Blueprint projects do not.</p>

      {!toolchainChecked && <p className="text-muted">Checking.</p>}

      {toolchain && !toolchain.installerFound && (
        <p className="text-warn">
          Visual Studio was not found. C++ projects need Visual Studio with the Desktop development
          with C++ workload.
        </p>
      )}

      {toolchain && toolchain.installerFound && toolchain.visualStudio.length === 0 && (
        <p className="text-warn">The Visual Studio installer is present, but nothing is installed.</p>
      )}

      {toolchain && toolchain.visualStudio.length > 0 && (
        <ul className="divide-y divide-line border-y border-line">
          {toolchain.visualStudio.map((vs) => (
            <li key={vs.path} className="py-2">
              <p>
                <span className="font-semibold">{vs.name}</span>{" "}
                <span className="font-mono text-xs text-muted">{vs.version}</span>
              </p>
              <p className={vs.hasCppTools ? "text-muted" : "text-warn"}>
                {vs.hasCppTools
                  ? "C++ x64 build tools installed"
                  : "C++ x64 build tools missing. Add the Desktop development with C++ workload."}
              </p>
              <p className="selectable break-all font-mono text-xs text-muted">{vs.path}</p>
            </li>
          ))}
        </ul>
      )}

      {toolchain && (
        <p className={`mt-3 ${toolchain.windowsSdks.length === 0 ? "text-warn" : "text-muted"}`}>
          {toolchain.windowsSdks.length === 0
            ? "No Windows 10 or 11 SDK found."
            : `Windows SDK: ${toolchain.windowsSdks.join(", ")}`}
        </p>
      )}
      {toolchain && toolchain.platformSdks.length > 0 && (
        <ul className="mt-3 space-y-1">
          {toolchain.platformSdks.map((sdk) => (
            <li key={sdk.platform}>
              <span className="font-semibold">{sdk.platform}</span>{" "}
              <span className={sdk.found ? "text-muted" : "text-warn"}>
                {sdk.found ? "Ready. " : "Not ready. "}
                {sdk.detail}
              </span>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
