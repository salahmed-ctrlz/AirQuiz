//! Text cleaning shared by answer marking, validation and join identity.

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// The form two short answers are compared in: NFKC, single spaces, phone
/// keyboard punctuation unified, and case and accents folded unless they matter.
pub fn normalise_answer(value: &str, case_sensitive: bool, accent_sensitive: bool) -> String {
    let composed: String = value.nfkc().filter(|c| !is_invisible(*c)).map(unify_typography).collect();
    let cased = if case_sensitive { composed } else { caseless::default_case_fold_str(&composed) };
    let marked = if accent_sensitive { cased } else { fold_accents(&cased) };
    // Folding can undo composition, so compose again before comparing.
    collapse_spaces(&marked).nfkc().collect()
}

pub(crate) fn is_blank(value: &str) -> bool {
    value.chars().all(|c| c.is_whitespace() || c.is_control() || is_invisible(c) || is_joiner(c))
}

/// Trims and turns every run of whitespace into one space.
pub(crate) fn collapse_spaces(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Characters that take no space: bidirectional controls, zero width space,
/// word joiner, soft hyphen and byte order mark.
pub(crate) fn is_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{061C}'
            | '\u{200B}'
            | '\u{200E}'
            | '\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{2069}'
            | '\u{FEFF}'
    )
}

/// Zero width (non-)joiners carry meaning in Persian and emoji, so they are
/// kept in names but ignored when comparing.
pub(crate) fn is_joiner(c: char) -> bool {
    matches!(c, '\u{200C}' | '\u{200D}')
}

/// Phones type curly apostrophes and Arabic keyboards type their own digits.
fn unify_typography(c: char) -> char {
    match c {
        '\u{2018}' | '\u{2019}' | '\u{02BC}' | '\u{2032}' => '\'',
        '\u{201C}' | '\u{201D}' => '"',
        '\u{2010}'..='\u{2013}' | '\u{2212}' => '-',
        '\u{0660}'..='\u{0669}' => ascii_digit(c, 0x0660),
        '\u{06F0}'..='\u{06F9}' => ascii_digit(c, 0x06F0),
        _ => c,
    }
}

fn ascii_digit(c: char, zero: u32) -> char {
    char::from_digit(u32::from(c) - zero, 10).unwrap_or(c)
}

fn fold_accents(value: &str) -> String {
    let mut folded = String::with_capacity(value.len());
    let mut base = ' ';
    for c in value.nfd() {
        if is_joiner(c) || c == '\u{0640}' {
            continue;
        }
        if is_combining_mark(c) {
            // Short i is a letter of its own, not an accented i.
            let short_i = c == '\u{0306}' && matches!(base, 'и' | 'И');
            if !short_i && is_optional_mark(c) {
                continue;
            }
            folded.push(c);
            continue;
        }
        base = c;
        match c {
            // Alef wasla has no decomposition; the other alef forms do.
            '\u{0671}' => folded.push('\u{0627}'),
            // Alef maksura and Farsi yeh are typed interchangeably with yeh.
            '\u{0649}' | '\u{06CC}' => folded.push('\u{064A}'),
            // Teh marbuta is commonly typed as heh.
            '\u{0629}' => folded.push('\u{0647}'),
            'œ' => folded.push_str("oe"),
            'æ' => folded.push_str("ae"),
            _ => folded.push(c),
        }
    }
    folded
}

/// Accents, Arabic harakat and Hebrew points. Vowel signs of scripts such as
/// Devanagari, Thai or kana voicing marks change the word and are kept.
fn is_optional_mark(c: char) -> bool {
    matches!(
        c,
        '\u{0300}'..='\u{036F}'
            | '\u{0591}'..='\u{05C7}'
            | '\u{0610}'..='\u{061A}'
            | '\u{064B}'..='\u{065F}'
            | '\u{0670}'
            | '\u{06D6}'..='\u{06ED}'
            | '\u{08D3}'..='\u{08FF}'
            | '\u{1AB0}'..='\u{1AFF}'
            | '\u{1DC0}'..='\u{1DFF}'
            | '\u{20D0}'..='\u{20FF}'
            | '\u{FE20}'..='\u{FE2F}'
    )
}
