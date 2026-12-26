use crate::{unicode_block::UnicodeBlock, unicode_blocks::*};

const CJK_BLOCKS: [UnicodeBlock; 45] = [
    CJK_UNIFIED_IDEOGRAPHS,
    CJK_UNIFIED_IDEOGRAPHS_EXTENSION_A,
    CJK_UNIFIED_IDEOGRAPHS_EXTENSION_B,
    CJK_UNIFIED_IDEOGRAPHS_EXTENSION_C,
    CJK_UNIFIED_IDEOGRAPHS_EXTENSION_D,
    CJK_UNIFIED_IDEOGRAPHS_EXTENSION_E,
    CJK_UNIFIED_IDEOGRAPHS_EXTENSION_F,
    CJK_UNIFIED_IDEOGRAPHS_EXTENSION_G,
    CJK_UNIFIED_IDEOGRAPHS_EXTENSION_H,
    CJK_UNIFIED_IDEOGRAPHS_EXTENSION_I,
    CJK_UNIFIED_IDEOGRAPHS_EXTENSION_J,
    CJK_COMPATIBILITY,
    CJK_COMPATIBILITY_FORMS,
    CJK_COMPATIBILITY_IDEOGRAPHS,
    CJK_COMPATIBILITY_IDEOGRAPHS_SUPPLEMENT,
    CJK_RADICALS_SUPPLEMENT, // supplements the Kangxi radicals
    CJK_STROKES,
    CJK_SYMBOLS_AND_PUNCTUATION,
    IDEOGRAPHIC_SYMBOLS_AND_PUNCTUATION,
    YIJING_HEXAGRAM_SYMBOLS,
    HIRAGANA,
    KATAKANA,
    KATAKANA_PHONETIC_EXTENSIONS,
    KANA_EXTENDED_A,
    KANA_EXTENDED_B,
    KANA_SUPPLEMENT,
    SMALL_KANA_EXTENSION,
    KANBUN,
    BOPOMOFO,
    BOPOMOFO_EXTENDED,
    HANGUL_JAMO,
    HANGUL_COMPATIBILITY_JAMO,
    HANGUL_JAMO_EXTENDED_A,
    HANGUL_JAMO_EXTENDED_B,
    HANGUL_SYLLABLES,
    HALFWIDTH_AND_FULLWIDTH_FORMS, // ！, ，, ６, ＠, Ｚ, ﾔ
    VERTICAL_FORMS,
    SMALL_FORM_VARIANTS,
    ENCLOSED_CJK_LETTERS_AND_MONTHS, // ㈠, ㋀
    ENCLOSED_IDEOGRAPHIC_SUPPLEMENT, // 🈲, 🈧
    KANGXI_RADICALS,
    IDEOGRAPHIC_DESCRIPTION_CHARACTERS, // ⿰, ⿸
    SEAL,
    TAI_XUAN_JING_SYMBOLS,
    NUSHU,
    // COUNTING_ROD_NUMERALS is not included because it also has Western tally marks (U+1D377, U+1D378).
];

/// The code point ranges (`start`, `end`) of `CJK_BLOCKS` in ascending order. Adjacent blocks are merged.
///
/// Only the first `CJK_RANGES.1` items are used.
const CJK_RANGES: ([(u32, u32); CJK_BLOCKS.len()], usize) = {
    let mut ranges = [(0, 0); CJK_BLOCKS.len()];
    let mut len = 0;
    let mut next_start = 0;

    loop {
        // Find the first block that starts at `next_start` or later.
        let mut start = u32::MAX;
        let mut end = 0;
        let mut i = 0;

        while i < CJK_BLOCKS.len() {
            if CJK_BLOCKS[i].start >= next_start && CJK_BLOCKS[i].start < start {
                start = CJK_BLOCKS[i].start;
                end = CJK_BLOCKS[i].end;
            }

            i += 1;
        }

        if start == u32::MAX {
            break;
        }

        if len > 0 && start == next_start {
            ranges[len - 1].1 = end;
        } else {
            ranges[len] = (start, end);
            len += 1;
        }

        next_start = end + 1;
    }

    (ranges, len)
};

/// Returns whether the character belongs to a block in the CJK set.
///
/// See [CJK blocks](crate#cjk-blocks) for the scope of this set.
#[inline]
pub const fn is_cjk(c: char) -> bool {
    let u = c as u32;

    // Characters below every CJK block, such as ASCII, can skip the scan.
    if u < CJK_RANGES.0[0].0 {
        return false;
    }

    let mut i = 0;

    // The ranges are sorted, so the first one that does not end before the character decides.
    while i < CJK_RANGES.1 {
        let (start, end) = CJK_RANGES.0[i];

        if u <= end {
            return u >= start;
        }

        i += 1;
    }

    false
}

/// Returns whether the Unicode block is in the CJK set.
///
/// See [CJK blocks](crate#cjk-blocks) for the scope of this set.
#[inline]
pub const fn is_cjk_block(unicode_block: UnicodeBlock) -> bool {
    let mut i = 0;

    while i < CJK_BLOCKS.len() {
        // `==` on `UnicodeBlock` is not const, so compare `start` the same way `UnicodeBlock::eq` does.
        if CJK_BLOCKS[i].start == unicode_block.start {
            return true;
        }

        i += 1;
    }

    false
}
