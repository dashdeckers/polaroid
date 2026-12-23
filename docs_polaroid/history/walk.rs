//! Changes of every kind, in many orders: what holds after each of them.

use std::collections::{BTreeSet, HashMap};

use polaroid_history::{Checkpoint, History, Id};

use crate::{Result, Scratch, TIME, pipeline};

/// Numbers that look random and are the same in every run of a test.
struct Dice(u64);

impl Dice {
    /// Returns the next number under `sides`.
    fn roll(
        &mut self,
        sides: usize,
    ) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % sides
    }
}

/// Checks that each checkpoint of `list` comes before the one it stands on, that a name leads to
/// each, and that no two branches and no two labels are called the same.
fn is_sound(list: &[Checkpoint]) -> bool {
    let mut led_to = BTreeSet::new();
    let is_led_to = list
        .iter()
        .all(|checkpoint| {
            led_to.extend(checkpoint.parent);
            !checkpoint
                .branches
                .is_empty()
                || !checkpoint
                    .labels
                    .is_empty()
                || led_to.contains(&checkpoint.id)
        });
    let is_before = list
        .iter()
        .enumerate()
        .all(|(at, checkpoint)| {
            checkpoint
                .parent
                .is_none_or(|parent| {
                    list[at + 1..]
                        .iter()
                        .any(|under| under.id == parent)
                })
        });
    let are_apart = [
        |c: &Checkpoint| c.branches.clone(),
        |c: &Checkpoint| c.labels.clone(),
    ]
    .iter()
    .all(|names| {
        let names: Vec<_> = list
            .iter()
            .flat_map(names)
            .collect();
        BTreeSet::from_iter(&names).len() == names.len()
    });
    is_led_to && is_before && are_apart
}

/// Makes a change of any kind; one that is refused, as deleting the branch here is, makes none.
fn change(
    dice: &mut Dice,
    window: &mut History,
    step: u64,
) -> Result {
    let list = window.checkpoints()?;
    let Some(any) = (!list.is_empty()).then(|| list[dice.roll(list.len())].id) else {
        window.set(&pipeline(step)?, "first", TIME)?;
        return Ok(());
    };
    let branch = list
        .iter()
        .flat_map(|checkpoint| {
            let names = checkpoint
                .branches
                .iter();
            names.map(|name| (name, checkpoint.id))
        })
        .last();
    let label = list
        .iter()
        .flat_map(|checkpoint| &checkpoint.labels)
        .last();
    let name = format!("name {step}");
    let _ = match dice.roll(10) {
        0..4 => {
            window.set(&pipeline(step)?, "next", TIME)?;
            Ok(())
        }
        4..6 => window
            .go(any)
            .map(drop),
        6 => window.begin_branch(&name, any),
        7 => window.add_label(&name, any),
        8 => window.delete(any),
        _ => match (branch, label) {
            (_, Some(label)) if dice.roll(2) == 0 => window.remove_label(label),
            (Some((branch, end)), _) => window.delete_branch(branch, end),
            _ => Ok(()),
        },
    };
    Ok(())
}

#[test]
fn after_any_change_a_name_leads_to_each_checkpoint_and_each_has_its_pipeline() -> Result {
    for seed in 0..12 {
        let mut dice = Dice(seed);
        let scratch = Scratch::new()?;
        let mut window = scratch.window()?;
        let mut were: HashMap<Id, u64> = HashMap::new();
        for step in 0..60 {
            change(&mut dice, &mut window, step)?;
            let list = window.checkpoints()?;
            assert!(is_sound(&list), "seed {seed}, step {step}: {list:#?}");
            let mut ids = list
                .iter()
                .map(|checkpoint| checkpoint.id);
            assert!(
                window
                    .here()
                    .is_none_or(|here| ids.any(|id| id == here))
            );
            for checkpoint in &list {
                // one that was not there before is the one that this step set
                let set = *were
                    .entry(checkpoint.id)
                    .or_insert(step);
                assert_eq!(window.document(checkpoint.id)?, pipeline(set)?);
            }
        }
    }
    Ok(())
}
