//! The machine's memory and graphics cards, and which profile suits them.
//!
//! The rule is simple and the reason is always shown, so it reads as advice and not as a verdict.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Gpu {
    pub name: String,
    /// Dedicated video memory in gigabytes, when the driver reports it.
    pub vram_gb: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hardware {
    pub ram_gb: Option<f64>,
    pub gpus: Vec<Gpu>,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Recommendation {
    pub profile_id: &'static str,
    pub reason: String,
}

const GB: f64 = 1024.0 * 1024.0 * 1024.0;

/// The card with the most video memory, since that is the one Unreal will use.
fn best_vram(hardware: &Hardware) -> Option<f64> {
    hardware
        .gpus
        .iter()
        .filter_map(|g| g.vram_gb)
        .max_by(|a, b| a.total_cmp(b))
}

pub fn recommend(hardware: &Hardware) -> Recommendation {
    let vram = best_vram(hardware);
    let ram = hardware.ram_gb;

    let (Some(vram), Some(ram)) = (vram, ram) else {
        return Recommendation {
            profile_id: "balanced",
            reason: "The video memory or system memory could not be read, so Balanced is suggested as the safe middle.".into(),
        };
    };

    // A 16 GB machine reports about 15.9 GB usable, so the line sits a little under 16.
    if vram < 6.0 || ram < 15.0 {
        let limit = if vram < 6.0 {
            format!("{vram:.0} GB of video memory")
        } else {
            format!("{ram:.0} GB of system memory")
        };
        Recommendation {
            profile_id: "performance",
            reason: format!(
                "This machine has {limit}. Lumen and Virtual Shadow Maps need more than that to stay smooth, so Performance keeps frame times down."
            ),
        }
    } else {
        Recommendation {
            profile_id: "balanced",
            reason: format!(
                "{vram:.0} GB of video memory and {ram:.0} GB of system memory run Lumen and Virtual Shadow Maps well, so Balanced fits. Cinematic Quality is there for renders and trailers."
            ),
        }
    }
}

#[cfg(windows)]
pub fn detect() -> Hardware {
    Hardware {
        ram_gb: total_memory().map(|bytes| bytes as f64 / GB),
        gpus: gpus(),
    }
}

#[cfg(not(windows))]
pub fn detect() -> Hardware {
    Hardware::default()
}

#[cfg(windows)]
fn total_memory() -> Option<u64> {
    #[repr(C)]
    struct MemoryStatus {
        length: u32,
        memory_load: u32,
        total_phys: u64,
        avail_phys: u64,
        total_page_file: u64,
        avail_page_file: u64,
        total_virtual: u64,
        avail_virtual: u64,
        avail_extended_virtual: u64,
    }
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(status: *mut MemoryStatus) -> i32;
    }
    let mut status = MemoryStatus {
        length: std::mem::size_of::<MemoryStatus>() as u32,
        memory_load: 0,
        total_phys: 0,
        avail_phys: 0,
        total_page_file: 0,
        avail_page_file: 0,
        total_virtual: 0,
        avail_virtual: 0,
        avail_extended_virtual: 0,
    };
    // SAFETY: `status` is a correctly sized, initialised struct that outlives the call.
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    (ok != 0).then_some(status.total_phys)
}

/// Display adapters from the driver registry. The 64-bit memory size is used because the
/// adapter size WMI reports stops at 4 GB.
#[cfg(windows)]
fn gpus() -> Vec<Gpu> {
    use winreg::RegKey;
    use winreg::enums::HKEY_LOCAL_MACHINE;

    let Ok(class) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(
        r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}",
    ) else {
        return Vec::new();
    };
    class
        .enum_keys()
        .flatten()
        .filter(|name| name.len() == 4 && name.chars().all(|c| c.is_ascii_digit()))
        .filter_map(|name| {
            let key = class.open_subkey(name).ok()?;
            let name: String = key.get_value("DriverDesc").ok()?;
            let vram = key
                .get_value::<u64, _>("HardwareInformation.qwMemorySize")
                .ok()
                .filter(|bytes| *bytes > 0)
                .map(|bytes| bytes as f64 / GB);
            Some(Gpu {
                name,
                vram_gb: vram,
            })
        })
        .collect()
}

/// Whether Unreal Editor is running with this project open, from its command line.
#[cfg(windows)]
pub fn editor_has_open(project_file: &std::path::Path) -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let output = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "Get-CimInstance Win32_Process -Filter \"Name='UnrealEditor.exe'\" | ForEach-Object { $_.CommandLine }",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let Ok(output) = output else { return false };
    command_lines_mention(&String::from_utf8_lossy(&output.stdout), project_file)
}

#[cfg(not(windows))]
pub fn editor_has_open(_project_file: &std::path::Path) -> bool {
    false
}

fn normalise(text: &str) -> String {
    text.replace('\\', "/").to_lowercase()
}

pub fn command_lines_mention(lines: &str, project_file: &std::path::Path) -> bool {
    let wanted = normalise(&project_file.to_string_lossy());
    normalise(lines).contains(&wanted)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn machine(ram: Option<f64>, vram: &[Option<f64>]) -> Hardware {
        Hardware {
            ram_gb: ram,
            gpus: vram
                .iter()
                .map(|v| Gpu {
                    name: "GPU".into(),
                    vram_gb: *v,
                })
                .collect(),
        }
    }

    #[test]
    fn a_small_card_gets_the_performance_profile_with_the_reason() {
        let rec = recommend(&machine(Some(32.0), &[Some(4.0)]));
        assert_eq!(rec.profile_id, "performance");
        assert!(rec.reason.contains("4 GB of video memory"));
    }

    #[test]
    fn little_system_memory_also_gets_performance() {
        let rec = recommend(&machine(Some(8.0), &[Some(12.0)]));
        assert_eq!(rec.profile_id, "performance");
        assert!(rec.reason.contains("8 GB of system memory"));
    }

    #[test]
    fn a_16_gb_machine_that_reports_15_9_is_not_treated_as_low_on_memory() {
        let rec = recommend(&machine(Some(15.87), &[Some(16.0)]));
        assert_eq!(rec.profile_id, "balanced");
    }

    #[test]
    fn the_best_card_decides_when_there_are_two() {
        let rec = recommend(&machine(Some(32.0), &[Some(0.5), Some(16.0)]));
        assert_eq!(rec.profile_id, "balanced");
    }

    #[test]
    fn an_unreadable_machine_gets_the_safe_middle() {
        let rec = recommend(&machine(None, &[]));
        assert_eq!(rec.profile_id, "balanced");
        assert!(rec.reason.contains("could not be read"));
    }

    #[test]
    fn every_recommendation_names_a_real_profile() {
        for hw in [
            machine(Some(8.0), &[Some(2.0)]),
            machine(Some(64.0), &[Some(24.0)]),
            machine(None, &[]),
        ] {
            let id = recommend(&hw).profile_id;
            assert!(crate::config::profiles::PROFILES.iter().any(|p| p.id == id));
        }
    }

    #[test]
    fn a_command_line_matches_the_project_in_either_slash_style() {
        let lines = "\"F:\\Unreal\\UE_5.9\\Engine\\Binaries\\Win64\\UnrealEditor.exe\" \"F:/Unreal/Projects/Game/Game.uproject\" -log";
        assert!(command_lines_mention(
            lines,
            std::path::Path::new(r"f:\unreal\projects\game\game.uproject")
        ));
        assert!(!command_lines_mention(
            lines,
            std::path::Path::new(r"F:\Other\Other.uproject")
        ));
    }

    #[cfg(windows)]
    #[test]
    fn this_machine_reports_some_memory() {
        assert!(detect().ram_gb.is_some_and(|gb| gb > 1.0));
    }
}
