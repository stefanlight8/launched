use iced::{
    Color,
    border::{Radius, radius},
    color,
    theme::{Base, Mode, Palette, Style},
};

pub struct Theme {
    pub background: Color,
    pub primary: Color,
    pub text: Color,
    pub information: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub radius: Radius,
}

impl Base for Theme {
    fn base(&self) -> Style {
        Style {
            background_color: self.background,
            text_color: self.text,
        }
    }

    fn default(_: Mode) -> Self {
        Self {
            background: color!(0x151515),
            primary: color!(0xFF7100),
            text: color!(0xFFFFFF),
            information: color!(0x0A8BD6),
            success: color!(0x029E4C),
            warning: color!(0xFFB000),
            danger: color!(0xFF0000),
            radius: radius(3),
        }
    }

    fn mode(&self) -> Mode {
        Mode::Dark
    }

    fn name(&self) -> &str {
        "Frontier"
    }

    fn palette(&self) -> Option<Palette> {
        Some(Palette {
            background: self.background,
            text: self.text,
            primary: self.primary,
            success: self.success,
            warning: self.warning,
            danger: self.danger,
        })
    }
}
