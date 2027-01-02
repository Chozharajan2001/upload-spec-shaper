use std::io::Cursor;

use image::ImageReader;

use crate::error::{Error, VerificationError};
use crate::spec::{DimConstraint, DpiConstraint, OutputFormat, Spec};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldCheck {
    pub field: &'static str,
    pub required: String,
    pub actual: String,
    pub passed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationReport {
    pub checks: Vec<FieldCheck>,
    pub all_pass: bool,
}

pub fn human_bytes(n: u64) -> String {
    if n < 1024 {
        format!("{n} B")
    } else if n < 1024 * 1024 {
        format!("{:.1} KB", n as f64 / 1024.0)
    } else if n < 1024 * 1024 * 1024 {
        format!("{:.1} MB", n as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.1} GB", n as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}

/// Plain label/value rows describing a `Spec` — the "Understood rules" rendering
/// shared by the desktop shell and the CLI preview (one source, no copies).
pub fn spec_rows(spec: &Spec) -> Vec<(&'static str, String)> {
    let mut rows = Vec::new();
    if let Some(f) = spec.format {
        rows.push(("Format", f.canonical_name().to_uppercase()));
    }
    if let Some(n) = spec.max_bytes {
        rows.push((
            "Max size",
            format!("\u{2264} {} ({n} bytes)", human_bytes(n)),
        ));
    }
    if let Some(w) = spec.width {
        rows.push(("Width", dim_row_words(w)));
    }
    if let Some(h) = spec.height {
        rows.push(("Height", dim_row_words(h)));
    }
    if let Some(a) = spec.aspect_ratio {
        rows.push(("Aspect ratio", format!("{a:.4}")));
    }
    if let Some(d) = spec.dpi {
        let word = match d {
            DpiConstraint::AtLeast(_) => "at least",
            DpiConstraint::Exact(_) => "exactly",
        };
        rows.push(("DPI", format!("{word} {}", d.value())));
    }
    rows
}

fn dim_row_words(c: DimConstraint) -> String {
    match c {
        DimConstraint::Exact(v) => format!("= {v} px"),
        DimConstraint::AtMost(v) => format!("\u{2264} {v} px"),
        DimConstraint::AtLeast(v) => format!("\u{2265} {v} px"),
    }
}

fn sniff_display(bytes: &[u8]) -> Option<(image::ImageFormat, String)> {
    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let fmt = reader.format()?;
    let name = match fmt {
        image::ImageFormat::Jpeg => "jpeg",
        image::ImageFormat::Png => "png",
        image::ImageFormat::Gif => "gif",
        image::ImageFormat::WebP => "webp",
        image::ImageFormat::Bmp => "bmp",
        other => return Some((fmt, format!("{other:?}").to_lowercase())),
    };
    Some((fmt, name.to_string()))
}

fn read_dpi(bytes: &[u8], sniffed: image::ImageFormat) -> Option<u32> {
    match sniffed {
        image::ImageFormat::Jpeg => {
            let pos = bytes.windows(5).position(|w| w == b"JFIF\0")?;
            // JFIF: id(5) version(2) units(1) xdensity(2) ydensity(2)
            let units = *bytes.get(pos + 7)?;
            if units != 1 {
                return None;
            }
            let x = u16::from_be_bytes([*bytes.get(pos + 8)?, *bytes.get(pos + 9)?]);
            Some(x as u32)
        }
        image::ImageFormat::Png => {
            let pos = bytes.windows(4).position(|w| w == b"pHYs")?;
            let unit = *bytes.get(pos + 12)?;
            if unit != 1 {
                return None;
            }
            let ppm = u32::from_be_bytes([
                *bytes.get(pos + 4)?,
                *bytes.get(pos + 5)?,
                *bytes.get(pos + 6)?,
                *bytes.get(pos + 7)?,
            ]);
            Some((ppm as f64 / 39.3701).round() as u32)
        }
        _ => None,
    }
}

fn dim_required(c: DimConstraint) -> String {
    match c {
        DimConstraint::Exact(v) => format!("{v}"),
        DimConstraint::AtMost(v) => format!("≤{v}"),
        DimConstraint::AtLeast(v) => format!("≥{v}"),
    }
}

fn dim_passes(actual: u32, c: DimConstraint) -> bool {
    match c {
        DimConstraint::Exact(v) => actual == v,
        DimConstraint::AtMost(v) => actual <= v,
        DimConstraint::AtLeast(v) => actual >= v,
    }
}

/// Independently re-inspect candidate bytes against the spec (spec §2.5).
/// Uses only the bytes + spec + expected format — never pipeline internals.
pub fn verify(
    candidate: &[u8],
    spec: &Spec,
    expected: OutputFormat,
) -> Result<VerificationReport, Error> {
    let (sniffed, actual_format_name) = match sniff_display(candidate) {
        Some(v) => v,
        None => return Err(VerificationError::Decode.into()),
    };
    let img = ImageReader::new(Cursor::new(candidate))
        .with_guessed_format()
        .map_err(|_| Error::from(VerificationError::Decode))?
        .decode()
        .map_err(|_| Error::from(VerificationError::Decode))?;

    let mut checks: Vec<FieldCheck> = Vec::new();
    let expected_name = expected.canonical_name();
    checks.push(FieldCheck {
        field: "format",
        required: expected_name.to_string(),
        passed: actual_format_name == expected_name,
        actual: actual_format_name.clone(),
    });

    if let Some(max) = spec.max_bytes {
        checks.push(FieldCheck {
            field: "max_bytes",
            required: format!("≤ {}", human_bytes(max)),
            actual: human_bytes(candidate.len() as u64),
            passed: (candidate.len() as u64) <= max,
        });
    }

    if spec.width.is_some() || spec.height.is_some() {
        let req_w = spec.width.map(dim_required).unwrap_or_else(|| "*".into());
        let req_h = spec.height.map(dim_required).unwrap_or_else(|| "*".into());
        let passed = spec
            .width
            .map(|c| dim_passes(img.width(), c))
            .unwrap_or(true)
            && spec
                .height
                .map(|c| dim_passes(img.height(), c))
                .unwrap_or(true);
        checks.push(FieldCheck {
            field: "dimensions",
            required: format!("{req_w}x{req_h} px"),
            actual: format!("{}x{} px", img.width(), img.height()),
            passed,
        });
    }

    if let Some(want) = spec.aspect_ratio {
        let actual_ratio = img.width() as f64 / img.height().max(1) as f64;
        let passed = want > 0.0 && ((actual_ratio - want).abs() / want) <= 0.01;
        checks.push(FieldCheck {
            field: "aspect_ratio",
            required: format!("{want:.4}"),
            actual: format!("{actual_ratio:.4}"),
            passed,
        });
    }

    if let Some(dpi) = spec.dpi {
        let actual_dpi = read_dpi(candidate, sniffed);
        let (required, passed) = match dpi {
            DpiConstraint::AtLeast(v) => (
                format!("≥{v} DPI"),
                actual_dpi.map(|a| a >= v).unwrap_or(false),
            ),
            DpiConstraint::Exact(v) => (
                format!("{v} DPI"),
                actual_dpi.map(|a| a == v).unwrap_or(false),
            ),
        };
        checks.push(FieldCheck {
            field: "dpi",
            required,
            actual: actual_dpi
                .map(|a| format!("{a} DPI"))
                .unwrap_or_else(|| "none".into()),
            passed,
        });
    }

    let all_pass = checks.iter().all(|c| c.passed);
    let report = VerificationReport { checks, all_pass };
    if report.all_pass {
        Ok(report)
    } else {
        Err(VerificationError::Mismatch(report).into())
    }
}
