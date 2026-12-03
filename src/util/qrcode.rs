//! QR code generation for client subscription links.

use anyhow::{Context, Result};

/// Generate a QR code PNG from the given text content.
///
/// # Arguments
/// * `content` - The text to encode (e.g., subscription URL)
/// * `scale` - Size of each QR module in pixels (default: 8)
///
/// # Returns
/// PNG-encoded bytes of the QR code image.
pub fn generate_qr(content: &str, scale: u8) -> Result<Vec<u8>> {
    let code = qrcode::QrCode::new(content.as_bytes())
        .context("Failed to create QR code")?;

    let image = code.render()
        .min_dimensions(scale.into(), scale.into())
        .dark_color(qrcode::render::svg::Color("#000000"))
        .light_color(qrcode::render::svg::Color("#ffffff"))
        .build();

    // Render as PNG bytes
    let img = image::load_from_memory(image.as_bytes())
        .context("Failed to load QR image")?;

    let mut buf = std::io::Cursor::new(Vec::new());
    img.write_to(&mut buf, image::ImageFormat::Png)
        .context("Failed to encode QR as PNG")?;

    Ok(buf.into_inner())
}
