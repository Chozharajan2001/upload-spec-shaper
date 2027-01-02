use crate::error::{Error, ParseError, ValidationError};
use crate::spec::{DimConstraint, DpiConstraint, OutputFormat, Spec};

#[derive(Debug, Clone, PartialEq)]
enum TokKind {
    Word,
    Number,
    Symbol,
}

#[derive(Debug, Clone)]
struct Token {
    kind: TokKind,
    text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Exact,
    AtMost,
    AtLeast,
}

fn tokenize(text: &str) -> Vec<Token> {
    let chars: Vec<char> = text.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            // decimal part only when '.' is followed by a digit
            if i + 1 < chars.len() && chars[i] == '.' && chars[i + 1].is_ascii_digit() {
                i += 1;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
            }
            tokens.push(Token {
                kind: TokKind::Number,
                text: chars[start..i].iter().collect(),
            });
        } else if c.is_alphabetic() {
            let start = i;
            while i < chars.len() && chars[i].is_alphabetic() {
                i += 1;
            }
            tokens.push(Token {
                kind: TokKind::Word,
                text: chars[start..i].iter().collect(),
            });
        } else if (c == '<' || c == '>') && i + 1 < chars.len() && chars[i + 1] == '=' {
            tokens.push(Token {
                kind: TokKind::Symbol,
                text: chars[i..i + 2].iter().collect(),
            });
            i += 2;
        } else {
            tokens.push(Token {
                kind: TokKind::Symbol,
                text: c.to_string(),
            });
            i += 1;
        }
    }
    tokens
}

fn normalize(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (idx, ch) in chars.iter().enumerate() {
        match ch {
            '×' | '✕' => out.push('x'),
            ',' => {
                let prev_digit = idx > 0 && chars[idx - 1].is_ascii_digit();
                let next_digit = idx + 1 < chars.len() && chars[idx + 1].is_ascii_digit();
                if !(prev_digit && next_digit) {
                    out.push(',');
                }
            }
            _ => out.push(*ch),
        }
    }
    out.to_ascii_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn size_factor(unit: &str) -> Option<u64> {
    match unit {
        "b" | "byte" | "bytes" => Some(1),
        "kb" | "kib" => Some(1024),
        "mb" | "mib" => Some(1024 * 1024),
        "gb" | "gib" => Some(1024 * 1024 * 1024),
        _ => None,
    }
}

fn is_px(word: &str) -> bool {
    matches!(word, "px" | "pixel" | "pixels")
}

fn parse_dim_value(text: &str) -> Result<u32, Error> {
    if text.contains('.') {
        return Err(ParseError::UnparsedClause(text.to_string()).into());
    }
    match text.parse::<u64>() {
        Ok(v) if v > u32::MAX as u64 => Err(ValidationError::DimensionOverflow.into()),
        Ok(v) => Ok(v as u32),
        Err(_) => Err(ValidationError::DimensionOverflow.into()),
    }
}

fn parse_size_bytes(qty_text: &str, unit: &str) -> Result<u64, Error> {
    let factor = size_factor(unit).unwrap_or(1) as f64;
    let qty: f64 = qty_text.parse().unwrap_or(f64::NAN);
    let bytes = (qty * factor).round();
    if !bytes.is_finite() || bytes > u64::MAX as f64 {
        return Err(ValidationError::UnitOverflow.into());
    }
    Ok(bytes as u64)
}

fn format_output(f: OutputFormat) -> &'static str {
    f.canonical_name()
}

struct Scanner {
    tokens: Vec<Token>,
    consumed: Vec<bool>,
    spec: Spec,
}

impl Scanner {
    fn new(tokens: Vec<Token>) -> Self {
        let n = tokens.len();
        Self {
            tokens,
            consumed: vec![false; n],
            spec: Spec::new(),
        }
    }

    fn word_at(&self, i: usize) -> Option<&str> {
        self.tokens
            .get(i)
            .filter(|t| t.kind == TokKind::Word)
            .map(|t| t.text.as_str())
    }

    fn num_at(&self, i: usize) -> Option<&str> {
        self.tokens
            .get(i)
            .filter(|t| t.kind == TokKind::Number)
            .map(|t| t.text.as_str())
    }

    fn sym_at(&self, i: usize, s: &str) -> bool {
        self.tokens
            .get(i)
            .map(|t| t.kind == TokKind::Symbol && t.text == s)
            .unwrap_or(false)
    }

    fn mark(&mut self, indices: &[usize]) {
        for &i in indices {
            if i < self.consumed.len() {
                self.consumed[i] = true;
            }
        }
    }

    fn span_text(&self, indices: &[usize]) -> String {
        indices
            .iter()
            .filter_map(|&i| self.tokens.get(i))
            .map(|t| t.text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Comparator phrase starting exactly at `i` (for size patterns).
    fn comparator_at(&self, i: usize) -> Option<(Mode, usize)> {
        let phrases: &[(&[&str], Mode)] = &[
            (&["no", "more", "than"], Mode::AtMost),
            (&["less", "than"], Mode::AtMost),
            (&["at", "most"], Mode::AtMost),
            (&["at", "least"], Mode::AtLeast),
            (&["up", "to"], Mode::AtMost),
            (&["under"], Mode::AtMost),
            (&["below"], Mode::AtMost),
            (&["maximum"], Mode::AtMost),
            (&["max"], Mode::AtMost),
            (&["minimum"], Mode::AtLeast),
            (&["min"], Mode::AtLeast),
            (&["exactly"], Mode::Exact),
            (&["exact"], Mode::Exact),
        ];
        for (words, mode) in phrases {
            if words
                .iter()
                .enumerate()
                .all(|(k, w)| self.word_at(i + k) == Some(w))
            {
                return Some((*mode, words.len()));
            }
        }
        if self.sym_at(i, "<=") || self.sym_at(i, "<") || self.sym_at(i, "≤") {
            return Some((Mode::AtMost, 1));
        }
        None
    }

    /// Comparator phrase immediately before token `idx` (for dims/DPI).
    /// Returns (mode, tokens consumed by the phrase); default Exact.
    fn mode_before(&self, idx: usize) -> (Mode, Vec<usize>) {
        let mut prev: Vec<usize> = Vec::new();
        let mut j = idx;
        while j > 0 {
            j -= 1;
            if !self.consumed[j] {
                prev.push(j);
            }
            if prev.len() == 3 {
                break;
            }
        }
        prev.reverse();
        let texts: Vec<&str> = prev.iter().map(|&i| self.tokens[i].text.as_str()).collect();
        let ends_with = |pat: &[&str]| -> bool {
            texts.len() >= pat.len() && &texts[texts.len() - pat.len()..] == pat
        };
        let take = |pat: &[&str], mode: Mode, this: &Self| -> Option<(Mode, Vec<usize>)> {
            if ends_with(pat) {
                let start = prev.len() - pat.len();
                let _ = this;
                Some((mode, prev[start..].to_vec()))
            } else {
                None
            }
        };
        if let Some(r) = take(&["no", "more", "than"], Mode::AtMost, self) {
            return r;
        }
        if let Some(r) = take(&["less", "than"], Mode::AtMost, self) {
            return r;
        }
        if let Some(r) = take(&["at", "most"], Mode::AtMost, self) {
            return r;
        }
        if let Some(r) = take(&["at", "least"], Mode::AtLeast, self) {
            return r;
        }
        if let Some(r) = take(&["up", "to"], Mode::AtMost, self) {
            return r;
        }
        match texts.last().copied() {
            Some("maximum") | Some("max") | Some("under") | Some("below") | Some("<=")
            | Some("<") | Some("≤") => (Mode::AtMost, prev[prev.len() - 1..].to_vec()),
            Some("minimum") | Some("min") => (Mode::AtLeast, prev[prev.len() - 1..].to_vec()),
            Some("exactly") | Some("exact") => (Mode::Exact, prev[prev.len() - 1..].to_vec()),
            _ => (Mode::Exact, Vec::new()),
        }
    }

    fn set_format(&mut self, f: OutputFormat) -> Result<(), Error> {
        match self.spec.format {
            None => {
                self.spec.format = Some(f);
                Ok(())
            }
            Some(existing) if existing == f => Ok(()),
            Some(existing) => Err(ParseError::Conflicting {
                field: "format",
                values: vec![
                    format_output(existing).to_string(),
                    format_output(f).to_string(),
                ],
            }
            .into()),
        }
    }

    fn set_max_bytes(&mut self, v: u64) -> Result<(), Error> {
        match self.spec.max_bytes {
            None => {
                self.spec.max_bytes = Some(v);
                Ok(())
            }
            Some(existing) if existing == v => Ok(()),
            Some(existing) => Err(ParseError::Conflicting {
                field: "max_bytes",
                values: vec![existing.to_string(), v.to_string()],
            }
            .into()),
        }
    }

    fn set_dim(&mut self, is_width: bool, c: DimConstraint) -> Result<(), Error> {
        let slot = if is_width {
            &mut self.spec.width
        } else {
            &mut self.spec.height
        };
        match *slot {
            None => {
                *slot = Some(c);
                Ok(())
            }
            Some(existing) if existing == c => Ok(()),
            Some(existing) => Err(ParseError::Conflicting {
                field: if is_width { "width" } else { "height" },
                values: vec![
                    format!("{}:{}", existing.mode_name(), existing.value()),
                    format!("{}:{}", c.mode_name(), c.value()),
                ],
            }
            .into()),
        }
    }

    fn set_aspect(&mut self, v: f64) -> Result<(), Error> {
        match self.spec.aspect_ratio {
            None => {
                self.spec.aspect_ratio = Some(v);
                Ok(())
            }
            Some(existing) if existing.to_bits() == v.to_bits() => Ok(()),
            Some(existing) => Err(ParseError::Conflicting {
                field: "aspect_ratio",
                values: vec![existing.to_string(), v.to_string()],
            }
            .into()),
        }
    }

    fn set_dpi(&mut self, c: DpiConstraint) -> Result<(), Error> {
        match self.spec.dpi {
            None => {
                self.spec.dpi = Some(c);
                Ok(())
            }
            Some(existing) if existing == c => Ok(()),
            Some(existing) => Err(ParseError::Conflicting {
                field: "dpi",
                values: vec![format!("{:?}", existing), format!("{:?}", c)],
            }
            .into()),
        }
    }

    fn dim_from_mode(mode: Mode, v: u32) -> DimConstraint {
        match mode {
            Mode::Exact => DimConstraint::Exact(v),
            Mode::AtMost => DimConstraint::AtMost(v),
            Mode::AtLeast => DimConstraint::AtLeast(v),
        }
    }

    fn run(&mut self) -> Result<Spec, Error> {
        self.run_inner()
    }

    fn run_inner(&mut self) -> Result<Spec, Error> {
        let unsupported_units = [
            "inch",
            "inches",
            "cm",
            "mm",
            "centimeter",
            "centimeters",
            "centimetre",
            "centimetres",
        ];
        let unsupported_formats = [
            "pdf", "tiff", "tif", "avif", "heic", "heif", "svg", "doc", "docx",
        ];
        let mut i = 0usize;
        while i < self.tokens.len() {
            if self.consumed[i] {
                i += 1;
                continue;
            }
            // Recognized-but-unsupported physical units fail loud (spec 2.3).
            if let Some(w) = self.word_at(i) {
                if unsupported_units.contains(&w) {
                    return Err(ParseError::UnsupportedRequirement(w.to_string()).into());
                }
            }
            // Aspect: NUM ':' NUM
            if self.num_at(i).is_some() && self.sym_at(i + 1, ":") && self.num_at(i + 2).is_some() {
                let w: f64 = self.num_at(i).unwrap().parse().unwrap_or(f64::NAN);
                let h: f64 = self.num_at(i + 2).unwrap().parse().unwrap_or(f64::NAN);
                self.set_aspect(w / h)?;
                self.mark(&[i, i + 1, i + 2]);
                i += 3;
                continue;
            }
            // Dimension pair: NUM 'x' NUM [px]
            if self.num_at(i).is_some()
                && self.word_at(i + 1) == Some("x")
                && self.num_at(i + 2).is_some()
            {
                let (mode, used) = self.mode_before(i);
                self.mark(&used);
                let w = parse_dim_value(self.num_at(i).unwrap())?;
                let h = parse_dim_value(self.num_at(i + 2).unwrap())?;
                self.set_dim(true, Self::dim_from_mode(mode, w))?;
                self.set_dim(false, Self::dim_from_mode(mode, h))?;
                self.mark(&[i, i + 1, i + 2]);
                i += 3;
                if self.word_at(i).map(is_px).unwrap_or(false) {
                    self.mark(&[i]);
                    i += 1;
                }
                continue;
            }
            // Size with comparator phrase at i
            if let Some((mode, len)) = self.comparator_at(i) {
                let ni = i + len;
                let is_size = self.num_at(ni).is_some()
                    && self
                        .word_at(ni + 1)
                        .map(|w| size_factor(w).is_some())
                        .unwrap_or(false);
                if is_size {
                    let span: Vec<usize> = (i..ni + 2).collect();
                    let text = self.span_text(&span);
                    match mode {
                        Mode::AtLeast => {
                            return Err(ParseError::UnsupportedRequirement(text).into())
                        }
                        Mode::Exact => return Err(ParseError::UnsupportedRequirement(text).into()),
                        Mode::AtMost => {}
                    }
                    let bytes =
                        parse_size_bytes(self.num_at(ni).unwrap(), self.word_at(ni + 1).unwrap())?;
                    self.set_max_bytes(bytes)?;
                    self.mark(&span);
                    i = ni + 2;
                    continue;
                }
            }
            // Bare size: NUM + size-unit (not when followed by wide/tall)
            if self.num_at(i).is_some()
                && self
                    .word_at(i + 1)
                    .map(|w| size_factor(w).is_some())
                    .unwrap_or(false)
            {
                let after = self.word_at(i + 2);
                if after == Some("wide") || after == Some("tall") {
                    i += 1;
                    continue;
                }
                let bytes =
                    parse_size_bytes(self.num_at(i).unwrap(), self.word_at(i + 1).unwrap())?;
                self.set_max_bytes(bytes)?;
                self.mark(&[i, i + 1]);
                i += 2;
                continue;
            }
            // DPI: NUM + dpi|ppi
            if self.num_at(i).is_some() && matches!(self.word_at(i + 1), Some("dpi") | Some("ppi"))
            {
                let (mode, used) = self.mode_before(i);
                let v = parse_dim_value(self.num_at(i).unwrap())?;
                let c = match mode {
                    Mode::AtMost => {
                        return Err(
                            ParseError::UnsupportedRequirement(self.span_text(&[i, i + 1])).into(),
                        )
                    }
                    Mode::Exact if !used.is_empty() => DpiConstraint::Exact(v),
                    _ => DpiConstraint::AtLeast(v),
                };
                self.mark(&used);
                self.set_dpi(c)?;
                self.mark(&[i, i + 1]);
                i += 2;
                continue;
            }
            // Labelled dimension: (width|height|w|h) [':'] NUM [px]
            if let Some(w) = self.word_at(i) {
                let side = match w {
                    "width" | "w" => Some(true),
                    "height" | "h" => Some(false),
                    _ => None,
                };
                if let Some(is_width) = side {
                    let mut j = i + 1;
                    if self.sym_at(j, ":") {
                        j += 1;
                    }
                    if self.num_at(j).is_some() {
                        let (mode, used) = self.mode_before(i);
                        self.mark(&used);
                        let v = parse_dim_value(self.num_at(j).unwrap())?;
                        self.set_dim(is_width, Self::dim_from_mode(mode, v))?;
                        let mut used_all: Vec<usize> = (i..=j).collect();
                        if self.word_at(j + 1).map(is_px).unwrap_or(false) {
                            used_all.push(j + 1);
                        }
                        self.mark(&used_all);
                        i = *used_all.last().unwrap() + 1;
                        continue;
                    }
                }
            }
            // Single dimension: NUM [px] (wide|tall)
            if self.num_at(i).is_some() {
                let mut j = i + 1;
                let mut unit_idx: Option<usize> = None;
                if self.word_at(j).map(is_px).unwrap_or(false) {
                    unit_idx = Some(j);
                    j += 1;
                }
                match self.word_at(j) {
                    Some("wide") | Some("tall") => {
                        let is_width = self.word_at(j) == Some("wide");
                        let (mode, used) = self.mode_before(i);
                        self.mark(&used);
                        let v = parse_dim_value(self.num_at(i).unwrap())?;
                        self.set_dim(is_width, Self::dim_from_mode(mode, v))?;
                        let mut used_all = vec![i, j];
                        if let Some(u) = unit_idx {
                            used_all.push(u);
                        }
                        self.mark(&used_all);
                        i = j + 1;
                        continue;
                    }
                    _ => {}
                }
            }
            // Format words
            if let Some(w) = self.word_at(i) {
                let fmt = match w {
                    "jpeg" | "jpg" => Some(OutputFormat::Jpeg),
                    "png" => Some(OutputFormat::Png),
                    "webp" => Some(OutputFormat::Webp),
                    "bmp" => Some(OutputFormat::Bmp),
                    "gif" => Some(OutputFormat::Gif),
                    _ => None,
                };
                if let Some(f) = fmt {
                    self.set_format(f)?;
                    self.mark(&[i]);
                    i += 1;
                    continue;
                }
                if unsupported_formats.contains(&w) {
                    return Err(ParseError::UnsupportedRequirement(w.to_string()).into());
                }
            }
            i += 1;
        }
        // Leftover check: any unconsumed number/unit/format token is a silent-drop risk.
        let trigger_words = [
            "kb", "kib", "mb", "mib", "gb", "gib", "byte", "bytes", "px", "pixel", "pixels", "dpi",
            "ppi", "jpeg", "jpg", "png", "webp", "bmp", "gif", "pdf", "tiff", "tif", "avif",
            "heic", "x",
        ];
        for (idx, tok) in self.tokens.iter().enumerate() {
            if self.consumed[idx] {
                continue;
            }
            let bad = match tok.kind {
                TokKind::Number => true,
                TokKind::Word => trigger_words.contains(&tok.text.as_str()),
                TokKind::Symbol => false,
            };
            if bad {
                return Err(ParseError::UnparsedClause(tok.text.clone()).into());
            }
        }
        self.spec.validate()?;
        Ok(self.spec.clone())
    }
}

/// Parse portal requirement text into a validated `Spec` (spec §2.3).
pub fn parse(text: &str) -> Result<Spec, Error> {
    let normalized = normalize(text);
    let tokens = tokenize(&normalized);
    Scanner::new(tokens).run()
}

/// Like [`parse`], but also returns the fields understood before any error.
/// The desktop manual-settings prefill uses this (spec section 2.6 manual mode);
/// the returned spec may be invalid when the error is `Some`.
pub fn parse_partial(text: &str) -> (Spec, Option<Error>) {
    let normalized = normalize(text);
    let tokens = tokenize(&normalized);
    let mut scanner = Scanner::new(tokens);
    let result = scanner.run_inner();
    (scanner.spec.clone(), result.err())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worked_example_full() {
        let s = parse("Photograph must be JPEG, under 100KB, 200x230 pixels").unwrap();
        assert_eq!(s.format, Some(OutputFormat::Jpeg));
        assert_eq!(s.max_bytes, Some(102400));
        assert_eq!(s.width, Some(DimConstraint::Exact(200)));
        assert_eq!(s.height, Some(DimConstraint::Exact(230)));
    }

    #[test]
    fn partial_keeps_parsed_fields_on_error() {
        let (spec, err) = parse_partial("JPEG, under 100KB, blurple 42");
        assert!(err.is_some());
        assert_eq!(spec.format, Some(OutputFormat::Jpeg));
        assert_eq!(spec.max_bytes, Some(102400));
    }

    #[test]
    fn partial_matches_parse_on_success() {
        let (spec, err) = parse_partial("JPEG, under 100KB, 200x230 pixels");
        assert!(err.is_none());
        assert_eq!(spec.width, Some(DimConstraint::Exact(200)));
        assert_eq!(spec.height, Some(DimConstraint::Exact(230)));
    }

    #[test]
    fn dpi_minimum_and_exact_dims() {
        let s = parse("exactly 300x300px, minimum 600 DPI").unwrap();
        assert_eq!(s.dpi, Some(DpiConstraint::AtLeast(600)));
        assert_eq!(s.width, Some(DimConstraint::Exact(300)));
    }

    #[test]
    fn bare_dpi_is_at_least() {
        let s = parse("300 DPI").unwrap();
        assert_eq!(s.dpi, Some(DpiConstraint::AtLeast(300)));
    }

    #[test]
    fn pdf_is_unsupported() {
        let e = parse("PDF only, max 500KB").unwrap_err();
        assert_eq!(e.kind_name(), "UnsupportedRequirement");
    }

    #[test]
    fn conflicting_sizes() {
        let e = parse("under 100KB, under 200KB").unwrap_err();
        assert_eq!(e.kind_name(), "Conflicting");
    }

    #[test]
    fn leftover_number_fails_loud() {
        let e = parse("photo 200x230, size 100KB tall").unwrap_err();
        assert_eq!(e.kind_name(), "UnparsedClause");
    }

    #[test]
    fn empty_text_is_empty_spec() {
        let e = parse("please upload a photo").unwrap_err();
        assert_eq!(e.kind_name(), "EmptySpec");
    }

    #[test]
    fn never_panics_on_junk() {
        for junk in [
            "",
            "!!!",
            "x",
            "999999999999999999999999999999KB",
            "::::",
            "200x",
            "dpi dpi",
        ] {
            let _ = parse(junk);
        }
    }
}
