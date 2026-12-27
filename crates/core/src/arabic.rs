//! What is written in different ways in Arabic and meant to be the same.

/// The digits of an Arabic or Persian keyboard, with their signs, as the ones everything here reads.
pub fn digits(s: &str) -> String {
    let one = |c: char| match c {
        '\u{660}'..='\u{669}' => char::from(b'0' + (c as u32 - 0x660) as u8),
        '\u{6f0}'..='\u{6f9}' => char::from(b'0' + (c as u32 - 0x6f0) as u8),
        '٫' => '.',
        '٬' | '،' => ',',
        '؛' => ';',
        c => c,
    };
    s.chars().map(one).collect()
}
/// The signs for short vowels, and the line that only makes a word longer. Few people type them.
pub fn mark(c: char) -> bool {
    matches!(c, '\u{64b}'..='\u{652}' | '\u{670}' | '\u{640}')
}
/// `أ`, `إ` and `آ` are typed as `ا`, `ة` as `ه`, `ى` as `ي`.
pub fn letter(c: char) -> char {
    match c {
        'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
        'ة' => 'ه',
        'ى' | 'ئ' => 'ي',
        'ؤ' => 'و',
        c => c,
    }
}
/// For comparing words. Everything that is not Arabic stays as it is.
pub fn plain(s: &str) -> String {
    digits(s).chars().filter(|c| !mark(*c)).map(letter).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_word_in_many_ways() {
        assert_eq!(plain("غداءٌ الساعة ١٢٫٣٠، ۴"), "غداء الساعه 12.30, 4");
        assert_eq!(["إعدادات", "أعدادات", "اعـدادات"].map(plain), ["اعدادات"; 3].map(String::from));
        assert_eq!(plain("Źródło 5"), "Źródło 5");
    }
}
