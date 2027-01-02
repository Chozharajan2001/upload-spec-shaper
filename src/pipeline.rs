use std::io::Cursor;

use image::codecs::jpeg::{JpegEncoder, PixelDensity};
use image::{DynamicImage, ImageFormat, ImageReader};

use crate::error::{Error, ParseError, PipelineError};
use crate::spec::{DimConstraint, OutputFormat, Spec};

pub const MAX_INPUT_BYTES: u64 = 67_108_864; // 64 MiB
pub const MAX_PIXELS: u64 = 60_000_000;
pub const MAX_DIMENSION: u32 = 30_000;
const MAX_ENCODE_ATTEMPTS: usize = 32;
const MAX_SCALE_STEPS: usize = 20;
const DEFAULT_QUALITY: u8 = 90;

/// A transformed candidate, not yet a final file (writing is M3/output.rs).
#[derive(Debug, Clone)]
pub struct Candidate {
    pub bytes: Vec<u8>,
    pub format: OutputFormat,
}

fn check_caps(input_len: usize, w: u32, h: u32) -> Result<(), Error> {
    if w == 0 || h == 0 {
        return Err(PipelineError::InvalidInput("zero dimension".into()).into());
    }
    if input_len as u64 > MAX_INPUT_BYTES
        || w > MAX_DIMENSION
        || h > MAX_DIMENSION
        || w as u64 * h as u64 > MAX_PIXELS
    {
        return Err(PipelineError::InputTooLarge.into());
    }
    Ok(())
}

fn enabled_decode(format: ImageFormat) -> bool {
    matches!(
        format,
        ImageFormat::Jpeg
            | ImageFormat::Png
            | ImageFormat::Gif
            | ImageFormat::WebP
            | ImageFormat::Bmp
            | ImageFormat::Tiff
            | ImageFormat::Pnm
    )
}

fn output_from_sniff(format: ImageFormat) -> Option<OutputFormat> {
    match format {
        ImageFormat::Jpeg => Some(OutputFormat::Jpeg),
        ImageFormat::Png => Some(OutputFormat::Png),
        ImageFormat::WebP => Some(OutputFormat::Webp),
        ImageFormat::Gif => Some(OutputFormat::Gif),
        ImageFormat::Bmp => Some(OutputFormat::Bmp),
        _ => None,
    }
}

fn exact_of(c: Option<DimConstraint>) -> Option<u32> {
    match c {
        Some(DimConstraint::Exact(v)) => Some(v),
        _ => None,
    }
}

fn bound_of(c: Option<DimConstraint>, at_most: bool) -> Option<u32> {
    match c {
        Some(DimConstraint::AtMost(v)) if at_most => Some(v),
        Some(DimConstraint::AtLeast(v)) if !at_most => Some(v),
        _ => None,
    }
}

/// Returns (target_w, target_h, crop_rect(x, y, w, h) if cropping).
type CropRect = (u32, u32, u32, u32);

fn solve_dimensions(w0: u32, h0: u32, spec: &Spec) -> Result<(u32, u32, Option<CropRect>), Error> {
    let exact_w = exact_of(spec.width);
    let exact_h = exact_of(spec.height);
    let canvas_aspect: Option<f64> = match (exact_w, exact_h) {
        (Some(w), Some(h)) => Some(w as f64 / h as f64),
        _ => spec.aspect_ratio,
    };
    let mut crop = (0u32, 0u32, w0, h0);
    let mut cw = w0;
    let mut ch = h0;
    if let Some(ca) = canvas_aspect.filter(|a| a.is_finite() && *a > 0.0) {
        let input_aspect = w0 as f64 / h0 as f64;
        if (input_aspect - ca).abs() > 1e-12 {
            if input_aspect > ca {
                cw = ((h0 as f64 * ca).round() as u32).clamp(1, w0);
            } else {
                ch = ((w0 as f64 / ca).round() as u32).clamp(1, h0);
            }
            crop = ((w0 - cw) / 2, (h0 - ch) / 2, cw, ch);
        }
    }
    let crop_opt = if crop == (0, 0, w0, h0) {
        None
    } else {
        Some(crop)
    };

    let (tw, th) = match (exact_w, exact_h) {
        (Some(w), Some(h)) => (w, h),
        (Some(w), None) => {
            let other = match canvas_aspect {
                Some(ca) => (w as f64 / ca).round() as u32,
                None => (ch as f64 * (w as f64 / cw as f64)).round() as u32,
            };
            (w, other.max(1))
        }
        (None, Some(h)) => {
            let other = match canvas_aspect {
                Some(ca) => (h as f64 * ca).round() as u32,
                None => (cw as f64 * (h as f64 / ch as f64)).round() as u32,
            };
            (other.max(1), h)
        }
        (None, None) => {
            let mut lo = 0.0f64; // only AtLeast bounds raise the floor; AtMost-only scales below 1
            let mut hi = f64::INFINITY;
            if let Some(m) = bound_of(spec.width, true) {
                hi = hi.min(m as f64 / cw as f64);
            }
            if let Some(m) = bound_of(spec.height, true) {
                hi = hi.min(m as f64 / ch as f64);
            }
            if let Some(m) = bound_of(spec.width, false) {
                lo = lo.max(m as f64 / cw as f64);
            }
            if let Some(m) = bound_of(spec.height, false) {
                lo = lo.max(m as f64 / ch as f64);
            }
            if lo > hi {
                return Err(PipelineError::ImpossibleConstraint.into());
            }
            let has_min =
                bound_of(spec.width, false).is_some() || bound_of(spec.height, false).is_some();
            let has_max =
                bound_of(spec.width, true).is_some() || bound_of(spec.height, true).is_some();
            let scale = if has_min {
                lo
            } else if has_max {
                hi.min(1.0)
            } else {
                1.0
            };
            let round_side = |cur: u32, min_v: Option<u32>, max_v: Option<u32>| -> u32 {
                let v = cur as f64 * scale;
                let r = if min_v.is_some() {
                    v.ceil()
                } else if max_v.is_some() {
                    v.floor()
                } else {
                    v.round()
                };
                (r as u32).max(1)
            };
            (
                round_side(cw, bound_of(spec.width, false), bound_of(spec.width, true)),
                round_side(
                    ch,
                    bound_of(spec.height, false),
                    bound_of(spec.height, true),
                ),
            )
        }
    };

    // Final side-constraint check (conflicts like Exact vs AtMost land here).
    let check = |actual: u32, c: Option<DimConstraint>| -> bool {
        match c {
            None => true,
            Some(DimConstraint::Exact(v)) => actual == v,
            Some(DimConstraint::AtMost(v)) => actual <= v,
            Some(DimConstraint::AtLeast(v)) => actual >= v,
        }
    };
    if !check(tw, spec.width) || !check(th, spec.height) {
        return Err(PipelineError::ImpossibleConstraint.into());
    }
    Ok((tw, th, crop_opt))
}

fn flatten_white(img: &DynamicImage) -> image::ImageBuffer<image::Rgb<u8>, Vec<u8>> {
    let rgba = img.to_rgba8();
    let mut out = image::ImageBuffer::new(rgba.width(), rgba.height());
    for (x, y, p) in rgba.enumerate_pixels() {
        let a = p[3] as u32;
        let blend = |fg: u8| ((fg as u32 * a + 255 * (255 - a)) / 255) as u8;
        out.put_pixel(x, y, image::Rgb([blend(p[0]), blend(p[1]), blend(p[2])]));
    }
    out
}

fn normalize(img: DynamicImage, target: OutputFormat) -> DynamicImage {
    if target == OutputFormat::Jpeg {
        DynamicImage::ImageRgb8(flatten_white(&img))
    } else if img.color().has_alpha() {
        DynamicImage::ImageRgba8(img.to_rgba8())
    } else {
        DynamicImage::ImageRgb8(img.to_rgb8())
    }
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// Insert a pHYs chunk after IHDR (image crate PNG encoder writes no density).
fn insert_png_phys(bytes: &[u8], dpi: u32) -> Result<Vec<u8>, Error> {
    let ppm_f = dpi as f64 * 39.3701;
    if !ppm_f.is_finite() || ppm_f > u32::MAX as f64 {
        return Err(ParseError::UnsupportedRequirement(format!("dpi {dpi} for png")).into());
    }
    let ppm = ppm_f.round() as u32;
    // signature(8) + len(4) + type(4) + IHDR(13) + crc(4) = 33
    if bytes.len() < 33 || &bytes[12..16] != b"IHDR" {
        return Err(PipelineError::EncodeFailed.into());
    }
    let mut chunk_data = Vec::with_capacity(9);
    chunk_data.extend_from_slice(&ppm.to_be_bytes());
    chunk_data.extend_from_slice(&ppm.to_be_bytes());
    chunk_data.push(1u8);
    let mut chunk = Vec::with_capacity(21);
    chunk.extend_from_slice(&13u32.to_be_bytes());
    chunk.extend_from_slice(b"pHYs");
    chunk.extend_from_slice(&chunk_data);
    let mut crc_input = Vec::with_capacity(4 + chunk_data.len());
    crc_input.extend_from_slice(b"pHYs");
    crc_input.extend_from_slice(&chunk_data);
    chunk.extend_from_slice(&crc32(&crc_input).to_be_bytes());
    let mut out = Vec::with_capacity(bytes.len() + chunk.len());
    out.extend_from_slice(&bytes[..33]);
    out.extend_from_slice(&chunk);
    out.extend_from_slice(&bytes[33..]);
    Ok(out)
}

fn encode_once(
    img: &DynamicImage,
    format: OutputFormat,
    quality: u8,
    dpi: Option<u32>,
    attempts: &mut usize,
) -> Result<Vec<u8>, Error> {
    if *attempts >= MAX_ENCODE_ATTEMPTS {
        return Err(PipelineError::ImpossibleConstraint.into());
    }
    *attempts += 1;
    let mut cur = Cursor::new(Vec::new());
    let enc_err = |_| Error::from(PipelineError::EncodeFailed);
    match format {
        OutputFormat::Jpeg => {
            let mut enc = JpegEncoder::new_with_quality(&mut cur, quality);
            if let Some(d) = dpi {
                enc.set_pixel_density(PixelDensity::dpi(d as u16));
            }
            enc.encode_image(img).map_err(enc_err)?;
        }
        OutputFormat::Png => {
            img.write_to(&mut cur, ImageFormat::Png).map_err(enc_err)?;
            if let Some(d) = dpi {
                return insert_png_phys(cur.into_inner().as_slice(), d);
            }
        }
        OutputFormat::Webp => {
            img.write_to(&mut cur, ImageFormat::WebP).map_err(enc_err)?;
        }
        OutputFormat::Bmp => {
            img.write_to(&mut cur, ImageFormat::Bmp).map_err(enc_err)?;
        }
        OutputFormat::Gif => {
            img.write_to(&mut cur, ImageFormat::Gif).map_err(enc_err)?;
        }
    }
    Ok(cur.into_inner())
}

/// Transform input bytes per `spec` into candidate bytes (spec §2.4).
/// Writes no file; verification (M3) gates any final output.
/// Sniffed input facts (format + dimensions), after the section 2.4 caps gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProbeInfo {
    pub format: ImageFormat,
    pub width: u32,
    pub height: u32,
}

/// Sniff and caps-check input bytes without decoding pixels.
/// Used by the desktop shell to show original facts before shaping.
pub fn probe(input: &[u8]) -> Result<ProbeInfo, Error> {
    if input.len() as u64 > MAX_INPUT_BYTES {
        return Err(PipelineError::InputTooLarge.into());
    }
    if input.starts_with(b"%PDF") {
        return Err(PipelineError::UnsupportedInputFormat("pdf".into()).into());
    }
    let reader = ImageReader::new(Cursor::new(input))
        .with_guessed_format()
        .map_err(|_| PipelineError::InvalidInput("unrecognized image data".into()))?;
    let sniffed = reader
        .format()
        .ok_or_else(|| Error::from(PipelineError::InvalidInput("unknown format".into())))?;
    if !enabled_decode(sniffed) {
        return Err(PipelineError::UnsupportedInputFormat(format!("{sniffed:?}")).into());
    }
    let (w, h) = ImageReader::new(Cursor::new(input))
        .with_guessed_format()
        .map_err(|_| PipelineError::InvalidInput("unrecognized image data".into()))?
        .into_dimensions()
        .map_err(|_| PipelineError::InvalidInput("could not read dimensions".into()))?;
    check_caps(input.len(), w, h)?;
    Ok(ProbeInfo {
        format: sniffed,
        width: w,
        height: h,
    })
}

pub fn transform(input: &[u8], spec: &Spec) -> Result<Candidate, Error> {
    spec.validate()?;
    let info = probe(input)?;
    let (w0, h0) = (info.width, info.height);
    let sniffed = info.format;

    let resolved = match spec.format {
        Some(f) => f,
        None => output_from_sniff(sniffed).ok_or_else(|| {
            Error::from(ParseError::UnsupportedRequirement(format!(
                "keep-format with {:?} target",
                sniffed
            )))
        })?,
    };

    let dpi_value = spec.dpi.map(|d| d.value());
    if let Some(d) = dpi_value {
        let bad = match resolved {
            OutputFormat::Jpeg => d > 65_535,
            OutputFormat::Png => (d as f64 * 39.3701) > u32::MAX as f64,
            _ => true,
        };
        if bad {
            return Err(ParseError::UnsupportedRequirement(format!(
                "dpi {d} with {} output",
                resolved.canonical_name()
            ))
            .into());
        }
    }

    let mut decoder = ImageReader::new(Cursor::new(input))
        .with_guessed_format()
        .map_err(|_| PipelineError::InvalidInput("unrecognized image data".into()))?
        .into_decoder()
        .map_err(|_| PipelineError::InvalidInput("could not construct decoder".into()))?;
    let orientation = image::ImageDecoder::orientation(&mut decoder)
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut decoded = DynamicImage::from_decoder(decoder)
        .map_err(|_| PipelineError::InvalidInput("corrupt or truncated image".into()))?;
    decoded.apply_orientation(orientation);

    let img = normalize(decoded, resolved);
    let (tw, th, crop) = solve_dimensions(w0, h0, spec)?;
    // solve_dimensions was computed from pre-orientation dims when orientation
    // swaps axes; recompute cheaply if the oriented image differs in shape.
    let (iw, ih) = (img.width(), img.height());
    let (tw, th, crop) = if (iw, ih) != (w0, h0) {
        solve_dimensions(iw, ih, spec)?
    } else {
        (tw, th, crop)
    };
    let cropped = match crop {
        Some((x, y, cw, ch)) => img.crop_imm(x, y, cw, ch),
        None => img,
    };
    let mut current = if cropped.width() == tw && cropped.height() == th {
        cropped
    } else {
        cropped.resize_exact(tw, th, image::imageops::FilterType::Lanczos3)
    };

    let exact_locked = exact_of(spec.width).is_some() || exact_of(spec.height).is_some();
    let is_lossy = resolved == OutputFormat::Jpeg;
    let mut attempts = 0usize;
    let mut scale_steps = 0usize;
    loop {
        let candidate: Option<Vec<u8>> = if is_lossy {
            match spec.max_bytes {
                None => Some(encode_once(
                    &current,
                    resolved,
                    DEFAULT_QUALITY,
                    dpi_value,
                    &mut attempts,
                )?),
                Some(max) => {
                    let mut lo: i32 = 1;
                    let mut hi: i32 = 100;
                    let mut best: Option<Vec<u8>> = None;
                    while lo <= hi {
                        let mid = ((lo + hi) / 2) as u8;
                        let bytes = encode_once(&current, resolved, mid, dpi_value, &mut attempts)?;
                        if (bytes.len() as u64) <= max {
                            best = Some(bytes);
                            lo = mid as i32 + 1;
                        } else {
                            hi = mid as i32 - 1;
                        }
                    }
                    best
                }
            }
        } else {
            let bytes = encode_once(
                &current,
                resolved,
                DEFAULT_QUALITY,
                dpi_value,
                &mut attempts,
            )?;
            match spec.max_bytes {
                None => Some(bytes),
                Some(max) if (bytes.len() as u64) <= max => Some(bytes),
                Some(_) => None,
            }
        };
        if let Some(bytes) = candidate {
            return Ok(Candidate {
                bytes,
                format: resolved,
            });
        }
        if exact_locked || scale_steps >= MAX_SCALE_STEPS || attempts >= MAX_ENCODE_ATTEMPTS {
            return Err(PipelineError::ImpossibleConstraint.into());
        }
        let nw = ((current.width() as f64 * 0.9).round() as u32).max(1);
        let nh = ((current.height() as f64 * 0.9).round() as u32).max(1);
        if nw == current.width() && nh == current.height() {
            return Err(PipelineError::ImpossibleConstraint.into());
        }
        current = current.resize_exact(nw, nh, image::imageops::FilterType::Lanczos3);
        scale_steps += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caps_boundaries() {
        assert!(check_caps(1024, 100, 100).is_ok());
        assert!(check_caps(MAX_INPUT_BYTES as usize, 100, 100).is_ok());
        assert_eq!(
            check_caps(MAX_INPUT_BYTES as usize + 1, 100, 100)
                .unwrap_err()
                .kind_name(),
            "InputTooLarge"
        );
        assert_eq!(
            check_caps(1024, 30_001, 10).unwrap_err().kind_name(),
            "InputTooLarge"
        );
        assert_eq!(
            check_caps(1024, 10_000, 6_001).unwrap_err().kind_name(),
            "InputTooLarge"
        );
        assert_eq!(
            check_caps(1024, 0, 100).unwrap_err().kind_name(),
            "InvalidInput"
        );
    }

    #[test]
    fn probe_sniffs_png_without_decoding() {
        let img = DynamicImage::new_rgb8(4, 3);
        let mut bytes = Vec::new();
        img.write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
            .unwrap();
        let info = probe(&bytes).unwrap();
        assert_eq!(info.format, ImageFormat::Png);
        assert_eq!((info.width, info.height), (4, 3));
    }

    #[test]
    fn probe_rejects_pdf_and_garbage() {
        assert_eq!(
            probe(b"%PDF-1.7 junk").unwrap_err().kind_name(),
            "UnsupportedInputFormat"
        );
        assert_eq!(
            probe(b"not an image").unwrap_err().kind_name(),
            "InvalidInput"
        );
    }

    #[test]
    fn crc32_known_vector() {
        // CRC-32 of "123456789" is the standard check value 0xCBF43926.
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }
}
