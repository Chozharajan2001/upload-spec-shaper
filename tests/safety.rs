mod common;

use common::gradient_png;
use upload_spec_shaper::pipeline::{transform, MAX_INPUT_BYTES};
use upload_spec_shaper::spec::{OutputFormat, Spec};

fn jpeg_spec() -> Spec {
    let mut s = Spec::new();
    s.format = Some(OutputFormat::Jpeg);
    s
}

#[test]
fn truncated_images_rejected_never_panic() {
    let full = gradient_png(64, 64);
    for cut in [10usize, 20, 33, 60, 200] {
        let truncated = &full[..cut.min(full.len())];
        let r = transform(truncated, &jpeg_spec());
        assert!(r.is_err(), "cut={cut} unexpectedly ok");
    }
}

#[test]
fn plain_text_is_invalid_input() {
    let e = transform(b"hello world, not an image", &jpeg_spec()).unwrap_err();
    assert_eq!(e.kind_name(), "InvalidInput");
}

#[test]
fn zero_dimension_header_rejected() {
    let mut bytes = gradient_png(40, 30);
    // PNG IHDR width field at offset 16..20.
    bytes[16..20].copy_from_slice(&0u32.to_be_bytes());
    let e = transform(&bytes, &jpeg_spec()).unwrap_err();
    assert_eq!(e.kind_name(), "InvalidInput");
}

#[test]
fn oversize_input_rejected_before_decode() {
    let big = vec![0u8; MAX_INPUT_BYTES as usize + 1];
    let e = transform(&big, &jpeg_spec()).unwrap_err();
    assert_eq!(e.kind_name(), "InputTooLarge");
}

#[test]
fn empty_input_rejected() {
    let e = transform(&[], &jpeg_spec()).unwrap_err();
    assert!(e.kind_name() == "InvalidInput" || e.kind_name() == "UnsupportedInputFormat");
}
