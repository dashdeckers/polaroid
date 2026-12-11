//! The color schemes: the categorical ones' lengths, first and last
//! entries against d3, seaborn 0.13.2 and Okabe and Ito; every
//! sequential, diverging and cyclical scheme against d3-scale-chromatic
//! 3.1.0 (`docs_zink/zink_palette/fixtures/schemes.json`).

use serde_json::Value;
use zink_d3::color::Rgb;

/// The fixture, read at compile time so the test needs no working directory.
const SCHEMES: &str = include_str!("fixtures/schemes.json");

/// A scheme function.
type Scheme = fn(f64) -> Rgb;

/// Every scheme function, under the fixture's name for it.
const FUNCTIONS: [(&str, Scheme); 38] = [
    ("blues", zink_palette::blues),
    ("br_bg", zink_palette::br_bg),
    ("bu_gn", zink_palette::bu_gn),
    ("bu_pu", zink_palette::bu_pu),
    ("cividis", zink_palette::cividis),
    ("cool", zink_palette::cool),
    ("cubehelix_default", zink_palette::cubehelix_default),
    ("gn_bu", zink_palette::gn_bu),
    ("greens", zink_palette::greens),
    ("greys", zink_palette::greys),
    ("inferno", zink_palette::inferno),
    ("magma", zink_palette::magma),
    ("or_rd", zink_palette::or_rd),
    ("oranges", zink_palette::oranges),
    ("pi_yg", zink_palette::pi_yg),
    ("plasma", zink_palette::plasma),
    ("pr_gn", zink_palette::pr_gn),
    ("pu_bu", zink_palette::pu_bu),
    ("pu_bu_gn", zink_palette::pu_bu_gn),
    ("pu_or", zink_palette::pu_or),
    ("pu_rd", zink_palette::pu_rd),
    ("purples", zink_palette::purples),
    ("rainbow", zink_palette::rainbow),
    ("rd_bu", zink_palette::rd_bu),
    ("rd_gy", zink_palette::rd_gy),
    ("rd_pu", zink_palette::rd_pu),
    ("rd_yl_bu", zink_palette::rd_yl_bu),
    ("rd_yl_gn", zink_palette::rd_yl_gn),
    ("reds", zink_palette::reds),
    ("sinebow", zink_palette::sinebow),
    ("spectral", zink_palette::spectral),
    ("turbo", zink_palette::turbo),
    ("viridis", zink_palette::viridis),
    ("warm", zink_palette::warm),
    ("yl_gn", zink_palette::yl_gn),
    ("yl_gn_bu", zink_palette::yl_gn_bu),
    ("yl_or_br", zink_palette::yl_or_br),
    ("yl_or_rd", zink_palette::yl_or_rd),
];

/// `colors` as `#rrggbb` strings.
fn hex(colors: &[Rgb]) -> Vec<String> {
    colors
        .iter()
        .map(|c| c.format_hex())
        .collect()
}

/// The first and last entries of `colors`, as hex.
fn ends(colors: &[Rgb]) -> (String, String) {
    let all = hex(colors);
    (all[0].clone(), all[all.len() - 1].clone())
}

#[test]
fn each_scheme_has_its_length_and_ends() {
    let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    assert_eq!(ends(&zink_palette::CATEGORY10), pair("#1f77b4", "#17becf"));
    assert_eq!(
        ends(&zink_palette::OBSERVABLE10),
        pair("#4269d0", "#9498a0")
    );
    assert_eq!(ends(&zink_palette::DEEP), pair("#4c72b0", "#64b5cd"));
    assert_eq!(ends(&zink_palette::COLORBLIND), pair("#0173b2", "#56b4e9"));
    assert_eq!(ends(&zink_palette::OKABE_ITO), pair("#e69f00", "#000000"));
    assert_eq!(zink_palette::OKABE_ITO.len(), 8);
}

#[test]
fn deep_starts_blue_orange_green_then_red() {
    assert_eq!(
        hex(&zink_palette::DEEP[0..3]),
        [
            "#4c72b0", "#dd8452", "#55a868"
        ]
    );
    assert_eq!(zink_palette::DEEP[3].format_hex(), "#c44e52");
}

#[test]
fn category10_is_d3s_and_every_entry_is_opaque() {
    assert_eq!(
        hex(&zink_palette::CATEGORY10),
        [
            "#1f77b4", "#ff7f0e", "#2ca02c", "#d62728", "#9467bd", "#8c564b", "#e377c2", "#7f7f7f",
            "#bcbd22", "#17becf"
        ]
    );
    let all = [
        &zink_palette::CATEGORY10[..],
        &zink_palette::OBSERVABLE10,
        &zink_palette::DEEP,
        &zink_palette::COLORBLIND,
        &zink_palette::OKABE_ITO,
    ];
    assert!(
        all.iter()
            .flat_map(|s| s.iter())
            .all(|c| c.opacity == 1.0)
    );
}

#[test]
fn colorbrewer_and_tableau_categorical_schemes_are_d3s() {
    let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    assert_eq!(ends(&zink_palette::ACCENT), pair("#7fc97f", "#666666"));
    assert_eq!(ends(&zink_palette::DARK2), pair("#1b9e77", "#666666"));
    assert_eq!(ends(&zink_palette::PAIRED), pair("#a6cee3", "#b15928"));
    assert_eq!(ends(&zink_palette::PASTEL1), pair("#fbb4ae", "#f2f2f2"));
    assert_eq!(ends(&zink_palette::PASTEL2), pair("#b3e2cd", "#cccccc"));
    assert_eq!(ends(&zink_palette::SET1), pair("#e41a1c", "#999999"));
    assert_eq!(ends(&zink_palette::SET2), pair("#66c2a5", "#b3b3b3"));
    assert_eq!(ends(&zink_palette::SET3), pair("#8dd3c7", "#ffed6f"));
    assert_eq!(ends(&zink_palette::TABLEAU10), pair("#4e79a7", "#bab0ab"));
    assert_eq!(
        [
            zink_palette::PAIRED.len(),
            zink_palette::SET3.len(),
            zink_palette::TABLEAU10.len()
        ],
        [12, 12, 10]
    );
}

#[test]
fn the_viridis_family_ramps_d3s_256_entry_tables() {
    assert_eq!(
        [0.0, 0.25, 0.5, 1.0].map(|t| zink_palette::viridis(t).format_hex()),
        [
            "#440154", "#3b528b", "#21918c", "#fde725"
        ]
    );
    assert_eq!(zink_palette::magma(0.25).format_hex(), "#51127c");
    assert_eq!(zink_palette::inferno(0.5).format_hex(), "#bc3754");
    assert_eq!(zink_palette::plasma(0.5).format_hex(), "#cc4778");
    assert_eq!(zink_palette::viridis(-1.0), zink_palette::viridis(0.0));
    assert_eq!(
        zink_palette::viridis(2.0),
        zink_palette::viridis(255.0 / 256.0)
    );
    // d3 returns undefined for NaN; the ramp reads entry 0.
    assert_eq!(zink_palette::viridis(f64::NAN), zink_palette::viridis(0.0));
}

#[test]
fn schemes_match_d3_at_11_samples() {
    let fixture: Value = serde_json::from_str(SCHEMES).expect("the fixture is JSON");
    let fixture = fixture
        .as_object()
        .expect("an object of schemes");
    let names: Vec<&str> = fixture
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        names,
        FUNCTIONS.map(|(name, _)| name),
        "one function per d3 scheme"
    );
    for (name, f) in FUNCTIONS {
        let expected = fixture[name]
            .as_array()
            .expect("11 samples");
        let ours: Vec<String> = (0..11)
            .map(|i| f(f64::from(i) / 10.0).to_string())
            .collect();
        assert_eq!(ours, *expected, "{name}");
    }
}

#[test]
fn spot_samples_of_each_kind_of_scheme() {
    assert_eq!(zink_palette::blues(0.5).to_string(), "rgb(109, 174, 213)");
    assert_eq!(zink_palette::rd_bu(0.25).to_string(), "rgb(228, 130, 104)");
    assert_eq!(zink_palette::turbo(0.5).to_string(), "rgb(149, 251, 81)");
    assert_eq!(zink_palette::cividis(0.5).to_string(), "rgb(127, 124, 117)");
    assert_eq!(zink_palette::sinebow(0.3).to_string(), "rgb(88, 252, 42)");
    assert_eq!(zink_palette::rainbow(0.3).to_string(), "rgb(255, 120, 71)");
    assert_eq!(zink_palette::warm(0.5).to_string(), "rgb(255, 94, 99)");
    assert_eq!(
        zink_palette::cubehelix_default(0.5).to_string(),
        "rgb(160, 121, 73)"
    );
}

#[test]
fn spline_and_formula_schemes_give_nan_channels_at_nan() {
    for f in [
        zink_palette::blues,
        zink_palette::rd_bu,
        zink_palette::turbo,
        zink_palette::sinebow,
        zink_palette::warm,
    ] {
        let c = f(f64::NAN);
        assert!(c.r.is_nan() && c.g.is_nan() && c.b.is_nan());
    }
    assert_eq!(zink_palette::blues(-1.0), zink_palette::blues(0.0));
    assert_eq!(zink_palette::turbo(2.0), zink_palette::turbo(1.0));
}
