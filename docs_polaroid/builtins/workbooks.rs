//! Small workbooks for the tests of `read_excel`, written as the XML parts of an `.xlsx` file.

use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

use serde_json::Value;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::Result;
use crate::core_tests::blocks::Scratch;

/// The namespace of a workbook's own parts.
const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";

/// The namespace of the relationships between the parts.
const RELATIONS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// Returns a cell's XML: text, a number, a flag, an error, or a date, a time or a span.
fn cell(
    at: &str,
    value: &Value,
) -> String {
    let typed = |kind: &str| value[kind].to_string();
    match value {
        Value::Null => String::new(),
        Value::String(text) => format!(r#"<c r="{at}" t="inlineStr"><is><t>{text}</t></is></c>"#),
        Value::Bool(flag) => format!(r#"<c r="{at}" t="b"><v>{}</v></c>"#, u8::from(*flag)),
        Value::Object(kind) if kind.contains_key("error") => {
            format!(
                r#"<c r="{at}" t="e"><v>{}</v></c>"#,
                value["error"]
                    .as_str()
                    .unwrap_or("")
            )
        }
        Value::Object(kind) if kind.contains_key("date") => {
            format!(r#"<c r="{at}" s="1"><v>{}</v></c>"#, typed("date"))
        }
        Value::Object(kind) if kind.contains_key("span") => {
            format!(r#"<c r="{at}" s="3"><v>{}</v></c>"#, typed("span"))
        }
        Value::Object(_) => format!(r#"<c r="{at}" s="2"><v>{}</v></c>"#, typed("time")),
        number => format!(r#"<c r="{at}"><v>{number}</v></c>"#),
    }
}

/// Returns a sheet's XML of `rows`, each a list of cells from column A on, or a text written as is.
fn sheet(rows: &Value) -> String {
    let rows: String = rows
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(r, row)| {
            if let Value::String(raw) = row {
                return raw.clone();
            }
            let cells: String = row
                .as_array()
                .into_iter()
                .flatten()
                .zip('A'..='Z')
                .map(|(value, column)| cell(&format!("{column}{}", r + 1), value))
                .collect();
            format!(r#"<row r="{}">{cells}</row>"#, r + 1)
        })
        .collect();
    format!(r#"<worksheet xmlns="{MAIN}"><sheetData>{rows}</sheetData></worksheet>"#)
}

/// Writes the workbook `name` inside `scratch`, of `sheets` by name, each rows of cells as JSON.
pub(crate) fn workbook(
    scratch: &Scratch,
    name: &str,
    sheets: &[(&str, Value)],
) -> Result<PathBuf> {
    workbook_with(scratch, name, "", sheets)
}

/// Writes the workbook `name` as `workbook` does, with `properties` such as its date system.
pub(crate) fn workbook_with(
    scratch: &Scratch,
    name: &str,
    properties: &str,
    sheets: &[(&str, Value)],
) -> Result<PathBuf> {
    let path = scratch.0.join(name);
    let package = "http://schemas.openxmlformats.org/package/2006/relationships";
    let (mut listed, mut related) = (String::new(), String::new());
    for (i, (sheet, _)) in (1..).zip(sheets) {
        listed += &format!(r#"<sheet name="{sheet}" sheetId="{i}" r:id="rId{i}"/>"#);
        related += &format!(
            r#"<Relationship Id="rId{i}" Type="{RELATIONS}/worksheet" Target="worksheets/sheet{i}.xml"/>"#
        );
    }
    let mut parts = vec![
        (
            "_rels/.rels".to_owned(),
            format!(
                r#"<Relationships xmlns="{package}"><Relationship Id="rId1" Type="{RELATIONS}/officeDocument" Target="xl/workbook.xml"/></Relationships>"#
            ),
        ),
        (
            "xl/workbook.xml".to_owned(),
            format!(
                r#"<workbook xmlns="{MAIN}" xmlns:r="{RELATIONS}">{properties}<sheets>{listed}</sheets></workbook>"#
            ),
        ),
        (
            "xl/_rels/workbook.xml.rels".to_owned(),
            format!(r#"<Relationships xmlns="{package}">{related}</Relationships>"#),
        ),
        (
            "xl/styles.xml".to_owned(),
            format!(
                r#"<styleSheet xmlns="{MAIN}"><cellXfs><xf numFmtId="0"/><xf numFmtId="14"/><xf numFmtId="21"/><xf numFmtId="46"/></cellXfs></styleSheet>"#
            ),
        ),
    ];
    for (i, (_, rows)) in (1..).zip(sheets) {
        parts.push((format!("xl/worksheets/sheet{i}.xml"), sheet(rows)));
    }
    let mut zip = ZipWriter::new(File::create(&path)?);
    for (part, xml) in parts {
        zip.start_file(part, SimpleFileOptions::default())?;
        zip.write_all(xml.as_bytes())?;
    }
    zip.finish()?;
    Ok(path)
}
