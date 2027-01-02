#![allow(dead_code)]

use std::io::Cursor;

use image::{DynamicImage, ImageBuffer, Rgb};

pub fn gradient_png(w: u32, h: u32) -> Vec<u8> {
    let mut buf = ImageBuffer::new(w, h);
    for (x, y, px) in buf.enumerate_pixels_mut() {
        *px = Rgb([
            ((x * 255) / w.max(1)) as u8,
            ((y * 255) / h.max(1)) as u8,
            128,
        ]);
    }
    let mut bytes = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(buf)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

pub fn gradient_jpeg(w: u32, h: u32) -> Vec<u8> {
    let mut buf = ImageBuffer::new(w, h);
    for (x, y, px) in buf.enumerate_pixels_mut() {
        *px = Rgb([
            ((x * 255) / w.max(1)) as u8,
            ((y * 255) / h.max(1)) as u8,
            128,
        ]);
    }
    let mut bytes = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(buf)
        .write_to(&mut bytes, image::ImageFormat::Jpeg)
        .unwrap();
    bytes.into_inner()
}

/// Deterministic high-frequency noise (hard to compress) via xorshift.
pub fn noise_png(w: u32, h: u32) -> Vec<u8> {
    let mut state: u32 = 0x1234_5678;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as u8
    };
    let mut buf = ImageBuffer::new(w, h);
    for px in buf.pixels_mut() {
        *px = Rgb([next(), next(), next()]);
    }
    let mut bytes = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(buf)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

pub fn decode(bytes: &[u8]) -> DynamicImage {
    image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .unwrap()
        .decode()
        .unwrap()
}

pub fn sniffed_format(bytes: &[u8]) -> Option<image::ImageFormat> {
    image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .unwrap()
        .format()
}
