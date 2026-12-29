//! Recognises images by content without decoding them, so uploads stay cheap.

/// Larger than any sensible picture, and enough to exhaust a phone's memory.
const MAX_SIDE: u32 = 12_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Probe {
    pub extension: &'static str,
    pub mime: &'static str,
    pub width: u32,
    pub height: u32,
}

/// PNG, JPEG, WebP (VP8, VP8L, VP8X) or GIF. `None` for anything else.
pub fn probe(bytes: &[u8]) -> Option<Probe> {
    let (extension, mime, (width, height)) = match bytes {
        [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1A, b'\n', ..] => ("png", "image/png", png(bytes)?),
        [0xFF, 0xD8, ..] => ("jpg", "image/jpeg", jpeg(bytes)?),
        [b'G', b'I', b'F', b'8', b'7' | b'9', b'a', ..] => ("gif", "image/gif", gif(bytes)?),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => {
            ("webp", "image/webp", webp(bytes)?)
        }
        _ => return None,
    };
    let sensible = 1..=MAX_SIDE;
    (sensible.contains(&width) && sensible.contains(&height)).then_some(Probe {
        extension,
        mime,
        width,
        height,
    })
}

fn field<const N: usize>(bytes: &[u8], at: usize) -> Option<[u8; N]> {
    bytes.get(at..at.checked_add(N)?)?.try_into().ok()
}

fn be16(bytes: &[u8], at: usize) -> Option<u32> {
    field(bytes, at).map(|b| u16::from_be_bytes(b).into())
}

fn le16(bytes: &[u8], at: usize) -> Option<u32> {
    field(bytes, at).map(|b| u16::from_le_bytes(b).into())
}

fn le24(bytes: &[u8], at: usize) -> Option<u32> {
    let [a, b, c] = field(bytes, at)?;
    Some(u32::from_le_bytes([a, b, c, 0]))
}

/// The header chunk comes first and is always 13 bytes, followed by its CRC.
fn png(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 33 || field(bytes, 8)? != *b"\0\0\0\x0DIHDR" {
        return None;
    }
    Some((u32::from_be_bytes(field(bytes, 16)?), u32::from_be_bytes(field(bytes, 20)?)))
}

fn gif(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 13 {
        return None;
    }
    Some((le16(bytes, 6)?, le16(bytes, 8)?))
}

/// Walks the segments up to the frame header. Every step moves forwards.
fn jpeg(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut at = 2;
    loop {
        if *bytes.get(at)? != 0xFF {
            return None;
        }
        while *bytes.get(at)? == 0xFF {
            at += 1;
        }
        let marker = bytes[at];
        at += 1;
        match marker {
            // Markers without a length.
            0x01 | 0xD0..=0xD7 => continue,
            // A second start, the end, or pixel data before any frame header.
            0x00 | 0xD8..=0xDA => return None,
            _ => {}
        }
        let length = be16(bytes, at)? as usize;
        let segment = bytes.get(at..at.checked_add(length)?)?;
        // C0 to CF are frame headers, except the table and reserved markers.
        if matches!(marker, 0xC0..=0xCF) && !matches!(marker, 0xC4 | 0xC8 | 0xCC) {
            return Some((be16(segment, 5)?, be16(segment, 3)?));
        }
        if length < 2 {
            return None;
        }
        at += length;
    }
}

fn webp(bytes: &[u8]) -> Option<(u32, u32)> {
    let declared = u32::from_le_bytes(field(bytes, 4)?) as usize;
    if declared > bytes.len() - 8 {
        return None;
    }
    let length = u32::from_le_bytes(field(bytes, 16)?) as usize;
    let chunk = bytes.get(20..20_usize.checked_add(length)?)?;
    match &field(bytes, 12)? {
        b"VP8 " => {
            // A key frame tag and start code, then two 14 bit sizes.
            if chunk.first()? & 1 != 0 || field(chunk, 3)? != [0x9D, 0x01, 0x2A] {
                return None;
            }
            Some((le16(chunk, 6)? & 0x3FFF, le16(chunk, 8)? & 0x3FFF))
        }
        b"VP8L" => {
            if *chunk.first()? != 0x2F {
                return None;
            }
            let bits = u32::from_le_bytes(field(chunk, 1)?);
            // The top three bits are the version, which must be zero.
            (bits >> 29 == 0).then_some(((bits & 0x3FFF) + 1, ((bits >> 14) & 0x3FFF) + 1))
        }
        b"VP8X" if length >= 10 => Some((le24(chunk, 4)? + 1, le24(chunk, 7)? + 1)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn png_of(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\x0DIHDR".to_vec();
        bytes.extend(width.to_be_bytes());
        bytes.extend(height.to_be_bytes());
        bytes.extend([8, 6, 0, 0, 0, 0, 0, 0, 0]);
        bytes
    }

    fn gif_of(width: u16, height: u16) -> Vec<u8> {
        let mut bytes = b"GIF89a".to_vec();
        bytes.extend(width.to_le_bytes());
        bytes.extend(height.to_le_bytes());
        bytes.extend([0, 0, 0]);
        bytes
    }

    /// An EXIF-like segment, some fill bytes, then a progressive frame header.
    fn jpeg_of(width: u16, height: u16) -> Vec<u8> {
        let mut bytes = vec![0xFF, 0xD8, 0xFF, 0xE1, 0, 6, 1, 2, 3, 4, 0xFF, 0xFF, 0xC2, 0, 11, 8];
        bytes.extend(height.to_be_bytes());
        bytes.extend(width.to_be_bytes());
        bytes.extend([1, 1, 0x11, 0]);
        bytes
    }

    fn webp_of(fourcc: &[u8; 4], chunk: &[u8]) -> Vec<u8> {
        let mut bytes = b"RIFF".to_vec();
        bytes.extend((chunk.len() as u32 + 12).to_le_bytes());
        bytes.extend(b"WEBP");
        bytes.extend(fourcc);
        bytes.extend((chunk.len() as u32).to_le_bytes());
        bytes.extend(chunk);
        bytes
    }

    /// One of each supported format, all 640 by 480.
    fn samples() -> [(&'static str, Vec<u8>); 6] {
        let mut lossy = vec![0x10, 0, 0, 0x9D, 0x01, 0x2A];
        lossy.extend(640u16.to_le_bytes());
        lossy.extend(480u16.to_le_bytes());
        let mut lossless = vec![0x2F];
        lossless.extend((639u32 | (479 << 14)).to_le_bytes());
        let extended = [0, 0, 0, 0, 0x7F, 0x02, 0, 0xDF, 0x01, 0];
        [
            ("png", png_of(640, 480)),
            ("gif", gif_of(640, 480)),
            ("jpg", jpeg_of(640, 480)),
            ("webp", webp_of(b"VP8 ", &lossy)),
            ("webp", webp_of(b"VP8L", &lossless)),
            ("webp", webp_of(b"VP8X", &extended)),
        ]
    }

    #[test]
    fn reads_the_size_of_every_format() {
        for (extension, bytes) in samples() {
            let found = probe(&bytes).unwrap_or_else(|| panic!("{extension}"));
            assert_eq!((found.extension, found.width, found.height), (extension, 640, 480));
            assert!(found.mime.starts_with("image/"));
        }
    }

    #[test]
    fn truncated_headers_are_rejected() {
        for (extension, bytes) in samples() {
            // The JPEG sample ends with component data the probe does not need.
            let needed = if extension == "jpg" { bytes.len() - 4 } else { bytes.len() };
            for length in 0..needed {
                assert_eq!(probe(&bytes[..length]), None, "{extension} cut to {length}");
            }
        }
    }

    #[test]
    fn sizes_must_be_sensible() {
        assert_eq!(probe(&png_of(0, 10)), None);
        assert_eq!(probe(&png_of(10, 12_001)), None);
        assert_eq!(probe(&png_of(u32::MAX, u32::MAX)), None);
        assert!(probe(&png_of(12_000, 1)).is_some());
        assert_eq!(probe(&gif_of(0, 0)), None);
        assert_eq!(probe(&jpeg_of(640, 0)), None);
    }

    #[test]
    fn lying_or_unsupported_files_are_rejected() {
        for bytes in [
            &b""[..],
            b"<svg xmlns='http://www.w3.org/2000/svg' width='1' height='1'/>",
            b"<?xml version='1.0'?><svg/>",
            b"BM\0\0\0\0",
            // Pixel data before a frame header.
            &[0xFF, 0xD8, 0xFF, 0xDA, 0, 4, 0, 0],
            // A segment longer than the file, and one too short to be a segment.
            &[0xFF, 0xD8, 0xFF, 0xE0, 0xFF, 0xFF, 0],
            &[0xFF, 0xD8, 0xFF, 0xE0, 0, 0, 0xFF, 0xC0],
            &[0xFF, 0xD8, 0xFF, 0xFF, 0xFF],
        ] {
            assert_eq!(probe(bytes), None, "{bytes:?}");
        }
        let mut long_chunk = webp_of(b"VP8X", &[0; 10]);
        long_chunk[16] = 200;
        assert_eq!(probe(&long_chunk), None);
        let mut inter_frame = samples()[3].1.clone();
        inter_frame[20] |= 1;
        assert_eq!(probe(&inter_frame), None);
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(2000))]

        #[test]
        fn random_bytes_never_panic(
            magic in prop::sample::select(vec![
                &b""[..],
                b"\x89PNG\r\n\x1a\n",
                b"\xFF\xD8",
                b"\xFF\xD8\xFF",
                b"GIF89a",
                b"RIFF\x08\0\0\0WEBPVP8X",
                b"RIFF\x08\0\0\0WEBPVP8 ",
                b"RIFF\x08\0\0\0WEBPVP8L",
            ]),
            tail in prop::collection::vec(any::<u8>(), 0..80),
        ) {
            probe(&[magic, &tail].concat());
        }

        #[test]
        fn a_damaged_image_never_panics(
            sample in 0usize..6,
            damage in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..6),
        ) {
            let mut bytes = samples()[sample].1.clone();
            for (at, byte) in damage {
                let at = at.index(bytes.len());
                bytes[at] = byte;
            }
            if let Some(found) = probe(&bytes) {
                prop_assert!(found.width <= MAX_SIDE && found.height <= MAX_SIDE);
            }
        }
    }
}
