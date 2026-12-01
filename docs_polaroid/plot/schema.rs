//! The schema of the args of `plot`, as a form reads it at a hole.

use polaroid_core::Pointer;
use polaroid_core::schema::field;
use serde_json::json;

use super::{Result, registry};

#[test]
fn a_hole_at_a_channel_takes_the_schema_of_a_polars_expression() -> Result {
    let registry = registry();
    let schema = registry
        .schema("plot")
        .ok_or("no plot")?;
    let at = Pointer::from("/layers/0/y");
    let y = field(registry.defs(), schema, &at).ok_or("no field")?;
    assert_eq!(y["anyOf"][0]["$ref"], "#/$defs/Expr");
    Ok(())
}

#[test]
fn a_hole_at_a_channel_of_a_panel_takes_the_schema_of_a_polars_expression() -> Result {
    let registry = registry();
    let schema = registry
        .schema("plot")
        .ok_or("no plot")?;
    let at = Pointer::from("/panels/0/0/layers/0/y");
    let y = field(registry.defs(), schema, &at).ok_or("no field")?;
    assert_eq!(y["anyOf"][0]["$ref"], "#/$defs/Expr");
    Ok(())
}

#[test]
fn a_hole_at_a_panels_facet_takes_the_schema_of_a_polars_expression() -> Result {
    let registry = registry();
    let schema = registry
        .schema("plot")
        .ok_or("no plot")?;
    let at = Pointer::from("/panels/0/0/facet");
    let facet = field(registry.defs(), schema, &at).ok_or("no field")?;
    assert_eq!(facet["anyOf"][0]["$ref"], "#/$defs/Expr");
    Ok(())
}

#[test]
fn a_hole_at_a_limit_takes_a_number_or_a_polars_expression() -> Result {
    let registry = registry();
    let schema = registry
        .schema("plot")
        .ok_or("no plot")?;
    let at = Pointer::from("/y_axis/limits/1");
    let limit = field(registry.defs(), schema, &at).ok_or("no field")?;
    assert_eq!(limit["$ref"], "#/$defs/AxisLimit");
    let def = &registry.defs()["AxisLimit"];
    assert_eq!(
        (&def["anyOf"][0]["type"], &def["anyOf"][1]["$ref"]),
        (&json!("number"), &json!("#/$defs/Expr"))
    );
    Ok(())
}
