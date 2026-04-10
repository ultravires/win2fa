use crate::platform::capture::capture_screen;
use rxing::{BinaryBitmap, MultiFormatReader, BarcodeFormat, DecodeHintType, DecodeHintValue, Reader};
use anyhow::{Context, Result};
use std::collections::{HashMap, HashSet};

pub fn scan_qr_from_screen() -> Result<String> {
    let img = capture_screen().context("Failed to capture screen")?;
    let (width, height) = img.dimensions();
    
    // Pack RGBA to ARGB u32 for rxing
    let pixels: Vec<u32> = img.pixels().map(|p| {
        let [r, g, b, _] = p.0;
        // Pack as 0xFFRRGGBB
        0xFF000000 | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
    }).collect();

    let source = rxing::RGBLuminanceSource::new_with_width_height_pixels(
        width as usize, height as usize, &pixels
    );
    
    let binarizer = rxing::common::HybridBinarizer::new(source);
    let mut bitmap = BinaryBitmap::new(binarizer);
    
    let mut reader = MultiFormatReader::default();
    let mut hints = HashMap::new();
    
    let mut formats = HashSet::new();
    formats.insert(BarcodeFormat::QR_CODE);
    
    hints.insert(
        DecodeHintType::POSSIBLE_FORMATS, 
        DecodeHintValue::PossibleFormats(formats)
    );
    
    let result = reader.decode_with_hints(&mut bitmap, &hints)
        .context("No QR code found on screen")?;
    
    Ok(result.getText().to_string())
}
