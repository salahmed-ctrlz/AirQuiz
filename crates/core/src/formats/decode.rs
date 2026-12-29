//! Turns file bytes into text. Teachers save files from tools that still write
//! UTF-16 or the old Windows code pages for French and Arabic.

use encoding_rs::{Encoding, UTF_8, UTF_16BE, UTF_16LE, WINDOWS_1252, WINDOWS_1256};

/// `None` when the bytes are not text at all.
pub(super) fn decode(bytes: &[u8]) -> Option<String> {
    let (encoding, body) = sniff(bytes);
    let (text, _) = encoding.decode_without_bom_handling(body);
    let binary = text.chars().any(|c| matches!(c, '\0'..='\u{8}' | '\u{e}'..='\u{1a}'));
    (!binary).then(|| text.into_owned())
}

fn sniff(bytes: &[u8]) -> (&'static Encoding, &[u8]) {
    if let Some((encoding, bom_length)) = Encoding::for_bom(bytes) {
        return (encoding, &bytes[bom_length..]);
    }
    // UTF-16 without a mark: mostly-Latin text has a zero in every other byte.
    let sample = &bytes[..bytes.len().min(512) & !1];
    let zeros = |offset| sample.iter().skip(offset).step_by(2).filter(|&&b| b == 0).count();
    let half = sample.len() / 4;
    if half > 0 && zeros(1) > half {
        return (UTF_16LE, bytes);
    }
    if half > 0 && zeros(0) > half {
        return (UTF_16BE, bytes);
    }
    if std::str::from_utf8(bytes).is_ok() {
        return (UTF_8, bytes);
    }
    (if looks_arabic(bytes) { WINDOWS_1256 } else { WINDOWS_1252 }, bytes)
}

/// Arabic words are runs of high bytes; accented French letters mostly stand
/// alone between ASCII letters.
fn looks_arabic(bytes: &[u8]) -> bool {
    let high = |b: u8| b >= 0xC0;
    let total = bytes.iter().filter(|&&b| high(b)).count();
    let paired = bytes.windows(2).filter(|w| high(w[0]) && high(w[1])).count();
    total >= 3 && paired * 2 > total
}
