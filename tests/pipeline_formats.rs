mod common;

use std::io::Cursor;

use common::{decode, gradient_jpeg, gradient_png, sniffed_format};
use upload_spec_shaper::pipeline::transform;
use upload_spec_shaper::spec::{DimConstraint, DpiConstraint, OutputFormat, Spec};

fn spec_with(format: OutputFormat) -> Spec {
    let mut s = Spec::new();
    s.format = Some(format);
    s
}

#[test]
fn png_to_jpeg_exact_dims_under_byte_target() {
    let src = gradient_png(320, 240);
    let mut s = spec_with(OutputFormat::Jpeg);
    s.max_bytes = Some(102400);
    s.width = Some(DimConstraint::Exact(200));
    s.height = Some(DimConstraint::Exact(230));
    let c = transform(&src, &s).unwrap();
    assert_eq!(c.format, OutputFormat::Jpeg);
    assert!(c.bytes.len() <= 102400, "bytes={}", c.bytes.len());
    let img = decode(&c.bytes);
    assert_eq!((img.width(), img.height()), (200, 230));
    assert_eq!(sniffed_format(&c.bytes), Some(image::ImageFormat::Jpeg));
}

#[test]
fn jpeg_to_png_keeps_dims() {
    let src = gradient_jpeg(320, 240);
    let c = transform(&src, &spec_with(OutputFormat::Png)).unwrap();
    assert_eq!(sniffed_format(&c.bytes), Some(image::ImageFormat::Png));
    let img = decode(&c.bytes);
    assert_eq!((img.width(), img.height()), (320, 240));
}

#[test]
fn webp_lossless_roundtrip_dims() {
    let src = gradient_png(64, 48);
    let c = transform(&src, &spec_with(OutputFormat::Webp)).unwrap();
    let img = decode(&c.bytes);
    assert_eq!((img.width(), img.height()), (64, 48));
}

#[test]
fn dpi_written_for_jpeg() {
    let src = gradient_png(40, 30);
    let mut s = spec_with(OutputFormat::Jpeg);
    s.dpi = Some(DpiConstraint::AtLeast(300));
    let c = transform(&src, &s).unwrap();
    assert_eq!(&c.bytes[6..11], b"JFIF\0");
    assert_eq!(c.bytes[13], 1); // JFIF density unit: inches
    let xden = u16::from_be_bytes([c.bytes[14], c.bytes[15]]);
    let yden = u16::from_be_bytes([c.bytes[16], c.bytes[17]]);
    assert_eq!((xden, yden), (300, 300));
}

#[test]
fn dpi_written_for_png_phys() {
    let src = gradient_png(40, 30);
    let mut s = spec_with(OutputFormat::Png);
    s.dpi = Some(DpiConstraint::Exact(300));
    let c = transform(&src, &s).unwrap();
    let pos = c
        .bytes
        .windows(4)
        .position(|w| w == b"pHYs")
        .expect("pHYs chunk present");
    let ppm_x = u32::from_be_bytes(c.bytes[pos + 4..pos + 8].try_into().unwrap());
    let ppm_y = u32::from_be_bytes(c.bytes[pos + 8..pos + 12].try_into().unwrap());
    assert_eq!(ppm_x, 11811); // round(300 * 39.3701)
    assert_eq!(ppm_y, 11811);
    assert_eq!(c.bytes[pos + 12], 1);
}

#[test]
fn dpi_with_webp_is_unsupported() {
    let src = gradient_png(40, 30);
    let mut s = spec_with(OutputFormat::Webp);
    s.dpi = Some(DpiConstraint::AtLeast(300));
    let e = transform(&src, &s).unwrap_err();
    assert_eq!(e.kind_name(), "UnsupportedRequirement");
}

fn insert_exif_orientation6(jpeg: &[u8]) -> Vec<u8> {
    // APP1 "Exif\0\0" + TIFF: II, 42, offset 8, one IFD entry tag 0x0112 = 6 (SHORT)
    let mut tiff: Vec<u8> = Vec::new();
    tiff.extend_from_slice(b"II");
    tiff.extend_from_slice(&42u16.to_le_bytes());
    tiff.extend_from_slice(&8u32.to_le_bytes());
    tiff.extend_from_slice(&1u16.to_le_bytes());
    tiff.extend_from_slice(&0x0112u16.to_le_bytes());
    tiff.extend_from_slice(&3u16.to_le_bytes()); // SHORT
    tiff.extend_from_slice(&1u32.to_le_bytes()); // count
    tiff.extend_from_slice(&6u16.to_le_bytes());
    tiff.extend_from_slice(&0u16.to_le_bytes()); // padding
    tiff.extend_from_slice(&0u32.to_le_bytes()); // next IFD
    let mut payload: Vec<u8> = Vec::new();
    payload.extend_from_slice(b"Exif\0\0");
    payload.extend_from_slice(&tiff);
    let mut segment: Vec<u8> = Vec::new();
    segment.extend_from_slice(&[0xFF, 0xE1]);
    segment.extend_from_slice(&((payload.len() + 2) as u16).to_be_bytes());
    segment.extend_from_slice(&payload);
    // COM segment with a marker string that must NOT survive stripping.
    let com = b"SECRETXYZ";
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(&jpeg[..2]);
    out.extend_from_slice(&segment);
    out.extend_from_slice(&[0xFF, 0xFE]);
    out.extend_from_slice(&((com.len() + 2) as u16).to_be_bytes());
    out.extend_from_slice(com);
    out.extend_from_slice(&jpeg[2..]);
    out
}

#[test]
fn exif_orientation_applied_and_metadata_stripped() {
    let src = insert_exif_orientation6(&gradient_jpeg(40, 20));
    let c = transform(&src, &spec_with(OutputFormat::Jpeg)).unwrap();
    let img = decode(&c.bytes);
    assert_eq!(
        (img.width(), img.height()),
        (20, 40),
        "orientation 6 swaps axes"
    );
    assert!(
        !c.bytes.windows(9).any(|w| w == b"SECRETXYZ"),
        "source comment metadata must be stripped"
    );
}

#[test]
fn pdf_bytes_are_unsupported_input() {
    let e = transform(b"%PDF-1.4 not an image", &spec_with(OutputFormat::Jpeg)).unwrap_err();
    assert_eq!(e.kind_name(), "UnsupportedInputFormat");
}

#[test]
fn truncated_png_is_invalid_input() {
    let mut src = gradient_png(64, 64);
    src.truncate(40);
    let e = transform(&src, &spec_with(OutputFormat::Jpeg)).unwrap_err();
    assert_eq!(e.kind_name(), "InvalidInput");
}

#[test]
fn tiff_keep_format_is_unsupported() {
    // TIFF decodes in M2, but keep-format resolves to TIFF which is not an output format.
    let mut buf = Cursor::new(Vec::new());
    let img = decode(&gradient_png(24, 16));
    img.write_to(&mut buf, image::ImageFormat::Tiff).unwrap();
    let mut s = Spec::new();
    s.max_bytes = Some(1_000_000);
    let e = transform(buf.into_inner().as_slice(), &s).unwrap_err();
    assert_eq!(e.kind_name(), "UnsupportedRequirement");
}
