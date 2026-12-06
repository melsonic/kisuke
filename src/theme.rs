pub const GRAY_700: u32 = 0x8f8f8f;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Theme {
    Light,
    #[default]
    Dark,
}

impl Theme {
    pub const ALL: [Self; 2] = [Self::Light, Self::Dark];

    pub fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }

    pub fn palette(self) -> &'static Palette {
        match self {
            Self::Light => &LIGHT,
            Self::Dark => &DARK,
        }
    }

    pub fn terminal(self) -> &'static TerminalPalette {
        match self {
            Self::Light => &VERCEL_LIGHT_TERMINAL,
            Self::Dark => &VERCEL_DARK_TERMINAL,
        }
    }
}

pub struct Palette {
    pub canvas: u32,
    pub surface: u32,
    pub hover: u32,
    pub selected: u32,
    pub border: u32,
    pub border_hover: u32,
    pub border_active: u32,
    pub input_focus_ring: u32,
    pub text: u32,
    pub muted: u32,
    pub primary_hover: u32,
    pub success: u32,
    pub success_bg: u32,
    pub warning: u32,
    pub warning_bg: u32,
    pub error: u32,
    pub error_bg: u32,
}

// sRGB values of the tokens published at https://vercel.com/geist/colors.
const LIGHT: Palette = Palette {
    canvas: 0xffffff,
    surface: 0xfafafa,
    hover: 0xf2f2f2,
    selected: 0xebebeb,
    border: 0xebebeb,
    border_hover: 0xc9c9c9,
    border_active: 0xa8a8a8,
    input_focus_ring: 0x00000029,
    text: 0x171717,
    muted: 0x4d4d4d,
    primary_hover: 0x383838,
    success: 0x297a3a,
    success_bg: 0xebfaeb,
    warning: 0xa35200,
    warning_bg: 0xfff4d6,
    error: 0xcb2a2f,
    error_bg: 0xffebeb,
};

const DARK: Palette = Palette {
    canvas: 0x0a0a0a,
    surface: 0x000000,
    hover: 0x1a1a1a,
    selected: 0x1f1f1f,
    border: 0x2e2e2e,
    border_hover: 0x454545,
    border_active: 0x878787,
    input_focus_ring: 0xffffff3d,
    text: 0xededed,
    muted: 0xa1a1a1,
    primary_hover: 0xcccccc,
    success: 0x62c073,
    success_bg: 0x0f2e18,
    warning: 0xf2a20d,
    warning_bg: 0x331b00,
    error: 0xff6166,
    error_bg: 0x3c1618,
};

pub struct TerminalPalette {
    pub background: u32,
    pub foreground: u32,
    pub muted: u32,
    pub cursor: u32,
    pub ansi: [u32; 16],
}

// ANSI and cursor colors from https://vercel.com/geist/terminal.
const VERCEL_LIGHT_TERMINAL: TerminalPalette = TerminalPalette {
    background: 0xfbfbfa,
    foreground: 0x24292f,
    muted: 0x4f5359,
    cursor: 0x24292f,
    ansi: [
        0x24292f, 0xcf2f36, 0x18703a, 0x8a5300, 0x1a5fb4, 0x7e3ab8, 0x0b7268, 0x4f5359, 0x656a70,
        0xa8242b, 0x0f5a2c, 0x6b3f00, 0x124a8c, 0x622a92, 0x085a52, 0x171717,
    ],
};

const VERCEL_DARK_TERMINAL: TerminalPalette = TerminalPalette {
    background: 0x000000,
    foreground: 0xededed,
    muted: 0xa0a0a0,
    cursor: 0xededed,
    ansi: [
        0x1a1a1a, 0xe5484d, 0x63c174, 0xf1a10d, 0x52a9ff, 0xbf7af0, 0x0ac5b3, 0xa0a0a0, 0x8f8f8f,
        0xfe7573, 0x83e293, 0xffc983, 0x97c9fe, 0xd7a4ff, 0x4be6d3, 0xffffff,
    ],
};
