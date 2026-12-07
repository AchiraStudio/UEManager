//! Starting points that set several related settings together. A profile only proposes values.
//! They are reviewed and applied like any other change, never written on their own.

use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: &'static str,
    pub name: &'static str,
    pub tagline: &'static str,
    pub summary: &'static str,
    /// Setting ids with the value each one takes.
    #[serde(serialize_with = "pairs")]
    pub values: &'static [(&'static str, &'static str)],
}

fn pairs<S: serde::Serializer>(
    values: &&'static [(&'static str, &'static str)],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    use serde::ser::SerializeSeq;
    let mut seq = serializer.serialize_seq(Some(values.len()))?;
    for (id, value) in values.iter() {
        seq.serialize_element(&serde_json::json!({ "id": id, "value": value }))?;
    }
    seq.end()
}

pub static PROFILES: &[Profile] = &[
    Profile {
        id: "cinematic",
        name: "Cinematic Quality",
        tagline: "Visual quality first",
        summary: "Lumen lighting and reflections, Virtual Shadow Maps, TSR, and the post process defaults on. For renders, trailers and strong GPUs.",
        values: &[
            ("r.DynamicGlobalIlluminationMethod", "1"),
            ("r.ReflectionMethod", "1"),
            ("r.GenerateMeshDistanceFields", "True"),
            ("r.Shadow.Virtual.Enable", "True"),
            ("r.AntiAliasingMethod", "4"),
            ("r.DefaultFeature.MotionBlur", "True"),
            ("r.DefaultFeature.AutoExposure", "True"),
            ("r.DefaultFeature.Bloom", "True"),
            ("r.DefaultFeature.AmbientOcclusion", "True"),
        ],
    },
    Profile {
        id: "balanced",
        name: "Balanced",
        tagline: "Recommended default",
        summary: "Lumen and Virtual Shadow Maps with TSR, and motion blur off. Modern Unreal look at a sensible cost.",
        values: &[
            ("r.DynamicGlobalIlluminationMethod", "1"),
            ("r.ReflectionMethod", "1"),
            ("r.GenerateMeshDistanceFields", "True"),
            ("r.Shadow.Virtual.Enable", "True"),
            ("r.AntiAliasingMethod", "4"),
            ("r.DefaultFeature.MotionBlur", "False"),
            ("r.DefaultFeature.AutoExposure", "True"),
            ("r.DefaultFeature.Bloom", "True"),
            ("r.DefaultFeature.AmbientOcclusion", "True"),
        ],
    },
    Profile {
        id: "performance",
        name: "Performance",
        tagline: "Frame rate first",
        summary: "Screen space lighting and reflections, classic shadow maps, TAA, and no ray tracing, distance fields, motion blur or ambient occlusion. Cheaper and steadier frames.",
        values: &[
            ("r.DynamicGlobalIlluminationMethod", "2"),
            ("r.ReflectionMethod", "2"),
            ("r.GenerateMeshDistanceFields", "False"),
            ("r.RayTracing", "False"),
            ("r.Shadow.Virtual.Enable", "False"),
            ("r.AntiAliasingMethod", "2"),
            ("r.DefaultFeature.MotionBlur", "False"),
            ("r.DefaultFeature.AmbientOcclusion", "False"),
        ],
    },
    Profile {
        id: "development",
        name: "Development",
        tagline: "Fast iteration",
        summary: "Screen space lighting, classic shadow maps, no ray tracing and no distance fields, so shaders and meshes compile faster and the editor stays responsive. Packaging stays on Development.",
        values: &[
            ("r.DynamicGlobalIlluminationMethod", "2"),
            ("r.ReflectionMethod", "2"),
            ("r.GenerateMeshDistanceFields", "False"),
            ("r.RayTracing", "False"),
            ("r.Shadow.Virtual.Enable", "False"),
            ("r.AntiAliasingMethod", "2"),
            ("r.DefaultFeature.MotionBlur", "False"),
            ("BuildConfiguration", "PPBC_Development"),
        ],
    },
];

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::config::registry;

    #[test]
    fn every_profile_value_is_a_real_valid_setting() {
        for profile in PROFILES {
            let mut seen = HashSet::new();
            for (id, value) in profile.values {
                let setting = registry::find(id)
                    .unwrap_or_else(|| panic!("{}: unknown setting {id}", profile.id));
                assert!(
                    setting.kind.canonical(value).is_ok(),
                    "{}: {value} is not valid for {id}",
                    profile.id
                );
                assert!(seen.insert(*id), "{}: {id} appears twice", profile.id);
            }
        }
    }

    #[test]
    fn profiles_do_not_contradict_themselves() {
        // Lumen needs distance fields, so no profile selects Lumen with them turned off.
        for profile in PROFILES {
            let get = |id: &str| {
                profile
                    .values
                    .iter()
                    .find(|(i, _)| *i == id)
                    .map(|(_, v)| *v)
            };
            let lumen = get("r.DynamicGlobalIlluminationMethod") == Some("1")
                || get("r.ReflectionMethod") == Some("1");
            if lumen {
                assert_ne!(
                    get("r.GenerateMeshDistanceFields"),
                    Some("False"),
                    "{}",
                    profile.id
                );
            }
        }
    }

    #[test]
    fn ids_are_unique_and_text_has_no_em_dash() {
        let ids: HashSet<_> = PROFILES.iter().map(|p| p.id).collect();
        assert_eq!(ids.len(), PROFILES.len());
        for p in PROFILES {
            assert!(!p.summary.contains('\u{2014}') && !p.tagline.contains('\u{2014}'));
        }
    }
}
