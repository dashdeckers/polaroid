//! The groups of a plugin: one JSON file each in its directory `groups`, read and never run.

use std::fs;
use std::path::Path;

use polaroid_core::{Group, Name, Node, parse};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::find::listed;
use crate::plugin::{RULE, Refused, is_name};

/// A group file: the version of Polars it is for, the defaults of its holes, and its nodes.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    polars: String,
    #[serde(default)]
    defaults: Map<String, Value>,
    nodes: Vec<Node>,
}

/// Returns the groups in `groups` of the plugin `plugin`, in name order, and each file refused.
pub(crate) fn groups(
    groups: &Path,
    plugin: &str,
) -> (Vec<(Name, Group)>, Vec<Refused>) {
    let refused = |path: &Path, reason: String| Refused {
        path: path.to_path_buf(),
        reason,
        plugin: Some(plugin.to_string()),
    };
    let paths = match listed(groups) {
        Ok(paths) => paths,
        Err(error) => {
            return (
                Vec::new(),
                vec![refused(
                    groups,
                    format!("cannot be read: {error}"),
                )],
            );
        }
    };
    let (mut kept, mut refusals) = (Vec::new(), Vec::new());
    for path in paths
        .iter()
        .filter(|path| is_json(path))
    {
        match group(path) {
            Ok(group) => kept.push(group),
            Err(reason) => refusals.push(refused(path, reason)),
        }
    }
    (kept, refusals)
}

/// Returns the group in the file `path` under the file's name, or why it is refused.
fn group(path: &Path) -> Result<(Name, Group), String> {
    let stem = path
        .file_stem()
        .unwrap_or_default();
    let name = stem
        .to_str()
        .filter(|name| is_name(name))
        .ok_or_else(|| format!("`{}` is not a group name: {RULE}", stem.display()))?;
    let text = fs::read_to_string(path).map_err(|error| format!("cannot be read: {error}"))?;
    let file: File = parse(&text).map_err(|why| format!("does not read: {why}"))?;
    if file.polars != polars::VERSION {
        return Err(format!(
            "is for Polars {}, and polaroid uses Polars {}",
            file.polars,
            polars::VERSION
        ));
    }
    let group = Group {
        defaults: file.defaults,
        nodes: file.nodes,
    };
    Ok((Name::from(name), group))
}

/// Checks whether `path` is a file, links followed, whose extension is `json` in any case.
fn is_json(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|metadata| metadata.is_file())
        && path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
}
