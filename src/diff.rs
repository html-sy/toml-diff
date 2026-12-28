use crate::value::ConfigValue;

/// Options controlling semantic diff comparison.
#[derive(Debug, Clone, Default)]
pub struct DiffOptions {
    pub ignore_paths: Vec<String>,
    pub ignore_array_order: bool,
}

/// A single semantic difference between two configuration documents.
#[derive(Debug, Clone, PartialEq)]
pub enum DiffEntry {
    Added {
        path: String,
        value: ConfigValue,
    },
    Removed {
        path: String,
        value: ConfigValue,
    },
    Changed {
        path: String,
        old: ConfigValue,
        new: ConfigValue,
    },
}

impl DiffEntry {
    pub fn path(&self) -> &str {
        match self {
            DiffEntry::Added { path, .. }
            | DiffEntry::Removed { path, .. }
            | DiffEntry::Changed { path, .. } => path,
        }
    }

    pub fn kind(&self) -> &'static str {
        match self {
            DiffEntry::Added { .. } => "added",
            DiffEntry::Removed { .. } => "removed",
            DiffEntry::Changed { .. } => "changed",
        }
    }
}

/// Computes the semantic diff between `old` and `new`.
pub fn diff_values(old: &ConfigValue, new: &ConfigValue, options: &DiffOptions) -> Vec<DiffEntry> {
    let mut diffs = Vec::new();
    compare("", old, new, options, &mut diffs);
    diffs
}

fn is_ignored(path: &str, options: &DiffOptions) -> bool {
    options.ignore_paths.iter().any(|prefix| {
        path == prefix
            || path
                .strip_prefix(prefix)
                .map(|rest| rest.starts_with('.') || rest.starts_with('['))
                .unwrap_or(false)
    })
}

fn join_path(base: &str, key: &str) -> String {
    if base.is_empty() {
        key.to_string()
    } else {
        format!("{}.{}", base, key)
    }
}

fn compare(
    path: &str,
    old: &ConfigValue,
    new: &ConfigValue,
    options: &DiffOptions,
    diffs: &mut Vec<DiffEntry>,
) {
    if !path.is_empty() && is_ignored(path, options) {
        return;
    }

    match (old, new) {
        (ConfigValue::Table(old_map), ConfigValue::Table(new_map)) => {
            for (key, old_val) in old_map {
                let child_path = join_path(path, key);
                if is_ignored(&child_path, options) {
                    continue;
                }
                match new_map.get(key) {
                    Some(new_val) => compare(&child_path, old_val, new_val, options, diffs),
                    None => diffs.push(DiffEntry::Removed {
                        path: child_path,
                        value: old_val.clone(),
                    }),
                }
            }
            for (key, new_val) in new_map {
                let child_path = join_path(path, key);
                if is_ignored(&child_path, options) {
                    continue;
                }
                if !old_map.contains_key(key) {
                    diffs.push(DiffEntry::Added {
                        path: child_path,
                        value: new_val.clone(),
                    });
                }
            }
        }
        (ConfigValue::Array(old_arr), ConfigValue::Array(new_arr)) => {
            if options.ignore_array_order {
                let mut old_sorted: Vec<String> =
                    old_arr.iter().map(ConfigValue::to_compact_string).collect();
                let mut new_sorted: Vec<String> =
                    new_arr.iter().map(ConfigValue::to_compact_string).collect();
                old_sorted.sort();
                new_sorted.sort();
                if old_sorted != new_sorted {
                    diffs.push(DiffEntry::Changed {
                        path: path.to_string(),
                        old: old.clone(),
                        new: new.clone(),
                    });
                }
            } else {
                let max_len = old_arr.len().max(new_arr.len());
                for i in 0..max_len {
                    let elem_path = format!("{}[{}]", path, i);
                    match (old_arr.get(i), new_arr.get(i)) {
                        (Some(o), Some(n)) => compare(&elem_path, o, n, options, diffs),
                        (Some(o), None) => diffs.push(DiffEntry::Removed {
                            path: elem_path,
                            value: o.clone(),
                        }),
                        (None, Some(n)) => diffs.push(DiffEntry::Added {
                            path: elem_path,
                            value: n.clone(),
                        }),
                        (None, None) => {}
                    }
                }
            }
        }
        _ => {
            if old != new {
                diffs.push(DiffEntry::Changed {
                    path: path.to_string(),
                    old: old.clone(),
                    new: new.clone(),
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toml_parser::parse_toml;

    #[test]
    fn ignores_key_order_and_comments() {
        let a = parse_toml("# comment\nb = 2\na = 1\n").unwrap();
        let b = parse_toml("a = 1\nb = 2\n").unwrap();
        let diffs = diff_values(&a, &b, &DiffOptions::default());
        assert!(diffs.is_empty());
    }

    #[test]
    fn detects_added_removed_and_changed() {
        let a = parse_toml("[pkg]\nname = \"x\"\nversion = \"1.0\"\n").unwrap();
        let b = parse_toml("[pkg]\nversion = \"2.0\"\nedition = \"2021\"\n").unwrap();
        let diffs = diff_values(&a, &b, &DiffOptions::default());
        assert_eq!(diffs.len(), 3);
        assert!(diffs.iter().any(|d| d.kind() == "removed" && d.path() == "pkg.name"));
        assert!(diffs.iter().any(|d| d.kind() == "changed" && d.path() == "pkg.version"));
        assert!(diffs.iter().any(|d| d.kind() == "added" && d.path() == "pkg.edition"));
    }
}
