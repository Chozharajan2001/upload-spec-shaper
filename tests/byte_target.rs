mod common;

use common::{decode, gradient_png, noise_png};
use upload_spec_shaper::pipeline::transform;
use upload_spec_shaper::spec::{DimConstraint, OutputFormat, Spec};

fn spec(format: OutputFormat, max: u64) -> Spec {
    let mut s = Spec::new();
    s.format = Some(format);
    s.max_bytes = Some(max);
    s
}

#[test]
fn lossy_search_hits_byte_target_by_shrinking() {
    let src = noise_png(400, 400);
    let c = transform(&src, &spec(OutputFormat::Jpeg, 5000)).unwrap();
    assert!(c.bytes.len() <= 5000, "bytes={}", c.bytes.len());
    let img = decode(&c.bytes);
    assert!(img.width() <= 400 && img.height() <= 400);
}

#[test]
fn lossy_exact_dims_tiny_limit_is_impossible() {
    let src = noise_png(200, 200);
    let mut s = spec(OutputFormat::Jpeg, 100);
    s.width = Some(DimConstraint::Exact(200));
    s.height = Some(DimConstraint::Exact(200));
    let e = transform(&src, &s).unwrap_err();
    assert_eq!(e.kind_name(), "ImpossibleConstraint");
}

#[test]
fn lossless_png_shrinks_until_it_fits() {
    let src = noise_png(200, 200);
    let c = transform(&src, &spec(OutputFormat::Png, 5000)).unwrap();
    assert!(c.bytes.len() <= 5000, "bytes={}", c.bytes.len());
    let img = decode(&c.bytes);
    assert!(img.width() < 200, "dims should shrink, got {}", img.width());
}

#[test]
fn lossless_exact_dims_tiny_limit_is_impossible() {
    let src = gradient_png(200, 200);
    let mut s = spec(OutputFormat::Png, 100);
    s.width = Some(DimConstraint::Exact(200));
    s.height = Some(DimConstraint::Exact(200));
    let e = transform(&src, &s).unwrap_err();
    assert_eq!(e.kind_name(), "ImpossibleConstraint");
}

#[test]
fn no_limit_uses_default_quality_and_keeps_dims() {
    let src = gradient_png(120, 90);
    let mut s = Spec::new();
    s.format = Some(OutputFormat::Jpeg);
    let c = transform(&src, &s).unwrap();
    let img = decode(&c.bytes);
    assert_eq!((img.width(), img.height()), (120, 90));
}
