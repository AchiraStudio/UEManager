//! What a project's folder says about it beyond the descriptor: renderer, graphics API,
//! packaging configuration, source control and whether a Visual Studio solution exists.
//! Everything is read, nothing is written, and a value is left out when the file does not say.

use std::path::Path;

use serde::Serialize;

use crate::config::ini::IniDoc;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Facts {
    /// `Deferred` or `Forward`, from `DefaultEngine.ini`.
    pub renderer: Option<&'static str>,
    pub graphics_api: Option<String>,
    pub build_configuration: Option<String>,
    /// Which version control systems left their marks in the project folder.
    pub source_control: Vec<&'static str>,
    pub solution: bool,
    /// Other code editors found on this machine that can open the project.
    pub ides: Vec<super::ide::Ide>,
}

const RENDERER: &str = "/Script/Engine.RendererSettings";
const WINDOWS_TARGET: &str = "/Script/WindowsTargetPlatform.WindowsTargetSettings";
const PACKAGING: &str = "/Script/UnrealEd.ProjectPackagingSettings";

fn read_ini(path: &Path) -> Option<IniDoc> {
    std::fs::read_to_string(path)
        .ok()
        .map(|t| IniDoc::parse(&t))
}

pub fn read(dir: &Path, name: &str) -> Facts {
    let engine = read_ini(&dir.join("Config/DefaultEngine.ini"));
    let game = read_ini(&dir.join("Config/DefaultGame.ini"));

    let renderer =
        engine.as_ref().map(
            |doc| match doc.get(RENDERER, "r.ForwardShading").as_deref() {
                Some(v) if v.eq_ignore_ascii_case("true") || v == "1" => "Forward",
                _ => "Deferred",
            },
        );
    let graphics_api = engine
        .as_ref()
        .and_then(|doc| doc.get(WINDOWS_TARGET, "DefaultGraphicsRHI"))
        .map(|v| graphics_api_label(&v));
    let build_configuration = game
        .as_ref()
        .and_then(|doc| doc.get(PACKAGING, "BuildConfiguration"))
        .map(|v| v.trim_start_matches("PPBC_").to_string());

    let mut source_control = Vec::new();
    if dir.join(".git").exists() {
        source_control.push("Git");
    }
    if dir.join(".p4config").is_file() || dir.join(".p4ignore").is_file() {
        source_control.push("Perforce");
    }
    if dir.join(".svn").is_dir() {
        source_control.push("Subversion");
    }

    Facts {
        renderer,
        graphics_api,
        build_configuration,
        source_control,
        solution: dir.join(format!("{name}.sln")).is_file(),
        ides: super::ide::detect(),
    }
}

/// The id Unreal gives a project in `DefaultGame.ini`. A folder copied by hand keeps it, which
/// is how copies of one project are recognised.
pub fn project_id(dir: &Path) -> Option<String> {
    read_ini(&dir.join("Config/DefaultGame.ini"))?
        .get("/Script/EngineSettings.GeneralProjectSettings", "ProjectID")
        .map(|id| id.trim().to_ascii_uppercase())
        .filter(|id| !id.is_empty())
}

fn graphics_api_label(raw: &str) -> String {
    match raw.trim() {
        "DefaultGraphicsRHI_DX12" => "DirectX 12".into(),
        "DefaultGraphicsRHI_DX11" => "DirectX 11".into(),
        "DefaultGraphicsRHI_Vulkan" => "Vulkan".into(),
        "DefaultGraphicsRHI_Default" => "Engine default".into(),
        other => other.trim_start_matches("DefaultGraphicsRHI_").to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn reads_what_the_config_files_say() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("Config")).unwrap();
        fs::write(
            dir.path().join("Config/DefaultEngine.ini"),
            "[/Script/Engine.RendererSettings]\nr.ForwardShading=True\n[/Script/WindowsTargetPlatform.WindowsTargetSettings]\nDefaultGraphicsRHI=DefaultGraphicsRHI_DX12\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("Config/DefaultGame.ini"),
            "[/Script/UnrealEd.ProjectPackagingSettings]\nBuildConfiguration=PPBC_Shipping\n",
        )
        .unwrap();
        fs::create_dir(dir.path().join(".git")).unwrap();
        fs::write(dir.path().join(".p4config"), "").unwrap();
        fs::write(dir.path().join("Game.sln"), "").unwrap();

        let facts = read(dir.path(), "Game");
        assert_eq!(facts.renderer, Some("Forward"));
        assert_eq!(facts.graphics_api.as_deref(), Some("DirectX 12"));
        assert_eq!(facts.build_configuration.as_deref(), Some("Shipping"));
        assert_eq!(facts.source_control, ["Git", "Perforce"]);
        assert!(facts.solution);
    }

    #[test]
    fn says_nothing_when_the_files_are_absent() {
        let dir = tempfile::tempdir().unwrap();
        let facts = read(dir.path(), "Game");
        assert_eq!(facts.renderer, None);
        assert_eq!(facts.graphics_api, None);
        assert!(facts.source_control.is_empty() && !facts.solution);
    }

    #[test]
    fn a_project_without_the_forward_setting_is_deferred() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("Config")).unwrap();
        fs::write(
            dir.path().join("Config/DefaultEngine.ini"),
            "[Other]\nk=1\n",
        )
        .unwrap();
        assert_eq!(read(dir.path(), "G").renderer, Some("Deferred"));
    }

    #[test]
    fn the_project_id_is_read_and_normalised() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("Config")).unwrap();
        assert_eq!(project_id(dir.path()), None);
        fs::write(
            dir.path().join("Config/DefaultGame.ini"),
            "[/Script/EngineSettings.GeneralProjectSettings]\nProjectID=ab12-CD\n",
        )
        .unwrap();
        assert_eq!(project_id(dir.path()).as_deref(), Some("AB12-CD"));
    }
}
