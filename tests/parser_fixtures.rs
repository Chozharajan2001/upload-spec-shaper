use std::path::PathBuf;
use upload_spec_shaper::parse::parse;
use upload_spec_shaper::spec::{DimConstraint, DpiConstraint, OutputFormat, Spec};

fn dim_from_json(v: &serde_json::Value) -> DimConstraint {
    let mode = v["mode"].as_str().unwrap();
    let value = v["value"].as_u64().unwrap() as u32;
    match mode {
        "exact" => DimConstraint::Exact(value),
        "at_most" => DimConstraint::AtMost(value),
        "at_least" => DimConstraint::AtLeast(value),
        other => panic!("unknown dim mode {other}"),
    }
}

fn dpi_from_json(v: &serde_json::Value) -> DpiConstraint {
    let mode = v["mode"].as_str().unwrap();
    let value = v["value"].as_u64().unwrap() as u32;
    match mode {
        "exact" => DpiConstraint::Exact(value),
        "at_least" => DpiConstraint::AtLeast(value),
        other => panic!("unknown dpi mode {other}"),
    }
}

fn format_from_json(s: &str) -> OutputFormat {
    match s {
        "jpeg" => OutputFormat::Jpeg,
        "png" => OutputFormat::Png,
        "webp" => OutputFormat::Webp,
        "bmp" => OutputFormat::Bmp,
        "gif" => OutputFormat::Gif,
        other => panic!("unknown format {other}"),
    }
}

fn expected_spec(v: &serde_json::Value) -> Spec {
    let mut s = Spec::new();
    if let Some(f) = v.get("format").filter(|x| !x.is_null()) {
        s.format = Some(format_from_json(f.as_str().unwrap()));
    }
    if let Some(m) = v.get("max_bytes").filter(|x| !x.is_null()) {
        s.max_bytes = Some(m.as_u64().unwrap());
    }
    if let Some(w) = v.get("width").filter(|x| !x.is_null()) {
        s.width = Some(dim_from_json(w));
    }
    if let Some(h) = v.get("height").filter(|x| !x.is_null()) {
        s.height = Some(dim_from_json(h));
    }
    if let Some(a) = v.get("aspect_ratio").filter(|x| !x.is_null()) {
        s.aspect_ratio = Some(a.as_f64().unwrap());
    }
    if let Some(d) = v.get("dpi").filter(|x| !x.is_null()) {
        s.dpi = Some(dpi_from_json(d));
    }
    s
}

#[test]
fn parser_fixture_corpus() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("evals/parser");
    let mut cases: Vec<PathBuf> = std::fs::read_dir(&dir)
        .expect("evals/parser dir")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().map(|x| x == "txt").unwrap_or(false))
        .collect();
    cases.sort();
    assert!(
        cases.len() >= 20,
        "expected >=20 fixtures, got {}",
        cases.len()
    );

    for txt_path in cases {
        let stem = txt_path.file_stem().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&txt_path).unwrap();
        let json_text = std::fs::read_to_string(txt_path.with_extension("json")).unwrap();
        let doc: serde_json::Value = serde_json::from_str(&json_text).unwrap();
        let expect = &doc["expect"];
        let result = parse(text.trim_end());
        if let Some(err_kind) = expect.get("error").and_then(|e| e.as_str()) {
            let err = result.expect_err(&format!("{stem}: expected error {err_kind}"));
            assert_eq!(
                err.kind_name(),
                err_kind,
                "{stem}: wrong error kind for {text:?}"
            );
        } else {
            let expected = expected_spec(&expect["spec"]);
            let actual = result.unwrap_or_else(|e| panic!("{stem}: parse failed: {e}"));
            assert_eq!(actual.format, expected.format, "{stem}: format");
            assert_eq!(actual.max_bytes, expected.max_bytes, "{stem}: max_bytes");
            assert_eq!(actual.width, expected.width, "{stem}: width");
            assert_eq!(actual.height, expected.height, "{stem}: height");
            assert_eq!(actual.dpi, expected.dpi, "{stem}: dpi");
            match (actual.aspect_ratio, expected.aspect_ratio) {
                (None, None) => {}
                (Some(a), Some(e)) => assert!(
                    (a - e).abs() <= 1e-12 * a.abs().max(1.0),
                    "{stem}: aspect {a} != {e}"
                ),
                _ => panic!("{stem}: aspect presence mismatch"),
            }
        }
    }
}
