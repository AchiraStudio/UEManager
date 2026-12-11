//! Works out which installed engine a project's `EngineAssociation` refers to.

#[derive(Debug, Clone)]
pub struct EngineFacts {
    pub id: i64,
    pub path: String,
    pub key: Option<String>,
    pub major_minor: Option<(u32, u32)>,
    pub ready: bool,
    pub installed: bool,
}

/// Returns the engine id, or `None` when no listed engine matches.
///
/// Order: the registered key (a version or a source-build GUID), then an engine folder given
/// as a path, then a `major.minor` version. Ready and prebuilt engines win ties.
pub fn resolve(association: &str, engines: &[EngineFacts]) -> Option<i64> {
    let wanted = association.trim();
    if wanted.is_empty() {
        return None;
    }
    let same = |a: &str, b: &str| {
        a.trim_matches(['{', '}'])
            .eq_ignore_ascii_case(b.trim_matches(['{', '}']))
    };

    let by_key = engines
        .iter()
        .find(|e| e.key.as_deref().is_some_and(|key| same(key, wanted)));
    if let Some(engine) = by_key {
        return Some(engine.id);
    }

    let comparable = |path: &str| {
        path.replace('\\', "/")
            .trim_end_matches('/')
            .to_ascii_lowercase()
    };
    let wanted_path = comparable(wanted);
    let by_path = engines.iter().find(|e| comparable(&e.path) == wanted_path);
    if let Some(engine) = by_path {
        return Some(engine.id);
    }

    let version = parse_major_minor(wanted)?;
    engines
        .iter()
        .filter(|e| e.major_minor == Some(version))
        .max_by_key(|e| (e.ready, e.installed))
        .map(|e| e.id)
}

fn parse_major_minor(text: &str) -> Option<(u32, u32)> {
    let mut parts = text.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    Some((major, minor))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine(id: i64, key: Option<&str>, version: Option<(u32, u32)>) -> EngineFacts {
        EngineFacts {
            id,
            path: format!(r"F:\E{id}"),
            key: key.map(String::from),
            major_minor: version,
            ready: true,
            installed: true,
        }
    }

    #[test]
    fn matches_the_registered_key() {
        let engines = [
            engine(1, Some("5.8"), Some((5, 8))),
            engine(2, Some("5.9"), Some((5, 9))),
        ];
        assert_eq!(resolve("5.9", &engines), Some(2));
    }

    #[test]
    fn matches_a_source_build_guid_with_or_without_braces() {
        let engines = [engine(7, Some("{ABC-123}"), Some((5, 9)))];
        assert_eq!(resolve("{abc-123}", &engines), Some(7));
        assert_eq!(resolve("ABC-123", &engines), Some(7));
    }

    #[test]
    fn falls_back_to_the_version_for_engines_without_a_key() {
        let engines = [engine(3, None, Some((5, 6)))];
        assert_eq!(resolve("5.6", &engines), Some(3));
    }

    #[test]
    fn prefers_a_ready_engine_on_a_version_tie() {
        let mut broken = engine(1, None, Some((5, 6)));
        broken.ready = false;
        let engines = [broken, engine(2, None, Some((5, 6)))];
        assert_eq!(resolve("5.6", &engines), Some(2));
    }

    #[test]
    fn matches_an_engine_given_as_a_path() {
        let engines = [engine(4, None, None)];
        assert_eq!(resolve(r"f:\e4\", &engines), Some(4));
        assert_eq!(resolve("F:/E4", &engines), Some(4));
    }

    #[test]
    fn nothing_matches_an_uninstalled_or_empty_association() {
        let engines = [engine(1, Some("5.9"), Some((5, 9)))];
        assert_eq!(resolve("4.27", &engines), None);
        assert_eq!(resolve("", &engines), None);
        assert_eq!(resolve("{SOMETHING}", &engines), None);
    }
}
