//! High-quality page downscaling with Lanczos3 (desktop only; skipped on Linux).
//! Never upscales — pages at or under the target long edge are left untouched.

/// Match the frontend enhance target so huge scans are shrunk before JS work.
const TARGET_LONG_EDGE: u32 = 2200;
const JPEG_QUALITY: u8 = 92;

/// On Linux, return bytes unchanged (WebKitGTK path stays light).
#[cfg(target_os = "linux")]
pub fn maybe_downscale_page(bytes: Vec<u8>) -> Vec<u8> {
    bytes
}

/// On macOS / Windows (and other non-Linux targets), downscale oversized pages with Lanczos3.
#[cfg(not(target_os = "linux"))]
pub fn maybe_downscale_page(bytes: Vec<u8>) -> Vec<u8> {
    match downscale_if_needed(&bytes) {
        Ok(Some(out)) => out,
        Ok(None) | Err(_) => bytes,
    }
}

#[cfg(not(target_os = "linux"))]
fn downscale_if_needed(bytes: &[u8]) -> Result<Option<Vec<u8>>, String> {
    use image::codecs::jpeg::JpegEncoder;
    use image::imageops::FilterType;
    use image::{ExtendedColorType, ImageReader};
    use std::io::Cursor;

    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let img = reader.decode().map_err(|e| e.to_string())?;
    let w = img.width();
    let h = img.height();
    let long = w.max(h);
    if long <= TARGET_LONG_EDGE {
        return Ok(None);
    }

    let scale = f64::from(TARGET_LONG_EDGE) / f64::from(long);
    let nw = ((f64::from(w) * scale).round() as u32).max(1);
    let nh = ((f64::from(h) * scale).round() as u32).max(1);
    let resized = img.resize(nw, nh, FilterType::Lanczos3);
    let rgb = resized.to_rgb8();

    let mut out = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY);
    encoder
        .encode(
            rgb.as_raw(),
            rgb.width(),
            rgb.height(),
            ExtendedColorType::Rgb8,
        )
        .map_err(|e| e.to_string())?;
    Ok(Some(out))
}

#[cfg(all(test, not(target_os = "linux")))]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgb, RgbImage};

    fn encode_test_jpeg(w: u32, h: u32) -> Vec<u8> {
        let img: RgbImage = ImageBuffer::from_fn(w, h, |x, y| {
            Rgb([
                (x % 256) as u8,
                (y % 256) as u8,
                ((x + y) % 256) as u8,
            ])
        });
        let mut bytes = Vec::new();
        let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 90);
        encoder
            .encode(
                img.as_raw(),
                w,
                h,
                image::ExtendedColorType::Rgb8,
            )
            .expect("encode");
        bytes
    }

    #[test]
    fn leaves_small_pages_alone() {
        let input = encode_test_jpeg(800, 1200);
        let out = maybe_downscale_page(input.clone());
        assert_eq!(out, input);
    }

    #[test]
    fn downscales_oversized_pages() {
        let input = encode_test_jpeg(3000, 4500);
        let out = maybe_downscale_page(input);
        let img = image::load_from_memory(&out).expect("decode");
        let w = img.width();
        let h = img.height();
        assert!(w.max(h) <= TARGET_LONG_EDGE);
        assert!(w.max(h) >= TARGET_LONG_EDGE.saturating_sub(2));
    }
}
