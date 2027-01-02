mod common;

use common::{decode, gradient_png};
use upload_spec_shaper::pipeline::transform;
use upload_spec_shaper::spec::{DimConstraint, OutputFormat, Spec};

fn jpg_spec() -> Spec {
    let mut s = Spec::new();
    s.format = Some(OutputFormat::Jpeg);
    s
}

fn dims(bytes: &[u8]) -> (u32, u32) {
    let img = decode(bytes);
    (img.width(), img.height())
}

#[test]
fn at_most_scales_down_preserving_aspect() {
    let src = gradient_png(400, 200);
    let mut s = jpg_spec();
    s.width = Some(DimConstraint::AtMost(100));
    s.height = Some(DimConstraint::AtMost(100));
    let c = transform(&src, &s).unwrap();
    assert_eq!(dims(&c.bytes), (100, 50));
}

#[test]
fn at_least_scales_up() {
    let src = gradient_png(100, 50);
    let mut s = jpg_spec();
    s.width = Some(DimConstraint::AtLeast(400));
    let c = transform(&src, &s).unwrap();
    assert_eq!(dims(&c.bytes), (400, 200));
}

#[test]
fn exact_pair_crops_center() {
    let src = gradient_png(400, 200);
    let mut s = jpg_spec();
    s.width = Some(DimConstraint::Exact(200));
    s.height = Some(DimConstraint::Exact(200));
    let c = transform(&src, &s).unwrap();
    assert_eq!(dims(&c.bytes), (200, 200));
}

#[test]
fn exact_one_plus_aspect_derives_other() {
    let src = gradient_png(400, 200);
    let mut s = jpg_spec();
    s.width = Some(DimConstraint::Exact(100));
    s.aspect_ratio = Some(1.0);
    let c = transform(&src, &s).unwrap();
    assert_eq!(dims(&c.bytes), (100, 100));
}

#[test]
fn exact_one_without_aspect_preserves_ratio() {
    let src = gradient_png(400, 200);
    let mut s = jpg_spec();
    s.width = Some(DimConstraint::Exact(100));
    let c = transform(&src, &s).unwrap();
    assert_eq!(dims(&c.bytes), (100, 50));
}

#[test]
fn aspect_only_crops_to_aspect() {
    let src = gradient_png(400, 200);
    let mut s = jpg_spec();
    s.aspect_ratio = Some(1.0);
    let c = transform(&src, &s).unwrap();
    assert_eq!(dims(&c.bytes), (200, 200));
}

#[test]
fn exact_vs_at_most_conflict_is_impossible() {
    let src = gradient_png(400, 400);
    let mut s = jpg_spec();
    s.width = Some(DimConstraint::Exact(200));
    s.height = Some(DimConstraint::AtMost(100));
    s.aspect_ratio = Some(1.0);
    let e = transform(&src, &s).unwrap_err();
    assert_eq!(e.kind_name(), "ImpossibleConstraint");
}
