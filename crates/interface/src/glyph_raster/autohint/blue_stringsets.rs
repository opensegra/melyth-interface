pub const BLUE_CJK_TOP: u32 = 1;
pub const BLUE_LATIN_LONG: u32 = 16;
pub const BLUE_LATIN_NEUTRAL: u32 = 4;
pub const BLUE_LATIN_SUB_TOP: u32 = 2;
pub const BLUE_LATIN_TOP: u32 = 1;
pub const BLUE_LATIN_X_HEIGHT: u32 = 8;

#[derive(Debug)]
pub struct BlueString {
    pub characters: &'static str,
    pub properties: u32,
}

pub const ADLM: &[BlueString] = &[
    BlueString {
        characters: "\u{1E90C} \u{1E905} \u{1E908} \u{1E90F} \u{1E914} \u{1E91A}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{1E902} \u{1E916}", properties: 0 },
    BlueString {
        characters: "\u{1E92C} \u{1E92E} \u{1E93B} \u{1E93C} \u{1E93E}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString {
        characters: "\u{1E924} \u{1E928} \u{1E929} \u{1E92D} \u{1E934} \u{1E938} \u{1E93A} \u{1E940}",
        properties: 0,
    },
];

pub const ARAB: &[BlueString] = &[
    BlueString { characters: "\u{627} \u{625} \u{644} \u{643} \u{637} \u{638}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{62A} \u{62B} \u{637} \u{638} \u{643}", properties: 0 },
    BlueString { characters: "\u{640}", properties: BLUE_LATIN_NEUTRAL },
];

pub const ARMN: &[BlueString] = &[
    BlueString {
        characters: "\u{531} \u{544} \u{552} \u{54D} \u{532} \u{533} \u{534} \u{555}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{552} \u{548} \u{534} \u{543} \u{547} \u{54D} \u{54F} \u{555}", properties: 0 },
    BlueString { characters: "\u{565} \u{567} \u{56B} \u{574} \u{57E} \u{586} \u{573}", properties: BLUE_LATIN_TOP },
    BlueString {
        characters: "\u{561} \u{575} \u{582} \u{57D} \u{563} \u{577} \u{580} \u{585}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{570} \u{578} \u{573} \u{561} \u{565} \u{56E} \u{57D} \u{585}", properties: 0 },
    BlueString { characters: "\u{562} \u{568} \u{56B} \u{56C} \u{572} \u{57A} \u{583} \u{581}", properties: 0 },
];

pub const AVST: &[BlueString] = &[
    BlueString { characters: "\u{10B00} \u{10B01} \u{10B10} \u{10B1B}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{10B00} \u{10B01}", properties: 0 },
];

pub const BAMU: &[BlueString] = &[
    BlueString {
        characters: "\u{A6A7} \u{A6A8} \u{A6DB} \u{A6C9} \u{A6C1} \u{A6C8} \u{A6EB} \u{A6EF}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{A6AD} \u{A6B3} \u{A6B6} \u{A6EC} \u{A6A2} \u{A6BD} \u{A6EF} \u{A6F2}", properties: 0 },
];

pub const BENG: &[BlueString] = &[
    BlueString { characters: "\u{987} \u{99F} \u{9A0} \u{9BF} \u{9C0} \u{9C8} \u{9D7}", properties: BLUE_LATIN_TOP },
    BlueString {
        characters: "\u{993} \u{98F} \u{9A1} \u{9A4} \u{9A8} \u{9AC} \u{9B2} \u{995}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString {
        characters: "\u{985} \u{9A1} \u{9A4} \u{9A8} \u{9AC} \u{9AD} \u{9B2} \u{995}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_NEUTRAL | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{985} \u{9A1} \u{9A4} \u{9A8} \u{9AC} \u{9AD} \u{9B2} \u{995}", properties: 0 },
];

pub const BUHD: &[BlueString] = &[
    BlueString { characters: "\u{1750} \u{1748}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{1745} \u{174A} \u{174E}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{1742} \u{1743} \u{1749} \u{174C}", properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT },
    BlueString { characters: "\u{1740} \u{1743} \u{1746} \u{1749} \u{174B} \u{174F} \u{1751}", properties: 0 },
];

pub const CAKM: &[BlueString] = &[
    BlueString { characters: "\u{11103} \u{11105} \u{11109} \u{11119} \u{11117}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{11105} \u{1111B} \u{1111D} \u{11117} \u{11113}", properties: 0 },
    BlueString {
        characters: "\u{11116}\u{11133}\u{11122} \u{11118}\u{11133}\u{11122} \u{11119}\u{11133}\u{11122} \u{11124}\u{11133}\u{11122} \u{11125}\u{11133}\u{11122}",
        properties: 0,
    },
];

pub const CANS: &[BlueString] = &[
    BlueString {
        characters: "\u{15DC} \u{15B4} \u{1401} \u{14A3} \u{146B} \u{144E} \u{1511} \u{15F0}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{15F6} \u{15B5} \u{14A7} \u{1403} \u{144C} \u{148D} \u{1511} \u{15E2}", properties: 0 },
    BlueString {
        characters: "\u{14D3} \u{14D5} \u{14C0} \u{14C2} \u{14C4} \u{1544} \u{1546} \u{1623}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{1543} \u{14C2} \u{14C0} \u{1542} \u{14D7} \u{14DA} \u{1546} \u{1623}", properties: 0 },
    BlueString {
        characters: "\u{142A} \u{1646} \u{18D8} \u{1422} \u{14BE} \u{18D7} \u{1506}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{1646} \u{15EE} \u{14BB} \u{141E} \u{1506} \u{14A1} \u{14A2} \u{14D1}", properties: 0 },
];

pub const CARI: &[BlueString] = &[
    BlueString {
        characters: "\u{102A7} \u{102AB} \u{102AC} \u{102AD} \u{102B1} \u{102BA} \u{102BC} \u{102BF}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{102A3} \u{102A7} \u{102B7} \u{102C0} \u{102AB} \u{102B8} \u{102C9}", properties: 0 },
];

pub const CHER: &[BlueString] = &[
    BlueString {
        characters: "\u{13C6} \u{13BB} \u{13AC} \u{13C3} \u{13A4} \u{13E3} \u{13A6} \u{13D5}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{13C6} \u{13BB} \u{13AC} \u{13C3} \u{13A4} \u{13E3} \u{13A6} \u{13D5}", properties: 0 },
    BlueString {
        characters: "\u{AB92} \u{ABA4} \u{ABB6} \u{AB74} \u{AB7E} \u{AB97} \u{AB9D} \u{ABBF}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString {
        characters: "\u{AB96} \u{AB7C} \u{AB93} \u{ABA0} \u{ABB3} \u{AB76} \u{ABA5} \u{ABBB}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{AB96} \u{AB7C} \u{AB93} \u{ABA0} \u{ABB3} \u{AB76} \u{ABA5} \u{ABBB}", properties: 0 },
    BlueString { characters: "\u{13F8} \u{AB90} \u{AB79} \u{AB7B}", properties: 0 },
];

pub const COPT: &[BlueString] = &[
    BlueString {
        characters: "\u{2C8C} \u{2C8E} \u{2CA0} \u{2CDE} \u{2C9E} \u{2C90} \u{2CA4} \u{2CCA}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{2CD0} \u{2CD8} \u{2CDE} \u{2C8E} \u{2C9E} \u{2C90} \u{2CDC} \u{2CB0}", properties: 0 },
    BlueString {
        characters: "\u{2C8D} \u{2C8F} \u{2CA1} \u{2CDF} \u{2C9F} \u{2C91} \u{2CA5} \u{2CCB}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{2CD1} \u{2CD9} \u{2CDF} \u{2C8F} \u{2C9F} \u{2C91} \u{2CDD} \u{2CD2}", properties: 0 },
];

pub const CPRT: &[BlueString] = &[
    BlueString {
        characters: "\u{1080D} \u{10819} \u{10833} \u{10831} \u{10805} \u{10813} \u{10823} \u{10826}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{10803} \u{1080A} \u{1081B} \u{10823} \u{10833} \u{10835} \u{10810}", properties: 0 },
    BlueString { characters: "\u{10808} \u{1080F} \u{10816}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{10808} \u{1080F} \u{10816}", properties: 0 },
];

pub const CYRL: &[BlueString] = &[
    BlueString {
        characters: "\u{411} \u{412} \u{415} \u{41F} \u{417} \u{41E} \u{421} \u{42D}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{411} \u{412} \u{415} \u{428} \u{417} \u{41E} \u{421} \u{42D}", properties: 0 },
    BlueString {
        characters: "\u{445} \u{43F} \u{43D} \u{448} \u{435} \u{437} \u{43E} \u{441}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{445} \u{43F} \u{43D} \u{448} \u{435} \u{437} \u{43E} \u{441}", properties: 0 },
    BlueString { characters: "\u{440} \u{443} \u{444}", properties: 0 },
];

pub const DEVA: &[BlueString] = &[
    BlueString {
        characters: "\u{908} \u{910} \u{913} \u{914} \u{93F} \u{940} \u{94B} \u{94C}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString {
        characters: "\u{915} \u{92E} \u{905} \u{906} \u{925} \u{927} \u{92D} \u{936}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString {
        characters: "\u{915} \u{928} \u{92E} \u{909} \u{91B} \u{91F} \u{920} \u{921}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_NEUTRAL | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{915} \u{928} \u{92E} \u{909} \u{91B} \u{91F} \u{920} \u{921}", properties: 0 },
    BlueString { characters: "\u{941} \u{943}", properties: 0 },
];

pub const DSRT: &[BlueString] = &[
    BlueString { characters: "\u{10402} \u{10404} \u{1040B} \u{10417} \u{10411}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{10400} \u{10402} \u{10404} \u{10417} \u{1041B}", properties: 0 },
    BlueString {
        characters: "\u{1042A} \u{1042C} \u{10433} \u{1043F} \u{10439}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{10428} \u{1042A} \u{1042C} \u{1043F} \u{10443}", properties: 0 },
];

pub const ETHI: &[BlueString] = &[
    BlueString {
        characters: "\u{1200} \u{1203} \u{12D8} \u{1350} \u{121B} \u{1260} \u{12CB} \u{12D0}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{1208} \u{1210} \u{1260} \u{12D8} \u{1200} \u{122A} \u{12D0} \u{1328}", properties: 0 },
];

pub const GEOR: &[BlueString] = &[
    BlueString {
        characters: "\u{10D2} \u{10D3} \u{10D4} \u{10D5} \u{10D7} \u{10D8} \u{10DD} \u{10E6}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{10D0} \u{10D6} \u{10DB} \u{10E1} \u{10E8} \u{10EB} \u{10EE} \u{10DE}", properties: 0 },
    BlueString {
        characters: "\u{10E1} \u{10EE} \u{10E5} \u{10D6} \u{10DB} \u{10E8} \u{10E9} \u{10EC}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{10D4} \u{10D5} \u{10DF} \u{10E2} \u{10E3} \u{10E4} \u{10E5} \u{10E7}", properties: 0 },
    BlueString {
        characters: "\u{1C9C} \u{1C9F} \u{1CB3} \u{1CB8} \u{1C92} \u{1C94} \u{1C9D} \u{1CB4}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{1C98} \u{1CB2} \u{1C9D} \u{1CA9} \u{1C9B} \u{1CA8} \u{1CAF} \u{1CBD}", properties: 0 },
];

pub const GEOK: &[BlueString] = &[
    BlueString {
        characters: "\u{10B1} \u{10A7} \u{10B9} \u{10BC} \u{10A4} \u{10A5} \u{10B3} \u{10BA}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{10A4} \u{10A5} \u{10A7} \u{10A8} \u{10A6} \u{10B1} \u{10AA} \u{10AB}", properties: 0 },
    BlueString {
        characters: "\u{2D01} \u{2D17} \u{2D02} \u{2D04} \u{2D05} \u{2D07} \u{2D14} \u{2D16}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{2D08} \u{2D0C} \u{2D16} \u{2D0E} \u{2D03} \u{2D06} \u{2D0B} \u{2D22}", properties: 0 },
    BlueString {
        characters: "\u{2D10} \u{2D11} \u{2D13} \u{2D15} \u{2D19} \u{2D1B} \u{2D21} \u{2D23}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{2D04} \u{2D05} \u{2D14} \u{2D15} \u{2D01} \u{2D02} \u{2D18} \u{2D1D}", properties: 0 },
];

pub const GLAG: &[BlueString] = &[
    BlueString {
        characters: "\u{2C05} \u{2C14} \u{2C2A} \u{2C04} \u{2C02} \u{2C0A} \u{2C2B} \u{2C0B}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{2C05} \u{2C04} \u{2C02} \u{2C2A} \u{2C1E} \u{2C21} \u{2C0A} \u{2C14}", properties: 0 },
    BlueString {
        characters: "\u{2C35} \u{2C44} \u{2C5A} \u{2C34} \u{2C32} \u{2C3A} \u{2C5B} \u{2C3B}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{2C35} \u{2C34} \u{2C32} \u{2C5A} \u{2C4E} \u{2C51} \u{2C3A} \u{2C44}", properties: 0 },
];

pub const GOTH: &[BlueString] = &[
    BlueString {
        characters: "\u{10332} \u{10336} \u{10340} \u{10344} \u{10334} \u{10343} \u{10348} \u{1033E}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{10336} \u{10334} \u{10343} \u{10348}", properties: 0 },
];

pub const GREK: &[BlueString] = &[
    BlueString { characters: "\u{393} \u{392} \u{395} \u{396} \u{398} \u{39F} \u{3A9}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{392} \u{394} \u{396} \u{39E} \u{398} \u{39F}", properties: 0 },
    BlueString { characters: "\u{3B2} \u{3B8} \u{3B4} \u{3B6} \u{3BB} \u{3BE}", properties: BLUE_LATIN_TOP },
    BlueString {
        characters: "\u{3B1} \u{3B5} \u{3B9} \u{3BF} \u{3C0} \u{3C3} \u{3C4} \u{3C9}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{3B1} \u{3B5} \u{3B9} \u{3BF} \u{3C0} \u{3C3} \u{3C4} \u{3C9}", properties: 0 },
    BlueString { characters: "\u{3B2} \u{3B3} \u{3B7} \u{3BC} \u{3C1} \u{3C6} \u{3C7} \u{3C8}", properties: 0 },
];

pub const GUJR: &[BlueString] = &[
    BlueString {
        characters: "\u{AA4} \u{AA8} \u{A8B} \u{A8C} \u{A9B} \u{A9F} \u{AB0} \u{AE6}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{A96} \u{A97} \u{A98} \u{A9E} \u{A87} \u{A88} \u{AA0} \u{A9C}", properties: 0 },
    BlueString {
        characters: "\u{A88} \u{A8A} \u{ABF} \u{AC0} \u{AB2}\u{AC0} \u{AB6}\u{ACD}\u{A9A}\u{ABF} \u{A9C}\u{ABF} \u{AB8}\u{AC0}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{AC1} \u{AC3} \u{AC4} \u{A96}\u{AC1} \u{A9B}\u{AC3} \u{A9B}\u{AC4}", properties: 0 },
    BlueString { characters: "\u{AE6} \u{AE7} \u{AE8} \u{AE9} \u{AED}", properties: BLUE_LATIN_TOP },
];

pub const GURU: &[BlueString] = &[
    BlueString {
        characters: "\u{A07} \u{A08} \u{A09} \u{A0F} \u{A13} \u{A73} \u{A3F} \u{A40}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString {
        characters: "\u{A15} \u{A17} \u{A19} \u{A1A} \u{A1C} \u{A24} \u{A27} \u{A38}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString {
        characters: "\u{A15} \u{A17} \u{A19} \u{A1A} \u{A1C} \u{A24} \u{A27} \u{A38}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_NEUTRAL | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{A05} \u{A0F} \u{A13} \u{A17} \u{A1C} \u{A20} \u{A30} \u{A38}", properties: 0 },
    BlueString { characters: "\u{A66} \u{A67} \u{A68} \u{A69} \u{A6D}", properties: BLUE_LATIN_TOP },
];

pub const HEBR: &[BlueString] = &[
    BlueString {
        characters: "\u{5D1} \u{5D3} \u{5D4} \u{5D7} \u{5DA} \u{5DB} \u{5DD} \u{5E1}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_LONG,
    },
    BlueString { characters: "\u{5D1} \u{5D8} \u{5DB} \u{5DD} \u{5E1} \u{5E6}", properties: 0 },
    BlueString { characters: "\u{5E7} \u{5DA} \u{5DF} \u{5E3} \u{5E5}", properties: 0 },
];

pub const KNDA: &[BlueString] = &[
    BlueString {
        characters: "\u{C87} \u{C8A} \u{C90} \u{CA3} \u{CB8}\u{CBE} \u{CA8}\u{CBE} \u{CA6}\u{CBE} \u{CB0}\u{CBE}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{C85} \u{C89} \u{C8E} \u{CB2} \u{CE6} \u{CE8} \u{CEC} \u{CED}", properties: 0 },
];

pub const KALI: &[BlueString] = &[
    BlueString {
        characters: "\u{A905} \u{A90F} \u{A901} \u{A90B} \u{A900} \u{A90D}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{A908} \u{A918} \u{A900} \u{A90D} \u{A922}", properties: 0 },
    BlueString { characters: "\u{A916} \u{A921}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{A911} \u{A91C} \u{A91E}", properties: 0 },
    BlueString { characters: "\u{A911}\u{A92C} \u{A91C}\u{A92D} \u{A914}\u{A92C}", properties: 0 },
];

pub const KHMR: &[BlueString] = &[
    BlueString {
        characters: "\u{1781} \u{1791} \u{1793} \u{17A7} \u{17A9} \u{17B6}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString {
        characters: "\u{1780}\u{17D2}\u{1780} \u{1780}\u{17D2}\u{1781} \u{1780}\u{17D2}\u{1782} \u{1780}\u{17D2}\u{1790}",
        properties: BLUE_LATIN_SUB_TOP,
    },
    BlueString { characters: "\u{1781} \u{1783} \u{1785} \u{178B} \u{1794} \u{1798} \u{1799} \u{17B2}", properties: 0 },
    BlueString {
        characters: "\u{178F}\u{17D2}\u{179A} \u{179A}\u{17C0} \u{17B2}\u{17D2}\u{1799} \u{17A2}\u{17BF}",
        properties: 0,
    },
    BlueString {
        characters: "\u{1793}\u{17D2}\u{178F}\u{17D2}\u{179A}\u{17C3} \u{1784}\u{17D2}\u{1781}\u{17D2}\u{1799} \u{1780}\u{17D2}\u{1794}\u{17C0} \u{1785}\u{17D2}\u{179A}\u{17C0} \u{1793}\u{17D2}\u{178F}\u{17BF} \u{179B}\u{17D2}\u{1794}\u{17BF}",
        properties: 0,
    },
];

pub const KHMS: &[BlueString] = &[
    BlueString { characters: "\u{19E0} \u{19E1}", properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT },
    BlueString { characters: "\u{19F6} \u{19F9}", properties: 0 },
];

pub const LAO: &[BlueString] = &[
    BlueString {
        characters: "\u{EB2} \u{E94} \u{EAD} \u{EA1} \u{EA5} \u{EA7} \u{EA3} \u{E87}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{EB2} \u{EAD} \u{E9A} \u{E8D} \u{EA3} \u{EAE} \u{EA7} \u{EA2}", properties: 0 },
    BlueString { characters: "\u{E9B} \u{EA2} \u{E9F} \u{E9D}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{EC2} \u{EC4} \u{EC3}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{E87} \u{E8A} \u{E96} \u{EBD} \u{EC6} \u{EAF}", properties: 0 },
];

pub const LATN: &[BlueString] = &[
    BlueString { characters: "T H E Z O C Q S", properties: BLUE_LATIN_TOP },
    BlueString { characters: "H E Z L O C U S", properties: 0 },
    BlueString { characters: "f i j k d b h", properties: BLUE_LATIN_TOP },
    BlueString { characters: "u v x z o e s c", properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT },
    BlueString { characters: "n r x z o e s c", properties: 0 },
    BlueString { characters: "p q g j y", properties: 0 },
];

pub const LATB: &[BlueString] = &[
    BlueString { characters: "\u{2080} \u{2083} \u{2085} \u{2087} \u{2088}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{2080} \u{2081} \u{2082} \u{2083} \u{2088}", properties: 0 },
    BlueString { characters: "\u{1D62} \u{2C7C} \u{2095} \u{2096} \u{2097}", properties: BLUE_LATIN_TOP },
    BlueString {
        characters: "\u{2090} \u{2091} \u{2092} \u{2093} \u{2099} \u{209B} \u{1D65} \u{1D64} \u{1D63}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString {
        characters: "\u{2090} \u{2091} \u{2092} \u{2093} \u{2099} \u{209B} \u{1D65} \u{1D64} \u{1D63}",
        properties: 0,
    },
    BlueString { characters: "\u{1D66} \u{1D67} \u{1D68} \u{1D69} \u{209A}", properties: 0 },
];

pub const LATP: &[BlueString] = &[
    BlueString {
        characters: "\u{2070} \u{B3} \u{2075} \u{2077} \u{1D40} \u{1D34} \u{1D31} \u{1D3C}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{2070} \u{B9} \u{B2} \u{B3} \u{1D31} \u{1D38} \u{1D3C} \u{1D41}", properties: 0 },
    BlueString {
        characters: "\u{1D47} \u{1D48} \u{1D4F} \u{2B0} \u{2B2} \u{1DA0} \u{2071}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString {
        characters: "\u{1D49} \u{1D52} \u{2B3} \u{2E2} \u{2E3} \u{1D9C} \u{1DBB}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{1D49} \u{1D52} \u{2B3} \u{2E2} \u{2E3} \u{1D9C} \u{1DBB}", properties: 0 },
    BlueString { characters: "\u{1D56} \u{2B8} \u{1D4D}", properties: 0 },
];

pub const LISU: &[BlueString] = &[
    BlueString {
        characters: "\u{A4E1} \u{A4E7} \u{A4F1} \u{A4F6} \u{A4E9} \u{A4DA} \u{A4F5} \u{A4F3}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{A4D5} \u{A4DC} \u{A4DE} \u{A4E1} \u{A4DB} \u{A4E2} \u{A4F3} \u{A4F4}", properties: 0 },
];

pub const MLYM: &[BlueString] = &[
    BlueString {
        characters: "\u{D12} \u{D1F} \u{D20} \u{D31} \u{D1A} \u{D2A} \u{D1A}\u{D4D}\u{D1A} \u{D2A}\u{D4D}\u{D2A}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{D1F} \u{D20} \u{D27} \u{D36} \u{D18} \u{D1A} \u{D25} \u{D32}", properties: 0 },
];

pub const MEDF: &[BlueString] = &[
    BlueString {
        characters: "\u{16E40} \u{16E41} \u{16E42} \u{16E43} \u{16E4F} \u{16E5A} \u{16E5F}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString {
        characters: "\u{16E40} \u{16E41} \u{16E42} \u{16E43} \u{16E4F} \u{16E5A} \u{16E52} \u{16E53}",
        properties: 0,
    },
    BlueString {
        characters: "\u{16E64} \u{16E6C} \u{16E67} \u{16E74} \u{16E76} \u{16E7E}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString {
        characters: "\u{16E60} \u{16E61} \u{16E62} \u{16E79} \u{16E73} \u{16E6E}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{16E60} \u{16E61} \u{16E62} \u{16E73} \u{16E6D} \u{16E7D}", properties: 0 },
    BlueString { characters: "\u{16E65} \u{16E68} \u{16E69}", properties: 0 },
    BlueString { characters: "\u{16E80} \u{16E85} \u{16E88} \u{16E84} \u{16E8D}", properties: BLUE_LATIN_TOP },
];

pub const MONG: &[BlueString] = &[
    BlueString {
        characters: "\u{1833} \u{1834} \u{1836} \u{183D} \u{1842} \u{184A} \u{200D}\u{1861}\u{200D} \u{200D}\u{1873}\u{200D}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{1843}", properties: 0 },
];

pub const MYMR: &[BlueString] = &[
    BlueString {
        characters: "\u{1001} \u{1002} \u{1004} \u{1012} \u{101D} \u{1065} \u{104A} \u{104B}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{1004} \u{100E} \u{1012} \u{1015} \u{1017} \u{101D} \u{104A} \u{104B}", properties: 0 },
    BlueString {
        characters: "\u{1029} \u{103C} \u{104D} \u{104F} \u{1046} \u{102B} \u{102D}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{1009} \u{100A} \u{1025} \u{1029} \u{1028} \u{1042} \u{1045} \u{1049}", properties: 0 },
];

pub const NKOO: &[BlueString] = &[
    BlueString {
        characters: "\u{7D0} \u{7C9} \u{7D2} \u{7DF} \u{7D6} \u{7DC} \u{7E0} \u{7E5}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{7C0} \u{7D8} \u{7E1} \u{7E0} \u{7E5}", properties: 0 },
    BlueString { characters: "\u{7CF} \u{7DB} \u{7CB}", properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT },
    BlueString { characters: "\u{7CE} \u{7CF} \u{7DB} \u{7CB}", properties: 0 },
];

pub const NONE: &[BlueString] = &[];

pub const OLCK: &[BlueString] = &[
    BlueString { characters: "\u{1C5B} \u{1C5C} \u{1C5D} \u{1C61} \u{1C62} \u{1C65}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{1C5B} \u{1C5C} \u{1C5D} \u{1C61} \u{1C62} \u{1C65}", properties: 0 },
];

pub const ORKH: &[BlueString] = &[
    BlueString { characters: "\u{10C17} \u{10C18} \u{10C27}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{10C09} \u{10C17} \u{10C26} \u{10C27}", properties: 0 },
];

pub const OSGE: &[BlueString] = &[
    BlueString {
        characters: "\u{104BE} \u{104CD} \u{104D2} \u{104D3} \u{104BB} \u{104C2} \u{104B5} \u{104C6}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{104B0} \u{104CD} \u{104C2} \u{104BF} \u{104CE} \u{104B9}", properties: 0 },
    BlueString { characters: "\u{104BC} \u{104BD} \u{104BE}", properties: 0 },
    BlueString {
        characters: "\u{104F5} \u{104F6} \u{104FA} \u{104FB} \u{104DD} \u{104E3} \u{104EA} \u{104EE}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString {
        characters: "\u{104D8} \u{104DA} \u{104E3} \u{104F5} \u{104E1} \u{104E7} \u{104EA} \u{104F6}",
        properties: 0,
    },
    BlueString { characters: "\u{104E4} \u{104E6} \u{104F8} \u{104F9} \u{104DB}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{104E4} \u{104E5} \u{104E6}", properties: 0 },
];

pub const OSMA: &[BlueString] = &[
    BlueString {
        characters: "\u{10486} \u{10489} \u{10490} \u{10492} \u{10498} \u{1049B} \u{104A0} \u{104A3}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString {
        characters: "\u{10480} \u{10482} \u{10486} \u{10488} \u{1048A} \u{10492} \u{104A0} \u{104A9}",
        properties: 0,
    },
];

pub const ROHG: &[BlueString] = &[
    BlueString { characters: "\u{10D03} \u{10D00} \u{10D06} \u{10D16} \u{10D15}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{10D14} \u{10D16} \u{10D15} \u{10D11} \u{10D10}", properties: 0 },
    BlueString { characters: "\u{640}", properties: BLUE_LATIN_NEUTRAL },
];

pub const SAUR: &[BlueString] = &[
    BlueString {
        characters: "\u{A89C} \u{A89E} \u{A8B3} \u{A882} \u{A896} \u{A892} \u{A89D} \u{A89B}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{A882} \u{A8A8} \u{A8BA} \u{A8A4} \u{A88E}", properties: 0 },
];

pub const SHAW: &[BlueString] = &[
    BlueString { characters: "\u{10455} \u{10459}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{10454} \u{10456} \u{10457} \u{10479} \u{1047B}", properties: 0 },
    BlueString { characters: "\u{1045F} \u{10463}", properties: 0 },
    BlueString {
        characters: "\u{10471} \u{10472} \u{10473} \u{10474} \u{10478} \u{1047A} \u{1047C}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{10474} \u{1047B} \u{10479}", properties: 0 },
];

pub const SINH: &[BlueString] = &[
    BlueString {
        characters: "\u{D89} \u{D9A} \u{D9D} \u{DB3} \u{DB4} \u{DBA} \u{DBD} \u{DC6}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{D91} \u{D94} \u{D9D} \u{DA2} \u{DA7} \u{DAE} \u{DB0} \u{DBB}", properties: 0 },
    BlueString {
        characters: "\u{DAF} \u{DB3} \u{D8B} \u{DBD} \u{DAD}\u{DD6} \u{DAD}\u{DD4} \u{DB6}\u{DD4} \u{DAF}\u{DD4}",
        properties: 0,
    },
];

pub const SUND: &[BlueString] = &[
    BlueString { characters: "\u{1B8B} \u{1B9E} \u{1BAE} \u{1BBD} \u{1BB0} \u{1B88}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{1B84} \u{1B94} \u{1B95} \u{1B97} \u{1BB0} \u{1B86} \u{1B88} \u{1B89}", properties: 0 },
    BlueString { characters: "\u{1BBC} \u{1CC4}", properties: 0 },
];

pub const TAML: &[BlueString] = &[
    BlueString {
        characters: "\u{B89} \u{B92} \u{B93} \u{BB1} \u{B88} \u{B95} \u{B99} \u{B9A}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{B95} \u{B9A} \u{BB2} \u{BB6} \u{B89} \u{B99} \u{B9F} \u{BAA}", properties: 0 },
];

pub const TAVT: &[BlueString] = &[
    BlueString { characters: "\u{AA86} \u{AA94} \u{AA92} \u{AA96} \u{AAAB}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{AA89} \u{AAAB} \u{AAAE}", properties: 0 },
];

pub const TELU: &[BlueString] = &[
    BlueString { characters: "\u{C07} \u{C0C} \u{C19} \u{C1E} \u{C23} \u{C31} \u{C6F}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{C05} \u{C15} \u{C1A} \u{C30} \u{C3D} \u{C68} \u{C6C}", properties: 0 },
];

pub const THAI: &[BlueString] = &[
    BlueString {
        characters: "\u{E1A} \u{E40} \u{E41} \u{E2D} \u{E01} \u{E32}",
        properties: BLUE_LATIN_TOP | BLUE_LATIN_X_HEIGHT,
    },
    BlueString { characters: "\u{E1A} \u{E1B} \u{E29} \u{E2F} \u{E2D} \u{E22} \u{E2E}", properties: 0 },
    BlueString { characters: "\u{E1B} \u{E1D} \u{E1F}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{E42} \u{E43} \u{E44}", properties: BLUE_LATIN_TOP },
    BlueString { characters: "\u{E0E} \u{E0F} \u{E24} \u{E26}", properties: 0 },
    BlueString { characters: "\u{E0D} \u{E10}", properties: 0 },
    BlueString { characters: "\u{E50} \u{E51} \u{E53}", properties: 0 },
];

pub const TFNG: &[BlueString] = &[
    BlueString {
        characters: "\u{2D54} \u{2D59} \u{2D5B} \u{2D5E} \u{2D35} \u{2D3C} \u{2D39} \u{2D4E}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{2D54} \u{2D59} \u{2D5B} \u{2D5E} \u{2D35} \u{2D3C} \u{2D39} \u{2D4E}", properties: 0 },
];

pub const VAII: &[BlueString] = &[
    BlueString {
        characters: "\u{A5CD} \u{A616} \u{A619} \u{A61C} \u{A59C} \u{A59D} \u{A505} \u{A562}",
        properties: BLUE_LATIN_TOP,
    },
    BlueString { characters: "\u{A5CD} \u{A616} \u{A619} \u{A5DE} \u{A505} \u{A562} \u{A59C} \u{A506}", properties: 0 },
];

pub const HANI: &[BlueString] = &[
    BlueString {
        characters: "\u{4ED6} \u{4EEC} \u{4F60} \u{4F86} \u{5011} \u{5230} \u{548C} \u{5730} \u{5BF9} \u{5C0D} \u{5C31} \u{5E2D} \u{6211} \u{65F6} \u{6642} \u{6703} \u{6765} \u{70BA} \u{80FD} \u{8230} \u{8AAA} \u{8BF4} \u{8FD9} \u{9019} \u{9F4A} | \u{519B} \u{540C} \u{5DF2} \u{613F} \u{65E2} \u{661F} \u{662F} \u{666F} \u{6C11} \u{7167} \u{73B0} \u{73FE} \u{7406} \u{7528} \u{7F6E} \u{8981} \u{8ECD} \u{90A3} \u{914D} \u{91CC} \u{958B} \u{96F7} \u{9732} \u{9762} \u{987E}",
        properties: BLUE_CJK_TOP,
    },
    BlueString {
        characters: "\u{4E2A} \u{4E3A} \u{4EBA} \u{4ED6} \u{4EE5} \u{4EEC} \u{4F60} \u{4F86} \u{500B} \u{5011} \u{5230} \u{548C} \u{5927} \u{5BF9} \u{5C0D} \u{5C31} \u{6211} \u{65F6} \u{6642} \u{6709} \u{6765} \u{70BA} \u{8981} \u{8AAA} \u{8BF4} | \u{4E3B} \u{4E9B} \u{56E0} \u{5B83} \u{60F3} \u{610F} \u{7406} \u{751F} \u{7576} \u{770B} \u{7740} \u{7F6E} \u{8005} \u{81EA} \u{8457} \u{88E1} \u{8FC7} \u{8FD8} \u{8FDB} \u{9032} \u{904E} \u{9053} \u{9084} \u{91CC} \u{9762}",
        properties: 0,
    },
];
