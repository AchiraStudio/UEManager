//! A line diff for showing exactly what a change does to a file.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LineKind {
    Context,
    Added,
    Removed,
    /// Unchanged lines left out between two groups of changes.
    Gap,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DiffLine {
    pub kind: LineKind,
    pub text: String,
    pub old_number: Option<usize>,
    pub new_number: Option<usize>,
}

const CONTEXT: usize = 2;
/// Above this many cells the middle of the file is shown as one replaced block. Edits to a
/// config file are local, so the common start and end are trimmed first and this is rarely hit.
const MAX_CELLS: usize = 16_000_000;

pub fn diff(before: &str, after: &str) -> Vec<DiffLine> {
    let old: Vec<&str> = before.lines().collect();
    let new: Vec<&str> = after.lines().collect();

    let prefix = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let suffix = old[prefix..]
        .iter()
        .rev()
        .zip(new[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let old_mid = &old[prefix..old.len() - suffix];
    let new_mid = &new[prefix..new.len() - suffix];

    let mut ops: Vec<(LineKind, &str)> = old[..prefix]
        .iter()
        .map(|l| (LineKind::Context, *l))
        .collect();
    ops.extend(middle(old_mid, new_mid));
    ops.extend(
        old[old.len() - suffix..]
            .iter()
            .map(|l| (LineKind::Context, *l)),
    );

    number_and_trim(&ops)
}

fn middle<'a>(old: &[&'a str], new: &[&'a str]) -> Vec<(LineKind, &'a str)> {
    if old.is_empty() || new.is_empty() || old.len().saturating_mul(new.len()) > MAX_CELLS {
        let mut ops: Vec<_> = old.iter().map(|l| (LineKind::Removed, *l)).collect();
        ops.extend(new.iter().map(|l| (LineKind::Added, *l)));
        return ops;
    }

    // Longest common subsequence, as lengths of the best match from each position onward.
    let width = new.len() + 1;
    let mut best = vec![0u32; (old.len() + 1) * width];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            best[i * width + j] = if old[i] == new[j] {
                best[(i + 1) * width + j + 1] + 1
            } else {
                best[(i + 1) * width + j].max(best[i * width + j + 1])
            };
        }
    }

    let (mut i, mut j) = (0, 0);
    let mut ops = Vec::new();
    while i < old.len() && j < new.len() {
        if old[i] == new[j] {
            ops.push((LineKind::Context, old[i]));
            i += 1;
            j += 1;
        } else if best[(i + 1) * width + j] >= best[i * width + j + 1] {
            ops.push((LineKind::Removed, old[i]));
            i += 1;
        } else {
            ops.push((LineKind::Added, new[j]));
            j += 1;
        }
    }
    ops.extend(old[i..].iter().map(|l| (LineKind::Removed, *l)));
    ops.extend(new[j..].iter().map(|l| (LineKind::Added, *l)));
    ops
}

/// Numbers the lines, then keeps only the changes and a little context around them.
fn number_and_trim(ops: &[(LineKind, &str)]) -> Vec<DiffLine> {
    let (mut old_no, mut new_no) = (0, 0);
    let numbered: Vec<DiffLine> = ops
        .iter()
        .map(|(kind, text)| {
            let removed = *kind != LineKind::Added;
            let added = *kind != LineKind::Removed;
            old_no += usize::from(removed);
            new_no += usize::from(added);
            DiffLine {
                kind: *kind,
                text: (*text).to_string(),
                old_number: removed.then_some(old_no),
                new_number: added.then_some(new_no),
            }
        })
        .collect();

    let near_change = |index: usize| {
        let from = index.saturating_sub(CONTEXT);
        let to = (index + CONTEXT + 1).min(numbered.len());
        numbered[from..to]
            .iter()
            .any(|l| l.kind != LineKind::Context)
    };

    let mut out = Vec::new();
    let mut skipped = false;
    for (index, line) in numbered.iter().enumerate() {
        if line.kind != LineKind::Context || near_change(index) {
            if skipped && !out.is_empty() {
                out.push(DiffLine {
                    kind: LineKind::Gap,
                    text: String::new(),
                    old_number: None,
                    new_number: None,
                });
            }
            skipped = false;
            out.push(line.clone());
        } else {
            skipped = true;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(lines: &[DiffLine]) -> Vec<(LineKind, &str)> {
        lines.iter().map(|l| (l.kind, l.text.as_str())).collect()
    }

    #[test]
    fn identical_text_has_no_diff() {
        assert!(diff("a\nb\n", "a\nb\n").is_empty());
    }

    #[test]
    fn a_changed_line_is_a_removal_and_an_addition() {
        let lines = diff("[A]\nk=1\nz=1\n", "[A]\nk=2\nz=1\n");
        assert_eq!(
            kinds(&lines),
            [
                (LineKind::Context, "[A]"),
                (LineKind::Removed, "k=1"),
                (LineKind::Added, "k=2"),
                (LineKind::Context, "z=1"),
            ]
        );
        assert_eq!(lines[1].old_number, Some(2));
        assert_eq!(lines[2].new_number, Some(2));
    }

    #[test]
    fn a_new_file_is_all_additions() {
        let lines = diff("", "[A]\nk=1\n");
        assert_eq!(
            kinds(&lines),
            [(LineKind::Added, "[A]"), (LineKind::Added, "k=1")]
        );
        assert_eq!(lines[1].old_number, None);
    }

    #[test]
    fn distant_changes_are_separated_by_a_gap() {
        let old: String = (0..20).map(|i| format!("l{i}\n")).collect();
        let new = old.replace("l2\n", "L2\n").replace("l17\n", "L17\n");
        let lines = diff(&old, &new);
        assert!(lines.iter().any(|l| l.kind == LineKind::Gap));
        assert!(lines.len() < 20);
        assert!(lines.iter().filter(|l| l.kind == LineKind::Context).count() <= 8);
    }

    #[test]
    fn handles_insertions_between_matching_lines() {
        let lines = diff("a\nb\nc\n", "a\nx\nb\nc\n");
        assert_eq!(
            kinds(&lines),
            [
                (LineKind::Context, "a"),
                (LineKind::Added, "x"),
                (LineKind::Context, "b"),
                (LineKind::Context, "c"),
            ]
        );
    }
}
