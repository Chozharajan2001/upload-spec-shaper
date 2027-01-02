mod common;

use common::{decode, gradient_png};
use upload_spec_shaper::error::{Error, VerificationError};
use upload_spec_shaper::pipeline::transform;
use upload_spec_shaper::spec::{DimConstraint, DpiConstraint, OutputFormat, Spec};
use upload_spec_shaper::verify::verify;

fn jpeg_exact_spec() -> Spec {
    let mut s = Spec::new();
    s.format = Some(OutputFormat::Jpeg);
    s.max_bytes = Some(102400);
    s.width = Some(DimConstraint::Exact(200));
    s.height = Some(DimConstraint::Exact(230));
    s
}

#[test]
fn matching_candidate_passes_all_checks() {
    let src = gradient_png(320, 240);
    let spec = jpeg_exact_spec();
    let c = transform(&src, &spec).unwrap();
    let report = verify(&c.bytes, &spec, c.format).unwrap();
    assert!(report.all_pass);
    assert!(report.checks.iter().all(|ch| ch.passed));
    let fields: Vec<&str> = report.checks.iter().map(|ch| ch.field).collect();
    assert_eq!(fields, vec!["format", "max_bytes", "dimensions"]);
}

#[test]
fn wrong_dimensions_mismatch_reported() {
    let src = gradient_png(320, 240);
    let c = transform(&src, &jpeg_exact_spec()).unwrap();
    let mut other = jpeg_exact_spec();
    other.width = Some(DimConstraint::Exact(300));
    match verify(&c.bytes, &other, c.format) {
        Err(Error::Verification(VerificationError::Mismatch(report))) => {
            assert!(!report.all_pass);
            let dim = report
                .checks
                .iter()
                .find(|ch| ch.field == "dimensions")
                .unwrap();
            assert!(!dim.passed);
            assert_eq!(dim.actual, "200x230 px");
        }
        other => panic!("expected Mismatch, got {other:?}"),
    }
}

#[test]
fn byte_over_limit_mismatch_reported() {
    let src = gradient_png(120, 90);
    let mut s = Spec::new();
    s.format = Some(OutputFormat::Jpeg);
    let c = transform(&src, &s).unwrap();
    let mut strict = Spec::new();
    strict.format = Some(OutputFormat::Jpeg);
    strict.max_bytes = Some(10);
    match verify(&c.bytes, &strict, c.format) {
        Err(Error::Verification(VerificationError::Mismatch(report))) => {
            let size = report
                .checks
                .iter()
                .find(|ch| ch.field == "max_bytes")
                .unwrap();
            assert!(!size.passed);
        }
        other => panic!("expected Mismatch, got {other:?}"),
    }
}

#[test]
fn format_mismatch_reported() {
    let src = gradient_png(64, 48);
    let mut s = Spec::new();
    s.format = Some(OutputFormat::Png);
    let c = transform(&src, &s).unwrap();
    match verify(&c.bytes, &s, OutputFormat::Jpeg) {
        Err(Error::Verification(VerificationError::Mismatch(report))) => {
            let f = report
                .checks
                .iter()
                .find(|ch| ch.field == "format")
                .unwrap();
            assert!(!f.passed);
            assert_eq!(f.actual, "png");
        }
        other => panic!("expected Mismatch, got {other:?}"),
    }
}

#[test]
fn aspect_rounding_within_tolerance_passes() {
    let bytes = gradient_png(201, 230);
    let mut s = Spec::new();
    s.aspect_ratio = Some(200.0 / 230.0);
    let report = verify(&bytes, &s, OutputFormat::Png).unwrap();
    assert!(report.all_pass);
}

#[test]
fn aspect_far_off_fails() {
    let bytes = gradient_png(200, 230);
    let mut s = Spec::new();
    s.aspect_ratio = Some(1.0);
    match verify(&bytes, &s, OutputFormat::Png) {
        Err(Error::Verification(VerificationError::Mismatch(report))) => {
            let a = report
                .checks
                .iter()
                .find(|ch| ch.field == "aspect_ratio")
                .unwrap();
            assert!(!a.passed);
        }
        other => panic!("expected Mismatch, got {other:?}"),
    }
}

#[test]
fn dpi_absent_fails_check() {
    let bytes = gradient_png(40, 30);
    let mut s = Spec::new();
    s.dpi = Some(DpiConstraint::AtLeast(300));
    match verify(&bytes, &s, OutputFormat::Png) {
        Err(Error::Verification(VerificationError::Mismatch(report))) => {
            let d = report.checks.iter().find(|ch| ch.field == "dpi").unwrap();
            assert!(!d.passed);
            assert_eq!(d.actual, "none");
        }
        other => panic!("expected Mismatch, got {other:?}"),
    }
}

#[test]
fn garbage_candidate_is_decode_error() {
    let s = jpeg_exact_spec();
    match verify(b"not an image at all", &s, OutputFormat::Jpeg) {
        Err(Error::Verification(VerificationError::Decode)) => {}
        other => panic!("expected Decode, got {other:?}"),
    }
    let _ = decode(&gradient_png(4, 4)); // helper sanity: common decode still works
}

#[test]
fn spec_rows_render_labels_and_values() {
    let mut s = Spec::new();
    s.format = Some(OutputFormat::Jpeg);
    s.max_bytes = Some(102400);
    s.width = Some(DimConstraint::Exact(200));
    s.dpi = Some(DpiConstraint::AtLeast(300));
    let rows = upload_spec_shaper::verify::spec_rows(&s);
    assert_eq!(rows[0], ("Format", "JPEG".to_string()));
    assert!(rows[1].1.contains("102400"), "{:?}", rows[1]);
    assert_eq!(rows[2], ("Width", "= 200 px".to_string()));
    assert_eq!(rows[3], ("DPI", "at least 300".to_string()));
}
