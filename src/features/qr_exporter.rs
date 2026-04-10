use fast_qr::qr::QRBuilder;
use fast_qr::convert::svg::SvgBuilder;
use anyhow::Result;

pub fn generate_qr_svg(uri: &str) -> Result<String> {
    let qr = QRBuilder::new(uri.to_string())
        .build()
        .map_err(|e| anyhow::anyhow!("Failed to build QR code: {:?}", e))?;
    
    let svg = SvgBuilder::default()
        .to_str(&qr);
    
    Ok(svg)
}
