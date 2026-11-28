//! Forgetting: a permission taken back under the lock of allowing, and nothing written for none.

use std::fs::{self, File};

use crate::allowed::LIBRARY;
use crate::{Result, Scratch};

#[test]
fn a_library_forgotten_is_not_allowed_by_the_next_read() -> Result {
    let scratch = Scratch::new()?;
    let library = scratch.write(LIBRARY, "tools")?;
    let user = scratch.user()?;
    let real = user.allow(&library)?;
    assert_eq!(user.forget(&library)?, Some(real));
    assert!(
        !user
            .allowed()?
            .allows(&library)
    );
    Ok(())
}

#[test]
fn forgetting_one_library_keeps_the_others() -> Result {
    let scratch = Scratch::new()?;
    let tools = scratch.write(LIBRARY, "tools")?;
    let other = scratch.write("plant/plugins/other/libother.so", "other")?;
    let user = scratch.user()?;
    user.allow(&tools)?;
    user.allow(&other)?;
    user.forget(&tools)?;
    let allowed = user.allowed()?;
    assert!(!allowed.allows(&tools) && allowed.allows(&other));
    Ok(())
}

#[test]
fn while_another_program_allows_forgetting_is_refused_and_writes_nothing() -> Result {
    let scratch = Scratch::new()?;
    let tools = scratch.write(LIBRARY, "tools")?;
    let user = scratch.user()?;
    user.allow(&tools)?;
    let file = scratch.path("user/allowed.json");
    let before = fs::read(&file)?;
    let lock = File::create(scratch.path("user/allowed.lock"))?;
    lock.try_lock()?;
    let why = format!(
        "another program is changing what is allowed in `{}`: try again when it is done",
        user.directory()
            .display()
    );
    assert_eq!(user.forget(&tools), Err(why));
    assert_eq!(fs::read(&file)?, before);
    drop(lock);
    assert!(
        user.forget(&tools)?
            .is_some()
    );
    Ok(())
}

#[test]
fn an_allowed_json_that_does_not_read_is_left_as_it_is_and_forgetting_says_so() -> Result {
    let scratch = Scratch::new()?;
    let tools = scratch.write(LIBRARY, "tools")?;
    let user = scratch.user()?;
    let file = scratch.write("user/allowed.json", "[]")?;
    let why = "invalid type: sequence, expected a map at line 1 column 0";
    let why = format!("`{}` does not read: {why}", file.display());
    assert_eq!(user.forget(&tools), Err(why));
    assert_eq!(fs::read_to_string(&file)?, "[]");
    Ok(())
}

#[test]
fn forgetting_what_was_never_allowed_is_no_fault_and_writes_nothing() -> Result {
    let scratch = Scratch::new()?;
    let tools = scratch.write(LIBRARY, "tools")?;
    let other = scratch.write("plant/plugins/other/libother.so", "other")?;
    let user = scratch.user()?;
    assert_eq!(user.forget(&tools)?, None);
    assert!(
        !scratch
            .path("user")
            .exists()
    );
    user.allow(&other)?;
    fs::remove_file(scratch.path("user/allowed.lock"))?;
    let before = fs::read(scratch.path("user/allowed.json"))?;
    assert_eq!(user.forget(&tools)?, None);
    assert_eq!(fs::read(scratch.path("user/allowed.json"))?, before);
    assert!(
        !scratch
            .path("user/allowed.lock")
            .exists()
    );
    Ok(())
}

#[test]
fn a_library_that_is_gone_cannot_be_forgotten_and_its_entry_allows_nothing() -> Result {
    let scratch = Scratch::new()?;
    let library = scratch.write(LIBRARY, "tools")?;
    let user = scratch.user()?;
    user.allow(&library)?;
    fs::remove_file(&library)?;
    let gone = fs::metadata(&library)
        .err()
        .ok_or("the library is deleted")?;
    let why = format!("`{}` cannot be forgotten: {gone}", library.display());
    assert_eq!(user.forget(&library), Err(why));
    assert!(
        !user
            .allowed()?
            .allows(&library)
    );
    Ok(())
}
