//! The plugins of a pipeline file, each decided by the rule of trust right before its load.

use polaroid_core::Registry;
use polaroid_library::{Load, Plugins, Unallowable, plugins};
use polaroid_trust::User;

use crate::{Result, Scratch, UTILS};

/// The reason of a plugin beside the pipeline file that is not allowed.
const NOT_ALLOWED: &str = "is beside the pipeline file and not allowed: a person allows it by \
                           \"load\" under Plugins in the window, or with `polaroid allow`, or for \
                           one command with `--allow`";

/// Returns the user directory `user` in `scratch`.
fn user(scratch: &Scratch) -> Result<User> {
    Ok(User::new(
        Some(
            scratch
                .path("user")
                .into(),
        ),
        None,
        None,
    )?)
}

/// Returns the plugins of the pipeline file `file`, the names in `allow` allowed for one call.
fn decided(
    scratch: &Scratch,
    file: &str,
    allow: &[&str],
) -> Result<Plugins> {
    let user = user(scratch)?;
    let allow: Vec<String> = allow
        .iter()
        .map(|name| name.to_string())
        .collect();
    let mut registry = Registry::new(polaroid_builtins::blocks());
    Ok(
        plugins(&user, Some(&scratch.path(file)), &allow, &mut registry)
            .map_err(|unallowable| unallowable.to_string())?,
    )
}

/// Returns whether each plugin found is loaded, in name order.
fn loaded(plugins: &Plugins) -> Vec<bool> {
    plugins
        .plugins
        .iter()
        .map(|(_, load)| matches!(load, Load::Loaded(_)))
        .collect()
}

#[test]
fn a_plugin_beside_the_file_loads_only_when_allowed_and_one_in_the_user_directory_by_itself()
-> Result {
    let scratch = Scratch::new()?;
    scratch.install("plant/plugins/utils", UTILS)?;
    let waiting = decided(&scratch, "plant/plant.json", &[])?;
    let beside = scratch.path("plant/plugins/utils");
    assert_eq!(loaded(&waiting), [false]);
    assert!(matches!(waiting.plugins[..], [(_, Load::Waits(_))]));
    assert_eq!(
        waiting.lines(),
        [format!(
            "`{}`: {NOT_ALLOWED}",
            beside.display()
        )]
    );
    let allowed = decided(&scratch, "plant/plant.json", &["utils"])?;
    assert_eq!(loaded(&allowed), [true]);
    assert!(
        allowed
            .lines()
            .is_empty()
    );
    scratch.install("user/plugins/utils", UTILS)?;
    assert_eq!(loaded(&decided(&scratch, "away/away.json", &[])?), [true]);
    Ok(())
}

#[test]
fn allowing_a_name_no_plugin_beside_the_file_has_is_a_mistake_that_names_those_found() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("plant/plugins/utils", UTILS)?;
    let plant = scratch.path("plant/plant.json");
    let missing = format!(
        "no plugin `tools` is beside `{}`; found: `utils`",
        plant.display()
    );
    let user = user(&scratch)?;
    let mut registry = Registry::new(polaroid_builtins::blocks());
    let refused = plugins(&user, Some(&plant), &["tools".into()], &mut registry).err();
    assert_eq!(refused, Some(Unallowable::Mistake(missing)));
    Ok(())
}
