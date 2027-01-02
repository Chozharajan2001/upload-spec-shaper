use upload_spec_shaper::parse::parse;

fn kind_of(text: &str) -> &'static str {
    parse(text).unwrap_err().kind_name()
}

#[test]
fn conflict_cases() {
    assert_eq!(kind_of("under 100KB, under 200KB"), "Conflicting");
    assert_eq!(kind_of("JPEG PNG"), "Conflicting");
    assert_eq!(kind_of("width 200px, width 300px"), "Conflicting");
    assert_eq!(kind_of("200x230, 240x230"), "Conflicting");
}

#[test]
fn unsupported_cases() {
    for text in [
        "PDF only, max 500KB",
        "TIFF under 1MB",
        "HEIC photo under 2MB",
        "at least 50KB",
        "no more than 300 DPI",
        "2 inches wide",
        "10 cm wide",
    ] {
        assert_eq!(kind_of(text), "UnsupportedRequirement", "text: {text}");
    }
}

#[test]
fn unparsed_leftover_cases() {
    assert_eq!(kind_of("photo 200x230, size 100KB tall"), "UnparsedClause");
    assert_eq!(kind_of("resize to 999"), "UnparsedClause");
}

#[test]
fn duplicate_identical_is_deduped() {
    let s = parse("JPEG, jpg, under 100KB, under 100KB").unwrap();
    assert_eq!(s.format, Some(upload_spec_shaper::spec::OutputFormat::Jpeg));
    assert_eq!(s.max_bytes, Some(102400));
}
