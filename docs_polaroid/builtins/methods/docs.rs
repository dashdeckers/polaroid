//! What Polars says of a method: the row of its name, and none for what Python does not have.

use polaroid_builtins::{Method, Methods};
use polaroid_core::Kernels;
use polaroid_core::kernels::kernel;
use polars::prelude::lit;
use serde_json::json;

use crate::Result;

/// The methods Python does not have under their name here, which say nothing.
const SILENT: &str = "first_non_null last_non_null logical_and logical_or pl.arctan2 pl.as_list \
    clip_max clip_min pl.concat_expr fill_null_with_strategy shift_and_fill sample_frac sample_n \
    pl.spearman_rank_corr str.base64_decode str.base64_encode str.extract_all str.hex_decode \
    str.hex_encode str.split_regex pl.datetime list.sample_fraction list.sample_n \
    bin.base64_decode bin.base64_encode bin.hex_decode bin.hex_encode";

/// Returns `method` as it is called: after `pl` for a function, and after its namespace.
fn called(method: &Method) -> String {
    let name = &method.name;
    match (
        &method.receiver,
        method
            .namespace
            .as_str(),
    ) {
        (None, "") => format!("pl.{name}"),
        (Some(_), "") => name.clone(),
        (_, space) => format!("{space}.{name}"),
    }
}

#[test]
fn a_method_says_what_polars_says_of_it_and_of_each_argument_by_its_name_in_python() -> Result {
    let methods = Methods::default();
    let doc = methods
        .find("", "gt", true)
        .and_then(Method::doc)
        .ok_or("gt has a row")?;
    assert_eq!(
        doc.says,
        "Method equivalent of \"greater than\" operator `expr > other`."
    );
    assert_eq!(
        doc.arg("other"),
        Some("A literal or expression value to compare with.")
    );
    assert_eq!(doc.arg("another"), None);
    Ok(())
}

#[test]
fn a_function_and_a_method_of_one_name_each_say_their_own() -> Result {
    let methods = Methods::default();
    let says = |is_method: bool| {
        let doc = methods
            .find("", "len", is_method)?
            .doc()?;
        Some(doc.says)
    };
    assert_eq!(
        says(true),
        Some("Return the number of elements in the column.")
    );
    assert_eq!(
        says(false),
        Some("Return the number of rows in the context.")
    );
    Ok(())
}

#[test]
fn a_kernel_and_what_python_names_otherwise_say_nothing() {
    let kernels = Kernels::new([kernel(
        "cs.all",
        &[],
        &json!({}),
        |_, _| Ok(lit(0)),
    )]);
    let methods = Methods::new(&kernels);
    let silent: Vec<String> = methods
        .all()
        .filter(|method| {
            method
                .doc()
                .is_none()
        })
        .map(called)
        .collect();
    // the kernel is the last, though Polars has a function of its name in the namespace
    let named: Vec<&str> = SILENT
        .split_whitespace()
        .chain(["cs.all"])
        .collect();
    assert_eq!(silent, named);
}
