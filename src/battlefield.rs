use ratatui::style::Color;

use crate::weapon::Element;

/// The four selectable arenas.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Battlefield {
    Lava,
    Island,
    Sea,
    Clouds,
}

pub const BATTLEFIELDS: [Battlefield; 4] = [
    Battlefield::Lava,
    Battlefield::Island,
    Battlefield::Sea,
    Battlefield::Clouds,
];

impl Battlefield {
    pub fn name(self) -> &'static str {
        match self {
            Battlefield::Lava => "Lava",
            Battlefield::Island => "Island",
            Battlefield::Sea => "Sea",
            Battlefield::Clouds => "Clouds",
        }
    }

    /// The element the arena is aligned with.
    pub fn element(self) -> Element {
        match self {
            Battlefield::Lava => Element::Fire,
            Battlefield::Island => Element::Earth,
            Battlefield::Sea => Element::Water,
            Battlefield::Clouds => Element::Air,
        }
    }

    pub fn color(self) -> Color {
        match self {
            Battlefield::Lava => Color::Rgb(230, 90, 30),
            Battlefield::Island => Color::Rgb(120, 150, 80),
            Battlefield::Sea => Color::LightBlue,
            Battlefield::Clouds => Color::Gray,
        }
    }

    /// Multiplier applied to an element's passive on this field.
    /// `0.0` means the passive is completely disabled.
    pub fn passive_power(self, element: Element) -> f32 {
        let field = self.element();
        if element == field {
            1.5
        } else if self == Battlefield::Lava && element == Element::Water {
            // Explicit rule from the design document.
            0.0
        } else if field.strengths().contains(&element) {
            // The field suppresses elements it is strong against.
            0.5
        } else {
            1.0
        }
    }

    /// Human readable note about how the field treats one element.
    pub fn element_note(self, element: Element) -> &'static str {
        let field = self.element();
        if element == field {
            "Field boost: passive empowered"
        } else if self == Battlefield::Lava && element == Element::Water {
            "Field penalty: passive disabled"
        } else if field.strengths().contains(&element) {
            "Field penalty: passive weakened"
        } else {
            "No field effect"
        }
    }

    pub fn hazard_summary(self) -> &'static str {
        match self {
            Battlefield::Lava => "Avoid the orange lava pools. Fire is safe.",
            Battlefield::Island => "Avoid the blue water at the edges. Water is safe.",
            Battlefield::Sea => "Keep jumping to stay afloat. Water floats freely.",
            Battlefield::Clouds => "Stay on platforms. Air can walk on gaps.",
        }
    }
}
