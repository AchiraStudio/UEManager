//! The settings UEManager knows how to explain and change.
//!
//! Each entry names the file, section and key Unreal reads it from. Every one was checked against
//! Unreal Engine 5.9: the key exists in the engine, the section matches what Epic's own
//! `Base*.ini` files and project templates use, and the choices match the engine's own help
//! text. An `engine_default` is shown only where the engine's `Base*.ini` states it. Nothing
//! outside this list is ever written.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Category {
    Rendering,
    Graphics,
    Performance,
    Memory,
    Physics,
    Audio,
    Networking,
    Packaging,
    Maps,
    Editor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub enum ConfigFile {
    #[serde(rename = "DefaultEngine.ini")]
    Engine,
    #[serde(rename = "DefaultGame.ini")]
    Game,
    #[serde(rename = "DefaultEditor.ini")]
    Editor,
}

impl ConfigFile {
    pub const ALL: [ConfigFile; 3] = [Self::Engine, Self::Game, Self::Editor];
}

impl ConfigFile {
    pub fn file_name(self) -> &'static str {
        match self {
            Self::Engine => "DefaultEngine.ini",
            Self::Game => "DefaultGame.ini",
            Self::Editor => "DefaultEditor.ini",
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Choice {
    pub value: &'static str,
    pub label: &'static str,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Kind {
    /// Written as `True` or `False`, or `1` or `0` when `one_zero` or when the file already
    /// uses digits for that key.
    Bool {
        #[serde(rename = "oneZero")]
        one_zero: bool,
    },
    Int {
        min: i64,
        max: i64,
    },
    Float {
        min: f64,
        max: f64,
    },
    Choice {
        options: &'static [Choice],
    },
    /// A level in the project, written as `/Game/Folder/Name.Name`.
    Map,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Setting {
    pub id: &'static str,
    pub category: Category,
    pub file: ConfigFile,
    pub section: &'static str,
    pub key: &'static str,
    pub kind: Kind,
    pub label: &'static str,
    pub summary: &'static str,
    /// The first engine version that has this setting.
    pub since: (u32, u32),
    /// The editor must be restarted, and shaders may recompile, before it takes effect.
    pub restart: bool,
    /// What the engine uses when a project does not set it, where `Base*.ini` says.
    pub engine_default: Option<&'static str>,
}

impl Kind {
    /// Checks a value and returns it in a canonical form: `True` or `False`, a plain number, or
    /// a choice's own value.
    pub fn canonical(&self, raw: &str) -> Result<String, String> {
        let raw = raw.trim();
        match self {
            Self::Bool { .. } => parse_bool(raw)
                .map(|on| if on { "True" } else { "False" }.to_string())
                .ok_or_else(|| format!("\"{raw}\" is not on or off")),
            Self::Int { min, max } => {
                let value: i64 = raw
                    .parse()
                    .map_err(|_| format!("\"{raw}\" is not a whole number"))?;
                if (*min..=*max).contains(&value) {
                    Ok(value.to_string())
                } else {
                    Err(format!("{value} is outside {min} to {max}"))
                }
            }
            Self::Float { min, max } => {
                let value: f64 = raw
                    .parse()
                    .map_err(|_| format!("\"{raw}\" is not a number"))?;
                if value.is_finite() && (*min..=*max).contains(&value) {
                    Ok(value.to_string())
                } else {
                    Err(format!("{raw} is outside {min} to {max}"))
                }
            }
            Self::Choice { options } => options
                .iter()
                .find(|c| c.value == raw)
                .map(|c| c.value.to_string())
                .ok_or_else(|| format!("\"{raw}\" is not one of the choices")),
            Self::Map => valid_map_path(raw).map(|()| raw.to_string()),
        }
    }

    /// How a canonical value is written. A file that already uses digits for a boolean keeps
    /// using them, so a change does not restyle the line.
    pub fn written(&self, canonical: &str, existing: Option<&str>) -> String {
        let Self::Bool { one_zero } = self else {
            return canonical.to_string();
        };
        let digits = match existing.map(str::trim) {
            Some("0" | "1") => true,
            Some(_) => false,
            None => *one_zero,
        };
        match (canonical == "True", digits) {
            (true, true) => "1".into(),
            (false, true) => "0".into(),
            (true, false) => "True".into(),
            (false, false) => "False".into(),
        }
    }

    /// Whether two raw values mean the same, so `true`, `True` and `1` are not a change.
    pub fn same(&self, a: &str, b: &str) -> bool {
        match (self.canonical(a), self.canonical(b)) {
            (Ok(a), Ok(b)) => match self {
                Self::Float { .. } => a.parse::<f64>().ok() == b.parse::<f64>().ok(),
                _ => a == b,
            },
            _ => a.trim() == b.trim(),
        }
    }
}

/// `/Game/Maps/Entry.Entry`: a mount, folders, and an object name that repeats the asset name.
fn valid_map_path(raw: &str) -> Result<(), String> {
    let ok_char = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '/' | '.');
    let (package, object) = raw
        .split_once('.')
        .ok_or_else(|| "a level looks like /Game/Maps/Name.Name".to_string())?;
    let name = package.rsplit('/').next().unwrap_or_default();
    if !raw.starts_with('/')
        || raw.len() > 240
        || !raw.chars().all(ok_char)
        || raw.contains("//")
        || raw.contains("..")
        || name.is_empty()
        || object != name
    {
        return Err("a level looks like /Game/Maps/Name.Name".into());
    }
    Ok(())
}

pub fn parse_bool(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    }
}

pub fn find(id: &str) -> Option<&'static Setting> {
    SETTINGS.iter().find(|s| s.id == id)
}

const RENDERER: &str = "/Script/Engine.RendererSettings";
const SYSTEM: &str = "SystemSettings";
const PHYSICS: &str = "/Script/Engine.PhysicsSettings";
const PACKAGING: &str = "/Script/UnrealEd.ProjectPackagingSettings";
const NET_DRIVER: &str = "/Script/OnlineSubsystemUtils.IpNetDriver";
const WINDOWS_TARGET: &str = "/Script/WindowsTargetPlatform.WindowsTargetSettings";
const GAME_MAPS: &str = "/Script/EngineSettings.GameMapsSettings";
const VIEWPORT: &str = "/Script/UnrealEd.LevelEditorViewportSettings";
const UE5: (u32, u32) = (5, 0);

const BOOL: Kind = Kind::Bool { one_zero: false };
const BOOL_DIGITS: Kind = Kind::Bool { one_zero: true };

pub static SETTINGS: &[Setting] = &[
    // Rendering
    Setting {
        id: "r.DynamicGlobalIlluminationMethod",
        category: Category::Rendering,
        file: ConfigFile::Engine,
        section: RENDERER,
        key: "r.DynamicGlobalIlluminationMethod",
        kind: Kind::Choice {
            options: &[
                Choice {
                    value: "0",
                    label: "None",
                },
                Choice {
                    value: "1",
                    label: "Lumen",
                },
                Choice {
                    value: "2",
                    label: "Screen Space (SSGI)",
                },
            ],
        },
        label: "Global illumination method",
        summary: "How bounced light is calculated while the game runs. Lumen is dynamic and the most accurate. Screen Space is cheaper but only sees what is on screen. Lumen needs Generate Mesh Distance Fields or hardware ray tracing.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
    Setting {
        id: "r.ReflectionMethod",
        category: Category::Rendering,
        file: ConfigFile::Engine,
        section: RENDERER,
        key: "r.ReflectionMethod",
        kind: Kind::Choice {
            options: &[
                Choice {
                    value: "0",
                    label: "None",
                },
                Choice {
                    value: "1",
                    label: "Lumen",
                },
                Choice {
                    value: "2",
                    label: "Screen Space (SSR)",
                },
            ],
        },
        label: "Reflection method",
        summary: "How reflections are produced. Lumen reflections work with Lumen global illumination and are the most accurate. Screen Space Reflections are cheap but limited to what is on screen. With None, reflections come from reflection captures and the sky light.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
    Setting {
        id: "r.Shadow.Virtual.Enable",
        category: Category::Rendering,
        file: ConfigFile::Engine,
        section: RENDERER,
        key: "r.Shadow.Virtual.Enable",
        kind: BOOL_DIGITS,
        label: "Virtual Shadow Maps",
        summary: "Very detailed shadows that suit Nanite geometry. They cost more GPU time and memory than classic shadow maps.",
        since: UE5,
        restart: true,
        engine_default: None,
    },
    Setting {
        id: "r.AllowStaticLighting",
        category: Category::Rendering,
        file: ConfigFile::Engine,
        section: RENDERER,
        key: "r.AllowStaticLighting",
        kind: BOOL,
        label: "Allow static lighting",
        summary: "Allows baked lighting (lightmaps). Turn it off for a fully dynamic project to skip lightmap data and the shaders that go with it.",
        since: UE5,
        restart: true,
        engine_default: None,
    },
    Setting {
        id: "r.GenerateMeshDistanceFields",
        category: Category::Rendering,
        file: ConfigFile::Engine,
        section: RENDERER,
        key: "r.GenerateMeshDistanceFields",
        kind: BOOL,
        label: "Generate mesh distance fields",
        summary: "Builds a distance field for every mesh. Lumen's software ray tracing and distance field shadows and ambient occlusion need it. It adds build time and memory.",
        since: UE5,
        restart: true,
        engine_default: None,
    },
    Setting {
        id: "r.ForwardShading",
        category: Category::Rendering,
        file: ConfigFile::Engine,
        section: RENDERER,
        key: "r.ForwardShading",
        kind: BOOL,
        label: "Forward shading",
        summary: "Uses the forward renderer instead of the deferred one. It can be faster on weaker GPUs and is the only way to use MSAA, but supports fewer rendering features.",
        since: UE5,
        restart: true,
        engine_default: None,
    },
    Setting {
        id: "r.RayTracing",
        category: Category::Rendering,
        file: ConfigFile::Engine,
        section: RENDERER,
        key: "r.RayTracing",
        kind: BOOL,
        label: "Support hardware ray tracing",
        summary: "Compiles ray tracing shaders and allows hardware ray tracing features. It needs a GPU and driver that support it, and adds shader compile time and memory.",
        since: UE5,
        restart: true,
        engine_default: None,
    },
    // Graphics
    Setting {
        id: "r.AntiAliasingMethod",
        category: Category::Graphics,
        file: ConfigFile::Engine,
        section: RENDERER,
        key: "r.AntiAliasingMethod",
        kind: Kind::Choice {
            options: &[
                Choice {
                    value: "0",
                    label: "None",
                },
                Choice {
                    value: "1",
                    label: "FXAA",
                },
                Choice {
                    value: "2",
                    label: "TAA",
                },
                Choice {
                    value: "3",
                    label: "MSAA (forward renderer only)",
                },
                Choice {
                    value: "4",
                    label: "TSR",
                },
            ],
        },
        label: "Anti-aliasing method",
        summary: "TSR gives the best image for its cost and is the engine's default. TAA is cheaper. FXAA is cheapest and softer. MSAA is only available with the desktop forward renderer.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
    Setting {
        id: "r.DefaultFeature.MotionBlur",
        category: Category::Graphics,
        file: ConfigFile::Engine,
        section: RENDERER,
        key: "r.DefaultFeature.MotionBlur",
        kind: BOOL,
        label: "Motion blur by default",
        summary: "The motion blur setting used wherever a post process volume does not choose one.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
    Setting {
        id: "r.DefaultFeature.AutoExposure",
        category: Category::Graphics,
        file: ConfigFile::Engine,
        section: RENDERER,
        key: "r.DefaultFeature.AutoExposure",
        kind: BOOL,
        label: "Auto exposure by default",
        summary: "Lets the camera adapt to bright and dark areas, like an eye, wherever a post process volume does not choose otherwise.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
    Setting {
        id: "r.DefaultFeature.Bloom",
        category: Category::Graphics,
        file: ConfigFile::Engine,
        section: RENDERER,
        key: "r.DefaultFeature.Bloom",
        kind: BOOL,
        label: "Bloom by default",
        summary: "The glow around bright lights, used wherever a post process volume does not choose one.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
    Setting {
        id: "r.DefaultFeature.AmbientOcclusion",
        category: Category::Graphics,
        file: ConfigFile::Engine,
        section: RENDERER,
        key: "r.DefaultFeature.AmbientOcclusion",
        kind: BOOL,
        label: "Ambient occlusion by default",
        summary: "Screen space shading in creases and corners, used wherever a post process volume does not choose one.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
    // Performance
    Setting {
        id: "t.MaxFPS",
        category: Category::Performance,
        file: ConfigFile::Engine,
        section: SYSTEM,
        key: "t.MaxFPS",
        kind: Kind::Int { min: 0, max: 1000 },
        label: "Frame rate cap",
        summary: "Caps the frame rate. 0 means no cap. A cap saves power and heat and keeps frame times steadier. This applies on every platform.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
    Setting {
        id: "r.VSync",
        category: Category::Performance,
        file: ConfigFile::Engine,
        section: SYSTEM,
        key: "r.VSync",
        kind: BOOL_DIGITS,
        label: "Vertical sync",
        summary: "Waits for the display to refresh before showing a frame. It prevents tearing and can add input latency. This applies on every platform.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
    Setting {
        id: "bSmoothFrameRate",
        category: Category::Performance,
        file: ConfigFile::Engine,
        section: "/Script/Engine.Engine",
        key: "bSmoothFrameRate",
        kind: BOOL,
        label: "Smooth frame rate",
        summary: "Keeps the frame rate inside the smoothed frame rate range to reduce visible stutter.",
        since: UE5,
        restart: false,
        engine_default: Some("False"),
    },
    // Memory
    Setting {
        id: "gc.TimeBetweenPurgingPendingKillObjects",
        category: Category::Memory,
        file: ConfigFile::Engine,
        section: "/Script/Engine.GarbageCollectionSettings",
        key: "gc.TimeBetweenPurgingPendingKillObjects",
        kind: Kind::Float {
            min: 1.0,
            max: 600.0,
        },
        label: "Seconds between garbage collections",
        summary: "How long the game waits between garbage collection passes. Longer gaps mean fewer hitches, but unused objects hold memory for longer.",
        since: UE5,
        restart: false,
        engine_default: Some("61.1"),
    },
    // Physics
    Setting {
        id: "bSubstepping",
        category: Category::Physics,
        file: ConfigFile::Engine,
        section: PHYSICS,
        key: "bSubstepping",
        kind: BOOL,
        label: "Physics substepping",
        summary: "Splits a long frame into smaller physics steps so the simulation stays stable at low frame rates. It costs extra CPU when frames are slow.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
    Setting {
        id: "MaxSubstepDeltaTime",
        category: Category::Physics,
        file: ConfigFile::Engine,
        section: PHYSICS,
        key: "MaxSubstepDeltaTime",
        kind: Kind::Float {
            min: 0.001,
            max: 0.05,
        },
        label: "Longest substep, in seconds",
        summary: "The most time one physics substep may cover. Smaller steps are more stable and cost more. 0.016667 is 60 steps a second. Used when substepping is on.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
    Setting {
        id: "MaxSubsteps",
        category: Category::Physics,
        file: ConfigFile::Engine,
        section: PHYSICS,
        key: "MaxSubsteps",
        kind: Kind::Int { min: 1, max: 16 },
        label: "Most substeps per frame",
        summary: "Caps the extra physics work in one frame. When a frame needs more, the simulation runs slower instead. Used when substepping is on.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
    Setting {
        id: "DefaultGravityZ",
        category: Category::Physics,
        file: ConfigFile::Engine,
        section: PHYSICS,
        key: "DefaultGravityZ",
        kind: Kind::Float {
            min: -100_000.0,
            max: 100_000.0,
        },
        label: "Gravity",
        summary: "Gravity along the Z axis in centimeters per second squared. Negative pulls down. Earth is about -980.",
        since: UE5,
        restart: false,
        engine_default: Some("-980"),
    },
    // Audio
    Setting {
        id: "AudioMaxChannels",
        category: Category::Audio,
        file: ConfigFile::Engine,
        section: WINDOWS_TARGET,
        key: "AudioMaxChannels",
        kind: Kind::Int { min: 0, max: 512 },
        label: "Most sounds playing at once (Windows)",
        summary: "How many sounds can play at the same time on Windows. 0 leaves the choice to the engine. More sounds use more CPU.",
        since: UE5,
        restart: true,
        engine_default: None,
    },
    Setting {
        id: "AudioNumSourceWorkers",
        category: Category::Audio,
        file: ConfigFile::Engine,
        section: WINDOWS_TARGET,
        key: "AudioNumSourceWorkers",
        kind: Kind::Int { min: 0, max: 16 },
        label: "Audio source worker threads (Windows)",
        summary: "How many worker threads process sound sources on Windows. 0 uses none. More workers spread the work and use more CPU.",
        since: UE5,
        restart: true,
        engine_default: Some("4"),
    },
    // Networking
    Setting {
        id: "NetServerMaxTickRate",
        category: Category::Networking,
        file: ConfigFile::Engine,
        section: NET_DRIVER,
        key: "NetServerMaxTickRate",
        kind: Kind::Int { min: 1, max: 240 },
        label: "Server network update rate",
        summary: "How many times a second a server updates the network. Higher is more responsive and costs more CPU and bandwidth.",
        since: UE5,
        restart: false,
        engine_default: Some("30"),
    },
    Setting {
        id: "MaxClientRate",
        category: Category::Networking,
        file: ConfigFile::Engine,
        section: NET_DRIVER,
        key: "MaxClientRate",
        kind: Kind::Int {
            min: 1_000,
            max: 100_000_000,
        },
        label: "Most data per client on a LAN, bytes a second",
        summary: "The most data a server sends to one client each second over a local network.",
        since: UE5,
        restart: false,
        engine_default: Some("100000"),
    },
    Setting {
        id: "MaxInternetClientRate",
        category: Category::Networking,
        file: ConfigFile::Engine,
        section: NET_DRIVER,
        key: "MaxInternetClientRate",
        kind: Kind::Int {
            min: 1_000,
            max: 100_000_000,
        },
        label: "Most data per client over the internet, bytes a second",
        summary: "The most data a server sends to one client each second over the internet.",
        since: UE5,
        restart: false,
        engine_default: Some("100000"),
    },
    Setting {
        id: "TotalNetBandwidth",
        category: Category::Networking,
        file: ConfigFile::Game,
        section: "/Script/Engine.GameNetworkManager",
        key: "TotalNetBandwidth",
        kind: Kind::Int {
            min: 1_000,
            max: 1_000_000_000,
        },
        label: "Total server bandwidth, bytes a second",
        summary: "The bandwidth the game network manager treats as available for all clients together.",
        since: UE5,
        restart: false,
        engine_default: Some("32000"),
    },
    // Packaging
    Setting {
        id: "BuildConfiguration",
        category: Category::Packaging,
        file: ConfigFile::Game,
        section: PACKAGING,
        key: "BuildConfiguration",
        kind: Kind::Choice {
            options: &[
                Choice {
                    value: "PPBC_DebugGame",
                    label: "DebugGame",
                },
                Choice {
                    value: "PPBC_Development",
                    label: "Development",
                },
                Choice {
                    value: "PPBC_Test",
                    label: "Test",
                },
                Choice {
                    value: "PPBC_Shipping",
                    label: "Shipping",
                },
            ],
        },
        label: "Packaging build configuration",
        summary: "The configuration Package Project builds. Shipping strips logging and developer tools and is what to release. Development keeps them for testing.",
        since: UE5,
        restart: false,
        engine_default: Some("PPBC_Development"),
    },
    Setting {
        id: "UsePakFile",
        category: Category::Packaging,
        file: ConfigFile::Game,
        section: PACKAGING,
        key: "UsePakFile",
        kind: BOOL,
        label: "Use pak files",
        summary: "Packs cooked content into pak files instead of leaving thousands of loose files.",
        since: UE5,
        restart: false,
        engine_default: Some("True"),
    },
    Setting {
        id: "bUseIoStore",
        category: Category::Packaging,
        file: ConfigFile::Game,
        section: PACKAGING,
        key: "bUseIoStore",
        kind: BOOL,
        label: "Use IoStore",
        summary: "Stores cooked content in IoStore containers, which are built for fast loading.",
        since: UE5,
        restart: false,
        engine_default: Some("True"),
    },
    Setting {
        id: "bCompressed",
        category: Category::Packaging,
        file: ConfigFile::Game,
        section: PACKAGING,
        key: "bCompressed",
        kind: BOOL,
        label: "Compress packaged content",
        summary: "Makes packaged content smaller on disk and to download, for a little extra CPU while loading.",
        since: UE5,
        restart: false,
        engine_default: Some("True"),
    },
    Setting {
        id: "bShareMaterialShaderCode",
        category: Category::Packaging,
        file: ConfigFile::Game,
        section: PACKAGING,
        key: "bShareMaterialShaderCode",
        kind: BOOL,
        label: "Share material shader code",
        summary: "Shares shader code between materials in a packaged build, which makes the package smaller.",
        since: UE5,
        restart: false,
        engine_default: Some("True"),
    },
    // More rendering and graphics
    Setting {
        id: "r.Lumen.TraceMeshSDFs",
        category: Category::Rendering,
        file: ConfigFile::Engine,
        section: RENDERER,
        key: "r.Lumen.TraceMeshSDFs",
        kind: BOOL_DIGITS,
        label: "Lumen traces mesh distance fields",
        summary: "Lets Lumen's software ray tracing use each mesh's own distance field for detailed nearby lighting. Turn it off to rely on the coarser global distance field and save GPU time.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
    Setting {
        id: "r.DefaultFeature.LensFlare",
        category: Category::Graphics,
        file: ConfigFile::Engine,
        section: RENDERER,
        key: "r.DefaultFeature.LensFlare",
        kind: BOOL,
        label: "Lens flare by default",
        summary: "Streaks of light across the lens from bright sources, used wherever a post process volume does not choose one.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
    Setting {
        id: "DefaultGraphicsRHI",
        category: Category::Graphics,
        file: ConfigFile::Engine,
        section: WINDOWS_TARGET,
        key: "DefaultGraphicsRHI",
        kind: Kind::Choice {
            options: &[
                Choice {
                    value: "DefaultGraphicsRHI_Default",
                    label: "Engine default",
                },
                Choice {
                    value: "DefaultGraphicsRHI_DX11",
                    label: "DirectX 11",
                },
                Choice {
                    value: "DefaultGraphicsRHI_DX12",
                    label: "DirectX 12",
                },
                Choice {
                    value: "DefaultGraphicsRHI_Vulkan",
                    label: "Vulkan",
                },
            ],
        },
        label: "Graphics API on Windows",
        summary: "The graphics API a packaged Windows game starts with. DirectX 12 is needed for Lumen hardware ray tracing and is what new projects use. DirectX 11 is the most compatible with older GPUs.",
        since: UE5,
        restart: true,
        engine_default: None,
    },
    // More performance and physics
    Setting {
        id: "bUseFixedFrameRate",
        category: Category::Performance,
        file: ConfigFile::Engine,
        section: "/Script/Engine.Engine",
        key: "bUseFixedFrameRate",
        kind: BOOL,
        label: "Fixed frame rate",
        summary: "Runs the game as if every frame took the same time, which is useful for recording and for deterministic tests. It does not make the game faster.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
    Setting {
        id: "FixedFrameRate",
        category: Category::Performance,
        file: ConfigFile::Engine,
        section: "/Script/Engine.Engine",
        key: "FixedFrameRate",
        kind: Kind::Float {
            min: 1.0,
            max: 1000.0,
        },
        label: "Fixed frame rate value",
        summary: "The frame rate used when the fixed frame rate setting is on.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
    Setting {
        id: "bTickPhysicsAsync",
        category: Category::Physics,
        file: ConfigFile::Engine,
        section: PHYSICS,
        key: "bTickPhysicsAsync",
        kind: BOOL,
        label: "Tick physics asynchronously",
        summary: "Runs physics on its own fixed step, separate from the frame rate. It gives steadier simulation and moves some physics work off the game thread.",
        since: UE5,
        restart: true,
        engine_default: None,
    },
    // Default maps
    Setting {
        id: "EditorStartupMap",
        category: Category::Maps,
        file: ConfigFile::Engine,
        section: GAME_MAPS,
        key: "EditorStartupMap",
        kind: Kind::Map,
        label: "Level the editor opens",
        summary: "The level Unreal Editor loads when this project opens.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
    Setting {
        id: "GameDefaultMap",
        category: Category::Maps,
        file: ConfigFile::Engine,
        section: GAME_MAPS,
        key: "GameDefaultMap",
        kind: Kind::Map,
        label: "Level the game starts on",
        summary: "The level a packaged game, or Play, starts on. A level names its own game mode, so choosing another level can change how the game plays.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
    // Editor
    Setting {
        id: "bUseDistanceScaledCameraSpeed",
        category: Category::Editor,
        file: ConfigFile::Editor,
        section: VIEWPORT,
        key: "bUseDistanceScaledCameraSpeed",
        kind: BOOL,
        label: "Scale camera speed with distance",
        summary: "Makes the viewport camera move faster when far from what you are looking at, and slower up close.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
    Setting {
        id: "bTransparentBoxSelection",
        category: Category::Editor,
        file: ConfigFile::Editor,
        section: VIEWPORT,
        key: "bTransparentBoxSelection",
        kind: BOOL,
        label: "Transparent box selection",
        summary: "Draws the selection box in the viewport see-through, so you can see what you are selecting.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
    Setting {
        id: "bInvertMiddleMousePan",
        category: Category::Editor,
        file: ConfigFile::Editor,
        section: VIEWPORT,
        key: "bInvertMiddleMousePan",
        kind: BOOL,
        label: "Invert middle mouse panning",
        summary: "Reverses the direction the viewport pans when dragging with the middle mouse button.",
        since: UE5,
        restart: false,
        engine_default: None,
    },
];

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn ids_and_locations_are_unique() {
        let ids: HashSet<_> = SETTINGS.iter().map(|s| s.id).collect();
        assert_eq!(ids.len(), SETTINGS.len());
        let places: HashSet<_> = SETTINGS
            .iter()
            .map(|s| (s.file.file_name(), s.section, s.key))
            .collect();
        assert_eq!(places.len(), SETTINGS.len());
    }

    #[test]
    fn every_engine_default_is_a_valid_value() {
        for setting in SETTINGS {
            if let Some(default) = setting.engine_default {
                assert!(
                    setting.kind.canonical(default).is_ok(),
                    "{}: default {default} is not valid for its own kind",
                    setting.id
                );
            }
        }
    }

    #[test]
    fn no_text_uses_an_em_dash() {
        for setting in SETTINGS {
            assert!(!setting.label.contains('\u{2014}') && !setting.summary.contains('\u{2014}'));
        }
    }

    #[test]
    fn booleans_are_canonical_and_written_in_the_files_own_style() {
        let kind = Kind::Bool { one_zero: false };
        assert_eq!(kind.canonical(" true ").unwrap(), "True");
        assert_eq!(kind.canonical("0").unwrap(), "False");
        assert!(kind.canonical("maybe").is_err());
        assert_eq!(kind.written("True", None), "True");
        assert_eq!(kind.written("True", Some("0")), "1");
        assert_eq!(kind.written("False", Some("True")), "False");
        assert_eq!(Kind::Bool { one_zero: true }.written("False", None), "0");
    }

    #[test]
    fn numbers_and_choices_are_range_checked() {
        let int = Kind::Int { min: 1, max: 16 };
        assert_eq!(int.canonical("6").unwrap(), "6");
        assert!(int.canonical("0").is_err());
        assert!(int.canonical("2.5").is_err());
        let float = Kind::Float {
            min: 0.001,
            max: 0.05,
        };
        assert!(float.canonical("0.016667").is_ok());
        assert!(float.canonical("NaN").is_err());
        assert!(float.canonical("1").is_err());
        let choice = &find("r.AntiAliasingMethod").unwrap().kind;
        assert_eq!(choice.canonical("4").unwrap(), "4");
        assert!(choice.canonical("9").is_err());
    }

    #[test]
    fn equivalent_spellings_are_not_a_change() {
        let kind = Kind::Bool { one_zero: false };
        assert!(kind.same("true", "1"));
        assert!(!kind.same("True", "False"));
        let float = Kind::Float {
            min: 0.0,
            max: 100.0,
        };
        assert!(float.same("61", "61.0"));
    }
}
