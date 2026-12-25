#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnicodeRange {
    pub first: u32,
    pub last: u32,
}

#[derive(Debug)]
pub struct ScriptClass {
    pub ranges: &'static [UnicodeRange],
    pub nonbase_ranges: &'static [UnicodeRange],
    pub top_to_bottom_hinting: bool,
    pub standard_characters: &'static str,
}

pub static ADLM: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x1E900, last: 0x1E95F }],
    nonbase_ranges: &[UnicodeRange { first: 0x1D944, last: 0x1E94A }],
    top_to_bottom_hinting: false,
    standard_characters: "\u{1E90C} \u{1E92E}",
};

pub static ARAB: ScriptClass = ScriptClass {
    ranges: &[
        UnicodeRange { first: 0x0600, last: 0x06FF },
        UnicodeRange { first: 0x0750, last: 0x07FF },
        UnicodeRange { first: 0x08A0, last: 0x08FF },
        UnicodeRange { first: 0xFB50, last: 0xFDFF },
        UnicodeRange { first: 0xFE70, last: 0xFEFF },
        UnicodeRange { first: 0x1EE00, last: 0x1EEFF },
    ],
    nonbase_ranges: &[
        UnicodeRange { first: 0x0600, last: 0x0605 },
        UnicodeRange { first: 0x0610, last: 0x061A },
        UnicodeRange { first: 0x064B, last: 0x065F },
        UnicodeRange { first: 0x0670, last: 0x0670 },
        UnicodeRange { first: 0x06D6, last: 0x06DC },
        UnicodeRange { first: 0x06DF, last: 0x06E4 },
        UnicodeRange { first: 0x06E7, last: 0x06E8 },
        UnicodeRange { first: 0x06EA, last: 0x06ED },
        UnicodeRange { first: 0x08D4, last: 0x08E1 },
        UnicodeRange { first: 0x08D3, last: 0x08FF },
        UnicodeRange { first: 0xFBB2, last: 0xFBC1 },
        UnicodeRange { first: 0xFE70, last: 0xFE70 },
        UnicodeRange { first: 0xFE72, last: 0xFE72 },
        UnicodeRange { first: 0xFE74, last: 0xFE74 },
        UnicodeRange { first: 0xFE76, last: 0xFE76 },
        UnicodeRange { first: 0xFE78, last: 0xFE78 },
        UnicodeRange { first: 0xFE7A, last: 0xFE7A },
        UnicodeRange { first: 0xFE7C, last: 0xFE7C },
        UnicodeRange { first: 0xFE7E, last: 0xFE7E },
    ],
    top_to_bottom_hinting: false,
    standard_characters: "\u{644} \u{62D} \u{640}",
};

pub static ARMN: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x0530, last: 0x058F }, UnicodeRange { first: 0xFB13, last: 0xFB17 }],
    nonbase_ranges: &[UnicodeRange { first: 0x0559, last: 0x055F }],
    top_to_bottom_hinting: false,
    standard_characters: "\u{57D} \u{54D}",
};

pub static AVST: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x10B00, last: 0x10B3F }],
    nonbase_ranges: &[UnicodeRange { first: 0x10B39, last: 0x10B3F }],
    top_to_bottom_hinting: false,
    standard_characters: "\u{10B1A}",
};

pub static BAMU: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0xA6A0, last: 0xA6FF }],
    nonbase_ranges: &[UnicodeRange { first: 0xA6F0, last: 0xA6F1 }],
    top_to_bottom_hinting: false,
    standard_characters: "\u{A6C1} \u{A6EF}",
};

pub static BENG: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x0980, last: 0x09FF }],
    nonbase_ranges: &[
        UnicodeRange { first: 0x0981, last: 0x0981 },
        UnicodeRange { first: 0x09BC, last: 0x09BC },
        UnicodeRange { first: 0x09C1, last: 0x09C4 },
        UnicodeRange { first: 0x09CD, last: 0x09CD },
        UnicodeRange { first: 0x09E2, last: 0x09E3 },
        UnicodeRange { first: 0x09FE, last: 0x09FE },
    ],
    top_to_bottom_hinting: true,
    standard_characters: "\u{9E6} \u{9EA}",
};

pub static BUHD: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x1740, last: 0x175F }],
    nonbase_ranges: &[UnicodeRange { first: 0x1752, last: 0x1753 }],
    top_to_bottom_hinting: false,
    standard_characters: "\u{174B} \u{174F}",
};

pub static CAKM: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x11100, last: 0x1114F }],
    nonbase_ranges: &[
        UnicodeRange { first: 0x11100, last: 0x11102 },
        UnicodeRange { first: 0x11127, last: 0x11134 },
        UnicodeRange { first: 0x11146, last: 0x11146 },
    ],
    top_to_bottom_hinting: false,
    standard_characters: "\u{11124} \u{11109} \u{1111B}",
};

pub static CANS: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x1400, last: 0x167F }, UnicodeRange { first: 0x18B0, last: 0x18FF }],
    nonbase_ranges: &[],
    top_to_bottom_hinting: false,
    standard_characters: "\u{144C} \u{14DA}",
};

pub static CARI: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x102A0, last: 0x102DF }],
    nonbase_ranges: &[],
    top_to_bottom_hinting: false,
    standard_characters: "\u{102AB} \u{102C9}",
};

pub static CHER: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x13A0, last: 0x13FF }, UnicodeRange { first: 0xAB70, last: 0xABBF }],
    nonbase_ranges: &[],
    top_to_bottom_hinting: false,
    standard_characters: "\u{13A4} \u{13C5} \u{AB95}",
};

pub static COPT: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x2C80, last: 0x2CFF }],
    nonbase_ranges: &[UnicodeRange { first: 0x2CEF, last: 0x2CF1 }],
    top_to_bottom_hinting: false,
    standard_characters: "\u{2C9E} \u{2C9F}",
};

pub static CPRT: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x10800, last: 0x1083F }],
    nonbase_ranges: &[],
    top_to_bottom_hinting: false,
    standard_characters: "\u{10805} \u{10823}",
};

pub static CYRL: ScriptClass = ScriptClass {
    ranges: &[
        UnicodeRange { first: 0x0400, last: 0x04FF },
        UnicodeRange { first: 0x0500, last: 0x052F },
        UnicodeRange { first: 0x2DE0, last: 0x2DFF },
        UnicodeRange { first: 0xA640, last: 0xA69F },
        UnicodeRange { first: 0x1C80, last: 0x1C8F },
    ],
    nonbase_ranges: &[
        UnicodeRange { first: 0x0483, last: 0x0489 },
        UnicodeRange { first: 0x2DE0, last: 0x2DFF },
        UnicodeRange { first: 0xA66F, last: 0xA67F },
        UnicodeRange { first: 0xA69E, last: 0xA69F },
    ],
    top_to_bottom_hinting: false,
    standard_characters: "\u{43E} \u{41E}",
};

pub static DEVA: ScriptClass = ScriptClass {
    ranges: &[
        UnicodeRange { first: 0x0900, last: 0x093B },
        UnicodeRange { first: 0x093D, last: 0x0950 },
        UnicodeRange { first: 0x0953, last: 0x0963 },
        UnicodeRange { first: 0x0966, last: 0x097F },
        UnicodeRange { first: 0x20B9, last: 0x20B9 },
        UnicodeRange { first: 0xA8E0, last: 0xA8FF },
    ],
    nonbase_ranges: &[
        UnicodeRange { first: 0x0900, last: 0x0902 },
        UnicodeRange { first: 0x093A, last: 0x093A },
        UnicodeRange { first: 0x0941, last: 0x0948 },
        UnicodeRange { first: 0x094D, last: 0x094D },
        UnicodeRange { first: 0x0953, last: 0x0957 },
        UnicodeRange { first: 0x0962, last: 0x0963 },
        UnicodeRange { first: 0xA8E0, last: 0xA8F1 },
        UnicodeRange { first: 0xA8FF, last: 0xA8FF },
    ],
    top_to_bottom_hinting: true,
    standard_characters: "\u{920} \u{935} \u{91F}",
};

pub static DSRT: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x10400, last: 0x1044F }],
    nonbase_ranges: &[],
    top_to_bottom_hinting: false,
    standard_characters: "\u{10404} \u{1042C}",
};

pub static ETHI: ScriptClass = ScriptClass {
    ranges: &[
        UnicodeRange { first: 0x1200, last: 0x137F },
        UnicodeRange { first: 0x1380, last: 0x139F },
        UnicodeRange { first: 0x2D80, last: 0x2DDF },
        UnicodeRange { first: 0xAB00, last: 0xAB2F },
    ],
    nonbase_ranges: &[UnicodeRange { first: 0x135D, last: 0x135F }],
    top_to_bottom_hinting: false,
    standard_characters: "\u{12D0}",
};

pub static GEOR: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x10D0, last: 0x10FF }, UnicodeRange { first: 0x1C90, last: 0x1CBF }],
    nonbase_ranges: &[],
    top_to_bottom_hinting: false,
    standard_characters: "\u{10D8} \u{10D4} \u{10D0} \u{1CBF}",
};

pub static GEOK: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x10A0, last: 0x10CD }, UnicodeRange { first: 0x2D00, last: 0x2D2D }],
    nonbase_ranges: &[],
    top_to_bottom_hinting: false,
    standard_characters: "\u{10B6} \u{10B1} \u{2D19}",
};

pub static GLAG: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x2C00, last: 0x2C5F }, UnicodeRange { first: 0x1E000, last: 0x1E02F }],
    nonbase_ranges: &[UnicodeRange { first: 0x1E000, last: 0x1E02F }],
    top_to_bottom_hinting: false,
    standard_characters: "\u{2C15} \u{2C45}",
};

pub static GOTH: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x10330, last: 0x1034F }],
    nonbase_ranges: &[],
    top_to_bottom_hinting: true,
    standard_characters: "\u{10334} \u{1033E} \u{10343}",
};

pub static GREK: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x0370, last: 0x03FF }, UnicodeRange { first: 0x1F00, last: 0x1FFF }],
    nonbase_ranges: &[
        UnicodeRange { first: 0x037A, last: 0x037A },
        UnicodeRange { first: 0x0384, last: 0x0385 },
        UnicodeRange { first: 0x1FBD, last: 0x1FC1 },
        UnicodeRange { first: 0x1FCD, last: 0x1FCF },
        UnicodeRange { first: 0x1FDD, last: 0x1FDF },
        UnicodeRange { first: 0x1FED, last: 0x1FEF },
        UnicodeRange { first: 0x1FFD, last: 0x1FFE },
    ],
    top_to_bottom_hinting: false,
    standard_characters: "\u{3BF} \u{39F}",
};

pub static GUJR: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x0A80, last: 0x0AFF }],
    nonbase_ranges: &[
        UnicodeRange { first: 0x0A81, last: 0x0A82 },
        UnicodeRange { first: 0x0ABC, last: 0x0ABC },
        UnicodeRange { first: 0x0AC1, last: 0x0AC8 },
        UnicodeRange { first: 0x0ACD, last: 0x0ACD },
        UnicodeRange { first: 0x0AE2, last: 0x0AE3 },
        UnicodeRange { first: 0x0AFA, last: 0x0AFF },
    ],
    top_to_bottom_hinting: false,
    standard_characters: "\u{A9F} \u{AE6}",
};

pub static GURU: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x0A00, last: 0x0A7F }],
    nonbase_ranges: &[
        UnicodeRange { first: 0x0A01, last: 0x0A02 },
        UnicodeRange { first: 0x0A3C, last: 0x0A3C },
        UnicodeRange { first: 0x0A41, last: 0x0A51 },
        UnicodeRange { first: 0x0A70, last: 0x0A71 },
        UnicodeRange { first: 0x0A75, last: 0x0A75 },
    ],
    top_to_bottom_hinting: true,
    standard_characters: "\u{A20} \u{A30} \u{A66}",
};

pub static HEBR: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x0590, last: 0x05FF }, UnicodeRange { first: 0xFB1D, last: 0xFB4F }],
    nonbase_ranges: &[
        UnicodeRange { first: 0x0591, last: 0x05BF },
        UnicodeRange { first: 0x05C1, last: 0x05C2 },
        UnicodeRange { first: 0x05C4, last: 0x05C5 },
        UnicodeRange { first: 0x05C7, last: 0x05C7 },
        UnicodeRange { first: 0xFB1E, last: 0xFB1E },
    ],
    top_to_bottom_hinting: false,
    standard_characters: "\u{5DD}",
};

pub static KALI: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0xA900, last: 0xA92F }],
    nonbase_ranges: &[UnicodeRange { first: 0xA926, last: 0xA92D }],
    top_to_bottom_hinting: false,
    standard_characters: "\u{A90D} \u{A900}",
};

pub static KHMR: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x1780, last: 0x17FF }],
    nonbase_ranges: &[
        UnicodeRange { first: 0x17B7, last: 0x17BD },
        UnicodeRange { first: 0x17C6, last: 0x17C6 },
        UnicodeRange { first: 0x17C9, last: 0x17D3 },
        UnicodeRange { first: 0x17DD, last: 0x17DD },
    ],
    top_to_bottom_hinting: false,
    standard_characters: "\u{17E0}",
};

pub static KHMS: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x19E0, last: 0x19FF }],
    nonbase_ranges: &[],
    top_to_bottom_hinting: false,
    standard_characters: "\u{19E1} \u{19EA}",
};

pub static KNDA: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x0C80, last: 0x0CFF }],
    nonbase_ranges: &[
        UnicodeRange { first: 0x0C81, last: 0x0C81 },
        UnicodeRange { first: 0x0CBC, last: 0x0CBC },
        UnicodeRange { first: 0x0CBF, last: 0x0CBF },
        UnicodeRange { first: 0x0CC6, last: 0x0CC6 },
        UnicodeRange { first: 0x0CCC, last: 0x0CCD },
        UnicodeRange { first: 0x0CE2, last: 0x0CE3 },
    ],
    top_to_bottom_hinting: false,
    standard_characters: "\u{CE6} \u{CAC}",
};

pub static LAO: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x0E80, last: 0x0EFF }],
    nonbase_ranges: &[
        UnicodeRange { first: 0x0EB1, last: 0x0EB1 },
        UnicodeRange { first: 0x0EB4, last: 0x0EBC },
        UnicodeRange { first: 0x0EC8, last: 0x0ECD },
    ],
    top_to_bottom_hinting: false,
    standard_characters: "\u{ED0}",
};

pub static LATN: ScriptClass = ScriptClass {
    ranges: &[
        UnicodeRange { first: 0x0020, last: 0x007F },
        UnicodeRange { first: 0x00A0, last: 0x00A9 },
        UnicodeRange { first: 0x00AB, last: 0x00B1 },
        UnicodeRange { first: 0x00B4, last: 0x00B8 },
        UnicodeRange { first: 0x00BB, last: 0x00FF },
        UnicodeRange { first: 0x0100, last: 0x017F },
        UnicodeRange { first: 0x0180, last: 0x024F },
        UnicodeRange { first: 0x0250, last: 0x02AF },
        UnicodeRange { first: 0x02B9, last: 0x02DF },
        UnicodeRange { first: 0x02E5, last: 0x02FF },
        UnicodeRange { first: 0x0300, last: 0x036F },
        UnicodeRange { first: 0x1AB0, last: 0x1ABE },
        UnicodeRange { first: 0x1D00, last: 0x1D2B },
        UnicodeRange { first: 0x1D6B, last: 0x1D77 },
        UnicodeRange { first: 0x1D79, last: 0x1D7F },
        UnicodeRange { first: 0x1D80, last: 0x1D9A },
        UnicodeRange { first: 0x1DC0, last: 0x1DFF },
        UnicodeRange { first: 0x1E00, last: 0x1EFF },
        UnicodeRange { first: 0x2000, last: 0x206F },
        UnicodeRange { first: 0x20A0, last: 0x20B8 },
        UnicodeRange { first: 0x20BA, last: 0x20CF },
        UnicodeRange { first: 0x2150, last: 0x218F },
        UnicodeRange { first: 0x2C60, last: 0x2C7B },
        UnicodeRange { first: 0x2C7E, last: 0x2C7F },
        UnicodeRange { first: 0x2E00, last: 0x2E7F },
        UnicodeRange { first: 0xA720, last: 0xA76F },
        UnicodeRange { first: 0xA771, last: 0xA7F7 },
        UnicodeRange { first: 0xA7FA, last: 0xA7FF },
        UnicodeRange { first: 0xAB30, last: 0xAB5B },
        UnicodeRange { first: 0xAB60, last: 0xAB6F },
        UnicodeRange { first: 0xFB00, last: 0xFB06 },
        UnicodeRange { first: 0x1D400, last: 0x1D7FF },
    ],
    nonbase_ranges: &[
        UnicodeRange { first: 0x005E, last: 0x0060 },
        UnicodeRange { first: 0x007E, last: 0x007E },
        UnicodeRange { first: 0x00A8, last: 0x00A9 },
        UnicodeRange { first: 0x00AE, last: 0x00B0 },
        UnicodeRange { first: 0x00B4, last: 0x00B4 },
        UnicodeRange { first: 0x00B8, last: 0x00B8 },
        UnicodeRange { first: 0x00BC, last: 0x00BE },
        UnicodeRange { first: 0x02B9, last: 0x02DF },
        UnicodeRange { first: 0x02E5, last: 0x02FF },
        UnicodeRange { first: 0x0300, last: 0x036F },
        UnicodeRange { first: 0x1AB0, last: 0x1ABE },
        UnicodeRange { first: 0x1DC0, last: 0x1DFF },
        UnicodeRange { first: 0x2017, last: 0x2017 },
        UnicodeRange { first: 0x203E, last: 0x203E },
        UnicodeRange { first: 0xA788, last: 0xA788 },
        UnicodeRange { first: 0xA7F8, last: 0xA7FA },
    ],
    top_to_bottom_hinting: false,
    standard_characters: "o O 0",
};

pub static LATB: ScriptClass = ScriptClass {
    ranges: &[
        UnicodeRange { first: 0x1D62, last: 0x1D6A },
        UnicodeRange { first: 0x2080, last: 0x209C },
        UnicodeRange { first: 0x2C7C, last: 0x2C7C },
    ],
    nonbase_ranges: &[],
    top_to_bottom_hinting: false,
    standard_characters: "\u{2092} \u{2080}",
};

pub static LATP: ScriptClass = ScriptClass {
    ranges: &[
        UnicodeRange { first: 0x00AA, last: 0x00AA },
        UnicodeRange { first: 0x00B2, last: 0x00B3 },
        UnicodeRange { first: 0x00B9, last: 0x00BA },
        UnicodeRange { first: 0x02B0, last: 0x02B8 },
        UnicodeRange { first: 0x02E0, last: 0x02E4 },
        UnicodeRange { first: 0x1D2C, last: 0x1D61 },
        UnicodeRange { first: 0x1D78, last: 0x1D78 },
        UnicodeRange { first: 0x1D9B, last: 0x1DBF },
        UnicodeRange { first: 0x2070, last: 0x207F },
        UnicodeRange { first: 0x2C7D, last: 0x2C7D },
        UnicodeRange { first: 0xA770, last: 0xA770 },
        UnicodeRange { first: 0xA7F8, last: 0xA7F9 },
        UnicodeRange { first: 0xAB5C, last: 0xAB5F },
    ],
    nonbase_ranges: &[],
    top_to_bottom_hinting: false,
    standard_characters: "\u{1D52} \u{1D3C} \u{2070}",
};

pub static LISU: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0xA4D0, last: 0xA4FF }],
    nonbase_ranges: &[],
    top_to_bottom_hinting: false,
    standard_characters: "\u{A4F3}",
};

pub static MLYM: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x0D00, last: 0x0D7F }],
    nonbase_ranges: &[
        UnicodeRange { first: 0x0D00, last: 0x0D01 },
        UnicodeRange { first: 0x0D3B, last: 0x0D3C },
        UnicodeRange { first: 0x0D4D, last: 0x0D4E },
        UnicodeRange { first: 0x0D62, last: 0x0D63 },
    ],
    top_to_bottom_hinting: false,
    standard_characters: "\u{D20} \u{D31}",
};

pub static MEDF: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x16E40, last: 0x16E9F }],
    nonbase_ranges: &[],
    top_to_bottom_hinting: false,
    standard_characters: "\u{16E61} \u{16E5B} \u{16E6F}",
};

pub static MONG: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x1800, last: 0x18AF }, UnicodeRange { first: 0x11660, last: 0x1167F }],
    nonbase_ranges: &[UnicodeRange { first: 0x1885, last: 0x1886 }, UnicodeRange { first: 0x18A9, last: 0x18A9 }],
    top_to_bottom_hinting: true,
    standard_characters: "\u{1842} \u{182A}",
};

pub static MYMR: ScriptClass = ScriptClass {
    ranges: &[
        UnicodeRange { first: 0x1000, last: 0x109F },
        UnicodeRange { first: 0xA9E0, last: 0xA9FF },
        UnicodeRange { first: 0xAA60, last: 0xAA7F },
    ],
    nonbase_ranges: &[
        UnicodeRange { first: 0x102D, last: 0x1030 },
        UnicodeRange { first: 0x1032, last: 0x1037 },
        UnicodeRange { first: 0x103A, last: 0x103A },
        UnicodeRange { first: 0x103D, last: 0x103E },
        UnicodeRange { first: 0x1058, last: 0x1059 },
        UnicodeRange { first: 0x105E, last: 0x1060 },
        UnicodeRange { first: 0x1071, last: 0x1074 },
        UnicodeRange { first: 0x1082, last: 0x1082 },
        UnicodeRange { first: 0x1085, last: 0x1086 },
        UnicodeRange { first: 0x108D, last: 0x108D },
        UnicodeRange { first: 0xA9E5, last: 0xA9E5 },
        UnicodeRange { first: 0xAA7C, last: 0xAA7C },
    ],
    top_to_bottom_hinting: false,
    standard_characters: "\u{101D} \u{1004} \u{1002}",
};

pub static NKOO: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x07C0, last: 0x07FF }],
    nonbase_ranges: &[UnicodeRange { first: 0x07EB, last: 0x07F5 }, UnicodeRange { first: 0x07FD, last: 0x07FD }],
    top_to_bottom_hinting: false,
    standard_characters: "\u{7CB} \u{7C0}",
};

pub static NONE: ScriptClass =
    ScriptClass { ranges: &[], nonbase_ranges: &[], top_to_bottom_hinting: false, standard_characters: "" };

pub static OLCK: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x1C50, last: 0x1C7F }],
    nonbase_ranges: &[],
    top_to_bottom_hinting: false,
    standard_characters: "\u{1C5B}",
};

pub static ORKH: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x10C00, last: 0x10C4F }],
    nonbase_ranges: &[],
    top_to_bottom_hinting: false,
    standard_characters: "\u{10C17}",
};

pub static OSGE: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x104B0, last: 0x104FF }],
    nonbase_ranges: &[],
    top_to_bottom_hinting: false,
    standard_characters: "\u{104C2} \u{104EA}",
};

pub static OSMA: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x10480, last: 0x104AF }],
    nonbase_ranges: &[],
    top_to_bottom_hinting: false,
    standard_characters: "\u{10486} \u{104A0}",
};

pub static ROHG: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x10D00, last: 0x10D3F }],
    nonbase_ranges: &[],
    top_to_bottom_hinting: false,
    standard_characters: "\u{10D30}",
};

pub static SAUR: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0xA880, last: 0xA8DF }],
    nonbase_ranges: &[UnicodeRange { first: 0xA880, last: 0xA881 }, UnicodeRange { first: 0xA8B4, last: 0xA8C5 }],
    top_to_bottom_hinting: false,
    standard_characters: "\u{A89D} \u{A8D0}",
};

pub static SHAW: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x10450, last: 0x1047F }],
    nonbase_ranges: &[],
    top_to_bottom_hinting: false,
    standard_characters: "\u{10474}",
};

pub static SINH: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x0D80, last: 0x0DFF }],
    nonbase_ranges: &[UnicodeRange { first: 0x0DCA, last: 0x0DCA }, UnicodeRange { first: 0x0DD2, last: 0x0DD6 }],
    top_to_bottom_hinting: false,
    standard_characters: "\u{DA7}",
};

pub static SUND: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x1B80, last: 0x1BBF }, UnicodeRange { first: 0x1CC0, last: 0x1CCF }],
    nonbase_ranges: &[UnicodeRange { first: 0x1B80, last: 0x1B82 }, UnicodeRange { first: 0x1BA1, last: 0x1BAD }],
    top_to_bottom_hinting: false,
    standard_characters: "\u{1BB0}",
};

pub static TAML: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x0B80, last: 0x0BFF }],
    nonbase_ranges: &[
        UnicodeRange { first: 0x0B82, last: 0x0B82 },
        UnicodeRange { first: 0x0BC0, last: 0x0BC2 },
        UnicodeRange { first: 0x0BCD, last: 0x0BCD },
    ],
    top_to_bottom_hinting: false,
    standard_characters: "\u{BE6}",
};

pub static TAVT: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0xAA80, last: 0xAADF }],
    nonbase_ranges: &[
        UnicodeRange { first: 0xAAB0, last: 0xAAB0 },
        UnicodeRange { first: 0xAAB2, last: 0xAAB4 },
        UnicodeRange { first: 0xAAB7, last: 0xAAB8 },
        UnicodeRange { first: 0xAABE, last: 0xAABF },
        UnicodeRange { first: 0xAAC1, last: 0xAAC1 },
    ],
    top_to_bottom_hinting: false,
    standard_characters: "\u{AA92} \u{AAAB}",
};

pub static TELU: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x0C00, last: 0x0C7F }],
    nonbase_ranges: &[
        UnicodeRange { first: 0x0C00, last: 0x0C00 },
        UnicodeRange { first: 0x0C04, last: 0x0C04 },
        UnicodeRange { first: 0x0C3E, last: 0x0C40 },
        UnicodeRange { first: 0x0C46, last: 0x0C56 },
        UnicodeRange { first: 0x0C62, last: 0x0C63 },
    ],
    top_to_bottom_hinting: false,
    standard_characters: "\u{C66} \u{C67}",
};

pub static TFNG: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x2D30, last: 0x2D7F }],
    nonbase_ranges: &[],
    top_to_bottom_hinting: false,
    standard_characters: "\u{2D54}",
};

pub static THAI: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x0E00, last: 0x0E7F }],
    nonbase_ranges: &[
        UnicodeRange { first: 0x0E31, last: 0x0E31 },
        UnicodeRange { first: 0x0E34, last: 0x0E3A },
        UnicodeRange { first: 0x0E47, last: 0x0E4E },
    ],
    top_to_bottom_hinting: false,
    standard_characters: "\u{E32} \u{E45} \u{E50}",
};

pub static VAII: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0xA500, last: 0xA63F }],
    nonbase_ranges: &[],
    top_to_bottom_hinting: false,
    standard_characters: "\u{A613} \u{A59C} \u{A5B4}",
};

pub static LIMB: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x1900, last: 0x194F }],
    nonbase_ranges: &[
        UnicodeRange { first: 0x1920, last: 0x1922 },
        UnicodeRange { first: 0x1927, last: 0x1934 },
        UnicodeRange { first: 0x1937, last: 0x193B },
    ],
    top_to_bottom_hinting: false,
    standard_characters: "o",
};

pub static ORYA: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x0B00, last: 0x0B7F }],
    nonbase_ranges: &[
        UnicodeRange { first: 0x0B01, last: 0x0B02 },
        UnicodeRange { first: 0x0B3C, last: 0x0B3C },
        UnicodeRange { first: 0x0B3F, last: 0x0B3F },
        UnicodeRange { first: 0x0B41, last: 0x0B44 },
        UnicodeRange { first: 0x0B4D, last: 0x0B56 },
        UnicodeRange { first: 0x0B62, last: 0x0B63 },
    ],
    top_to_bottom_hinting: false,
    standard_characters: "o",
};

pub static SYLO: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0xA800, last: 0xA82F }],
    nonbase_ranges: &[
        UnicodeRange { first: 0xA802, last: 0xA802 },
        UnicodeRange { first: 0xA806, last: 0xA806 },
        UnicodeRange { first: 0xA80B, last: 0xA80B },
        UnicodeRange { first: 0xA825, last: 0xA826 },
    ],
    top_to_bottom_hinting: false,
    standard_characters: "o",
};

pub static TIBT: ScriptClass = ScriptClass {
    ranges: &[UnicodeRange { first: 0x0F00, last: 0x0FFF }],
    nonbase_ranges: &[
        UnicodeRange { first: 0x0F18, last: 0x0F19 },
        UnicodeRange { first: 0x0F35, last: 0x0F35 },
        UnicodeRange { first: 0x0F37, last: 0x0F37 },
        UnicodeRange { first: 0x0F39, last: 0x0F39 },
        UnicodeRange { first: 0x0F3E, last: 0x0F3F },
        UnicodeRange { first: 0x0F71, last: 0x0F7E },
        UnicodeRange { first: 0x0F80, last: 0x0F84 },
        UnicodeRange { first: 0x0F86, last: 0x0F87 },
        UnicodeRange { first: 0x0F8D, last: 0x0FBC },
    ],
    top_to_bottom_hinting: false,
    standard_characters: "o",
};

pub static HANI: ScriptClass = ScriptClass {
    ranges: &[
        UnicodeRange { first: 0x1100, last: 0x11FF },
        UnicodeRange { first: 0x2E80, last: 0x2EFF },
        UnicodeRange { first: 0x2F00, last: 0x2FDF },
        UnicodeRange { first: 0x2FF0, last: 0x2FFF },
        UnicodeRange { first: 0x3000, last: 0x303F },
        UnicodeRange { first: 0x3040, last: 0x309F },
        UnicodeRange { first: 0x30A0, last: 0x30FF },
        UnicodeRange { first: 0x3100, last: 0x312F },
        UnicodeRange { first: 0x3130, last: 0x318F },
        UnicodeRange { first: 0x3190, last: 0x319F },
        UnicodeRange { first: 0x31A0, last: 0x31BF },
        UnicodeRange { first: 0x31C0, last: 0x31EF },
        UnicodeRange { first: 0x31F0, last: 0x31FF },
        UnicodeRange { first: 0x3300, last: 0x33FF },
        UnicodeRange { first: 0x3400, last: 0x4DBF },
        UnicodeRange { first: 0x4DC0, last: 0x4DFF },
        UnicodeRange { first: 0x4E00, last: 0x9FFF },
        UnicodeRange { first: 0xA960, last: 0xA97F },
        UnicodeRange { first: 0xAC00, last: 0xD7AF },
        UnicodeRange { first: 0xD7B0, last: 0xD7FF },
        UnicodeRange { first: 0xF900, last: 0xFAFF },
        UnicodeRange { first: 0xFE10, last: 0xFE1F },
        UnicodeRange { first: 0xFE30, last: 0xFE4F },
        UnicodeRange { first: 0xFF00, last: 0xFFEF },
        UnicodeRange { first: 0x1B000, last: 0x1B0FF },
        UnicodeRange { first: 0x1B100, last: 0x1B12F },
        UnicodeRange { first: 0x1D300, last: 0x1D35F },
        UnicodeRange { first: 0x20000, last: 0x2A6DF },
        UnicodeRange { first: 0x2A700, last: 0x2B73F },
        UnicodeRange { first: 0x2B740, last: 0x2B81F },
        UnicodeRange { first: 0x2B820, last: 0x2CEAF },
        UnicodeRange { first: 0x2CEB0, last: 0x2EBEF },
        UnicodeRange { first: 0x2F800, last: 0x2FA1F },
    ],
    nonbase_ranges: &[UnicodeRange { first: 0x302A, last: 0x302F }, UnicodeRange { first: 0x3190, last: 0x319F }],
    top_to_bottom_hinting: false,
    standard_characters: "\u{7530} \u{56D7}",
};
