//! Recognises images by content without decoding them, so uploads stay cheap.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Probe {
    pub extension: &'static str,
    pub mime: &'static str,
    pub width: u32,
    pub height: u32,
}

/// PNG, JPEG, WebP (VP8, VP8L, VP8X) or GIF. `None` for anything else.
pub fn probe(_bytes: &[u8]) -> Option<Probe> {
    todo!()
}
