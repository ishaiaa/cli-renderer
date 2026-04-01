#[derive(Clone, Copy, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}


#[allow(non_upper_case_globals)]
impl Color {
    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    const Black: Self = Self { r: 0, g: 0, b: 0 };

    const DarkRed: Self = Self { r: 128, g: 0, b: 0 };
    const DarkGreen: Self = Self { r: 0, g: 128, b: 0 };
    const DarkYellow: Self = Self { r: 128, g: 128, b: 0 };
    const DarkBlue: Self = Self { r: 0, g: 0, b: 128 };
    const DarkMagenta: Self = Self { r: 128, g: 0, b: 128 };
    const DarkCyan: Self = Self { r: 0, g: 128, b: 128 };

    const Grey: Self = Self { r: 192, g: 192, b: 192 };
    const DarkGrey: Self = Self { r: 128, g: 128, b: 128 };

    const Red: Self = Self { r: 255, g: 0, b: 0 };
    const Green: Self = Self { r: 0, g: 255, b: 0 };
    const Yellow: Self = Self { r: 255, g: 255, b: 0 };
    const Blue: Self = Self { r: 0, g: 0, b: 255 };
    const Magenta: Self = Self { r: 255, g: 0, b: 255 };
    const Cyan: Self = Self { r: 0, g: 255, b: 255 };

    const White: Self = Self { r: 255, g: 255, b: 255 };
}