//! Whether a project can be opened with a chosen engine, and what to know first.
//!
//! This only compares what is on disk. Unreal still does the real work of converting assets, so
//! the advice is about backups and direction, not a promise that a conversion will succeed.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Level {
    /// Same version, nothing to know.
    Ok,
    /// It will open, but read the notes.
    Caution,
    /// Unreal would refuse, or it cannot work.
    Blocked,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Compatibility {
    pub level: Level,
    pub notes: Vec<String>,
}

pub struct Facts {
    /// The project's `major.minor`, when its association is a version.
    pub project: Option<(u32, u32)>,
    pub project_is_cpp: bool,
    pub engine: Option<(u32, u32)>,
    /// None when Visual Studio was not looked for.
    pub cpp_tools: Option<bool>,
}

pub fn check(facts: &Facts) -> Compatibility {
    let mut level = Level::Ok;
    let mut notes = Vec::new();
    let mut raise = |to: Level| {
        if matches!(
            (level, to),
            (Level::Ok, _) | (Level::Caution, Level::Blocked)
        ) {
            level = to;
        }
    };

    match (facts.project, facts.engine) {
        (Some(project), Some(engine)) if engine < project => {
            raise(Level::Blocked);
            notes.push(format!(
                "This project was made with Unreal Engine {}.{}. An older engine ({}.{}) cannot open it, because assets cannot be converted backwards.",
                project.0, project.1, engine.0, engine.1
            ));
        }
        (Some(project), Some(engine)) if engine.0 > project.0 => {
            raise(Level::Caution);
            notes.push(format!(
                "Moving from Unreal Engine {}.{} to {}.{} is a major upgrade. Unreal converts the assets and the project cannot go back afterwards, so copy the project first.",
                project.0, project.1, engine.0, engine.1
            ));
        }
        (Some(project), Some(engine)) if engine > project => {
            raise(Level::Caution);
            notes.push(format!(
                "Unreal Engine {}.{} will ask to convert this {}.{} project. Assets saved afterwards cannot be opened by the older engine, so copy the project first.",
                engine.0, engine.1, project.0, project.1
            ));
        }
        (None, _) => {
            raise(Level::Caution);
            notes.push(
                "The project does not name an engine version, so UEManager cannot tell whether this engine is older or newer than it.".into(),
            );
        }
        (_, None) => {
            raise(Level::Caution);
            notes.push("This engine's version could not be read.".into());
        }
        _ => {}
    }

    if facts.project_is_cpp && facts.cpp_tools == Some(false) {
        raise(Level::Caution);
        notes.push(
            "This is a C++ project and no Visual Studio with the C++ x64 build tools was found. It can open only if its binaries are already built."
                .into(),
        );
    }

    Compatibility { level, notes }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(project: Option<(u32, u32)>, engine: Option<(u32, u32)>) -> Facts {
        Facts {
            project,
            project_is_cpp: false,
            engine,
            cpp_tools: None,
        }
    }

    #[test]
    fn the_same_version_has_nothing_to_note() {
        let result = check(&facts(Some((5, 9)), Some((5, 9))));
        assert_eq!(
            result,
            Compatibility {
                level: Level::Ok,
                notes: vec![]
            }
        );
    }

    #[test]
    fn an_older_engine_is_blocked() {
        let result = check(&facts(Some((5, 9)), Some((5, 8))));
        assert_eq!(result.level, Level::Blocked);
        assert!(result.notes[0].contains("older engine"));
    }

    #[test]
    fn a_newer_minor_and_a_newer_major_are_cautions_with_different_words() {
        let minor = check(&facts(Some((5, 8)), Some((5, 9))));
        assert_eq!(minor.level, Level::Caution);
        assert!(minor.notes[0].contains("ask to convert"));
        let major = check(&facts(Some((4, 27)), Some((5, 9))));
        assert_eq!(major.level, Level::Caution);
        assert!(major.notes[0].contains("major upgrade"));
    }

    #[test]
    fn an_unknown_project_version_is_a_caution_not_a_block() {
        let result = check(&facts(None, Some((5, 9))));
        assert_eq!(result.level, Level::Caution);
    }

    #[test]
    fn a_cpp_project_without_build_tools_is_noted_and_never_lowers_a_block() {
        let mut f = facts(Some((5, 9)), Some((5, 9)));
        f.project_is_cpp = true;
        f.cpp_tools = Some(false);
        assert_eq!(check(&f).level, Level::Caution);
        f.engine = Some((5, 8));
        assert_eq!(check(&f).level, Level::Blocked);
        f.cpp_tools = Some(true);
        f.engine = Some((5, 9));
        assert_eq!(check(&f).level, Level::Ok);
    }
}
