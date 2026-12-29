//! QR codes as small, sharp SVG.

use std::fmt::Write;

use qrcodegen::{QrCode, QrCodeEcc};

/// Blank modules around the code, as the standard requires for scanning.
const QUIET: i32 = 4;

/// SVG QR code, black on white with a quiet zone. `None` if the text is too long.
pub fn qr_svg(text: &str) -> Option<String> {
    let code = QrCode::encode_text(text, QrCodeEcc::Medium).ok()?;
    let side = code.size() + 2 * QUIET;
    let mut path = String::new();
    for y in 0..code.size() {
        let mut x = 0;
        while x < code.size() {
            if !code.get_module(x, y) {
                x += 1;
                continue;
            }
            let start = x;
            while x < code.size() && code.get_module(x, y) {
                x += 1;
            }
            let run = x - start;
            // Writing to a String cannot fail.
            let _ = write!(path, "M{} {}h{run}v1h-{run}z", start + QUIET, y + QUIET);
        }
    }
    Some(format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {side} {side}" shape-rendering="crispEdges"><path fill="#fff" d="M0 0h{side}v{side}H0z"/><path fill="#000" d="{path}"/></svg>"##
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_join_link_is_small_and_has_a_quiet_zone() {
        let svg = qr_svg("http://192.168.137.1/?code=123456").expect("encodes");
        assert!(svg.len() < 6000, "{} bytes", svg.len());
        // Version 3 is 29 modules, plus four blank on each side.
        assert!(svg.contains(r#"viewBox="0 0 37 37""#), "{svg}");
        // The top-left finder pattern starts right after the quiet zone.
        assert!(svg.contains(r#"d="M4 4h7v1h-7z"#));
    }

    #[test]
    fn text_is_encoded_not_embedded() {
        let svg = qr_svg("<script>alert(1)</script>").expect("encodes");
        assert!(!svg.contains("script"));
    }

    #[test]
    fn text_beyond_qr_capacity_is_refused() {
        assert!(qr_svg(&"x".repeat(4000)).is_none());
    }
}
