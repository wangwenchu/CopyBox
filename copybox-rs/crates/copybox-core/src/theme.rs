/// Single Source of Truth theme palette & alpha math (1:1 port of v3.9.0 ThemePalette.cs)

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub const fn with_alpha(self, a: u8) -> Rgba {
        Rgba {
            r: self.r,
            g: self.g,
            b: self.b,
            a,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn to_f32_tuple(self) -> (f32, f32, f32, f32) {
        (
            self.r as f32 / 255.0,
            self.g as f32 / 255.0,
            self.b as f32 / 255.0,
            self.a as f32 / 255.0,
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PaletteSpec {
    pub is_light: bool,
    pub canvas: Rgb,
    pub header: Rgb,
    pub surface: Rgb,
    pub surface_hover: Rgb,
    pub border: Rgb,
    pub text_primary: Rgb,
    pub text_secondary: Rgb,
    pub text_tertiary: Rgb,
    pub accent: Rgb,
    pub accent_start: Rgb,
    pub accent_end: Rgb,
    pub on_accent: Rgb,
    pub danger: Rgb,
    pub purple: Rgb,
    pub amber: Rgb,
    pub code_bg: Rgb,
    pub code_text: Rgb,
    pub input_bg: Rgb,
    pub code_key: Rgb,
    pub code_str: Rgb,
    pub code_brace: Rgb,
    pub code_num: Rgb,
}

pub const DARK_SPEC: PaletteSpec = PaletteSpec {
    is_light: false,
    canvas: Rgb::new(0x08, 0x0D, 0x18),
    header: Rgb::new(0x0D, 0x14, 0x24),
    surface: Rgb::new(0x10, 0x1A, 0x2C),
    surface_hover: Rgb::new(0x16, 0x23, 0x3A),
    border: Rgb::new(0x26, 0x34, 0x4A),
    text_primary: Rgb::new(0xF2, 0xF7, 0xFB),
    text_secondary: Rgb::new(0x92, 0xA4, 0xBA),
    text_tertiary: Rgb::new(0x63, 0x75, 0x8C),
    accent: Rgb::new(0x63, 0xE6, 0xC8),
    accent_start: Rgb::new(0x63, 0xE6, 0xC8),
    accent_end: Rgb::new(0x7A, 0xA2, 0xFF),
    on_accent: Rgb::new(0x07, 0x10, 0x18),
    danger: Rgb::new(0xFF, 0x7B, 0x8A),
    purple: Rgb::new(0x9B, 0x8C, 0xFF),
    amber: Rgb::new(0xFF, 0xCC, 0x86),
    code_bg: Rgb::new(0x07, 0x0C, 0x16),
    code_text: Rgb::new(0xA5, 0xF3, 0xE4),
    input_bg: Rgb::new(0x0C, 0x14, 0x24),
    code_key: Rgb::new(0x7A, 0xA2, 0xFF),
    code_str: Rgb::new(0xFF, 0xCC, 0x86),
    code_brace: Rgb::new(0x92, 0xA4, 0xBA),
    code_num: Rgb::new(0x9B, 0x8C, 0xFF),
};

pub const LIGHT_SPEC: PaletteSpec = PaletteSpec {
    is_light: true,
    canvas: Rgb::new(0xF4, 0xF7, 0xFB),
    header: Rgb::new(0xFA, 0xFC, 0xFF),
    surface: Rgb::new(0xFF, 0xFF, 0xFF),
    surface_hover: Rgb::new(0xEA, 0xF0, 0xF7),
    border: Rgb::new(0xD7, 0xE0, 0xEB),
    text_primary: Rgb::new(0x12, 0x20, 0x33),
    text_secondary: Rgb::new(0x5B, 0x6B, 0x80),
    text_tertiary: Rgb::new(0x7C, 0x8C, 0xA1),
    accent: Rgb::new(0x0D, 0x94, 0x88),
    accent_start: Rgb::new(0x0D, 0x94, 0x88),
    accent_end: Rgb::new(0x25, 0x63, 0xEB),
    on_accent: Rgb::new(0xFF, 0xFF, 0xFF),
    danger: Rgb::new(0xE1, 0x1D, 0x48),
    purple: Rgb::new(0x7C, 0x3A, 0xED),
    amber: Rgb::new(0xB4, 0x53, 0x09),
    code_bg: Rgb::new(0xEE, 0xF3, 0xF8),
    code_text: Rgb::new(0x0F, 0x76, 0x6E),
    input_bg: Rgb::new(0xED, 0xF2, 0xF7),
    code_key: Rgb::new(0x1D, 0x4E, 0xD8),
    code_str: Rgb::new(0xB4, 0x53, 0x09),
    code_brace: Rgb::new(0x47, 0x55, 0x69),
    code_num: Rgb::new(0x7E, 0x22, 0xCE),
};

pub const AURORA_SPEC: PaletteSpec = PaletteSpec {
    is_light: false,
    canvas: Rgb::new(0x08, 0x0D, 0x18),
    header: Rgb::new(0x0D, 0x14, 0x24),
    surface: Rgb::new(0x10, 0x1A, 0x2C),
    surface_hover: Rgb::new(0x16, 0x23, 0x3A),
    border: Rgb::new(0x26, 0x34, 0x4A),
    text_primary: Rgb::new(0xF2, 0xF7, 0xFB),
    text_secondary: Rgb::new(0x92, 0xA4, 0xBA),
    text_tertiary: Rgb::new(0x63, 0x75, 0x8C),
    accent: Rgb::new(0x63, 0xE6, 0xC8),
    accent_start: Rgb::new(0x63, 0xE6, 0xC8),
    accent_end: Rgb::new(0x5E, 0xEE, 0xC0),
    on_accent: Rgb::new(0x07, 0x10, 0x18),
    danger: Rgb::new(0xFF, 0x7B, 0x8A),
    purple: Rgb::new(0x9B, 0x8C, 0xFF),
    amber: Rgb::new(0xFF, 0xCC, 0x86),
    code_bg: Rgb::new(0x07, 0x0C, 0x16),
    code_text: Rgb::new(0xA5, 0xF3, 0xE4),
    input_bg: Rgb::new(0x0C, 0x14, 0x24),
    code_key: Rgb::new(0x7A, 0xA2, 0xFF),
    code_str: Rgb::new(0xFF, 0xCC, 0x86),
    code_brace: Rgb::new(0x92, 0xA4, 0xBA),
    code_num: Rgb::new(0x9B, 0x8C, 0xFF),
};

pub const SUNSET_SPEC: PaletteSpec = PaletteSpec {
    is_light: false,
    canvas: Rgb::new(0x08, 0x0D, 0x18),
    header: Rgb::new(0x0D, 0x14, 0x24),
    surface: Rgb::new(0x10, 0x1A, 0x2C),
    surface_hover: Rgb::new(0x16, 0x23, 0x3A),
    border: Rgb::new(0x26, 0x34, 0x4A),
    text_primary: Rgb::new(0xF2, 0xF7, 0xFB),
    text_secondary: Rgb::new(0x92, 0xA4, 0xBA),
    text_tertiary: Rgb::new(0x63, 0x75, 0x8C),
    accent: Rgb::new(0xFF, 0xCC, 0x86),
    accent_start: Rgb::new(0xFF, 0xB8, 0x6B),
    accent_end: Rgb::new(0xFF, 0x7B, 0x8A),
    on_accent: Rgb::new(0x1A, 0x0D, 0x08),
    danger: Rgb::new(0xFF, 0x7B, 0x8A),
    purple: Rgb::new(0x9B, 0x8C, 0xFF),
    amber: Rgb::new(0xFF, 0xCC, 0x86),
    code_bg: Rgb::new(0x07, 0x0C, 0x16),
    code_text: Rgb::new(0xFF, 0xDD, 0xA8),
    input_bg: Rgb::new(0x0C, 0x14, 0x24),
    code_key: Rgb::new(0x7A, 0xA2, 0xFF),
    code_str: Rgb::new(0xFF, 0xCC, 0x86),
    code_brace: Rgb::new(0x92, 0xA4, 0xBA),
    code_num: Rgb::new(0x9B, 0x8C, 0xFF),
};

pub const OCEAN_SPEC: PaletteSpec = PaletteSpec {
    is_light: false,
    canvas: Rgb::new(0x08, 0x0D, 0x18),
    header: Rgb::new(0x0D, 0x14, 0x24),
    surface: Rgb::new(0x10, 0x1A, 0x2C),
    surface_hover: Rgb::new(0x16, 0x23, 0x3A),
    border: Rgb::new(0x26, 0x34, 0x4A),
    text_primary: Rgb::new(0xF2, 0xF7, 0xFB),
    text_secondary: Rgb::new(0x92, 0xA4, 0xBA),
    text_tertiary: Rgb::new(0x63, 0x75, 0x8C),
    accent: Rgb::new(0x7A, 0xA2, 0xFF),
    accent_start: Rgb::new(0x63, 0xE6, 0xC8),
    accent_end: Rgb::new(0x7A, 0xA2, 0xFF),
    on_accent: Rgb::new(0x07, 0x10, 0x18),
    danger: Rgb::new(0xFF, 0x7B, 0x8A),
    purple: Rgb::new(0x9B, 0x8C, 0xFF),
    amber: Rgb::new(0xFF, 0xCC, 0x86),
    code_bg: Rgb::new(0x07, 0x0C, 0x16),
    code_text: Rgb::new(0xBF, 0xDB, 0xFF),
    input_bg: Rgb::new(0x0C, 0x14, 0x24),
    code_key: Rgb::new(0x7A, 0xA2, 0xFF),
    code_str: Rgb::new(0xFF, 0xCC, 0x86),
    code_brace: Rgb::new(0x92, 0xA4, 0xBA),
    code_num: Rgb::new(0x9B, 0x8C, 0xFF),
};

pub fn get_spec(theme_mode: &str) -> PaletteSpec {
    if theme_mode.eq_ignore_ascii_case("Light") {
        LIGHT_SPEC
    } else if theme_mode.eq_ignore_ascii_case("Aurora") {
        AURORA_SPEC
    } else if theme_mode.eq_ignore_ascii_case("Sunset") {
        SUNSET_SPEC
    } else if theme_mode.eq_ignore_ascii_case("Ocean") {
        OCEAN_SPEC
    } else {
        DARK_SPEC
    }
}

pub fn is_light_theme(theme_mode: &str) -> bool {
    theme_mode.eq_ignore_ascii_case("Light")
}

/// 0% transparency = 1.0 fully opaque; prevent bogus <= 0.001 values from clamping to 0.15 (85% transparency)
pub fn normalize_window_opacity(raw: f64) -> f64 {
    if !raw.is_finite() || raw <= 0.001 {
        1.0
    } else {
        raw.clamp(0.15, 1.0)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ComputedAlphas {
    pub canvas_alpha: u8,
    pub header_alpha: u8,
    pub card_alpha: u8,
}

pub fn compute_alphas(backdrop_material: &str, raw_opacity: f64) -> ComputedAlphas {
    let op = normalize_window_opacity(raw_opacity);
    let is_mica = backdrop_material.eq_ignore_ascii_case("Mica");
    let is_acrylic = backdrop_material.eq_ignore_ascii_case("Acrylic");

    if is_mica || is_acrylic {
        let base_alpha = (op * 255.0).round() as i32;
        let canvas_a = if is_acrylic {
            (base_alpha - 60).clamp(38, 255) as u8
        } else {
            (base_alpha - 25).clamp(72, 255) as u8
        };
        let header_a = (canvas_a as i32 + 24).clamp(64, 255) as u8;
        let card_a = (canvas_a as i32 + 42).clamp(118, 255) as u8;
        ComputedAlphas {
            canvas_alpha: canvas_a,
            header_alpha: header_a,
            card_alpha: card_a,
        }
    } else {
        let canvas_a = (op * 255.0).round().clamp(38.0, 255.0) as u8;
        let header_a = ((op * 0.96).min(1.0) * 255.0).round().clamp(45.0, 255.0) as u8;
        let card_a = ((op + 0.08).min(1.0) * 255.0).round().clamp(96.0, 255.0) as u8;
        ComputedAlphas {
            canvas_alpha: canvas_a,
            header_alpha: header_a,
            card_alpha: card_a,
        }
    }
}
