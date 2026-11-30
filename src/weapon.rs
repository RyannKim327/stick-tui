use ratatui::style::Color;

/// The six sword elements (also the character base).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Element {
    Lightning,
    Fire,
    Earth,
    Air,
    Water,
    Nature,
}

pub const ELEMENTS: [Element; 6] = [
    Element::Lightning,
    Element::Fire,
    Element::Earth,
    Element::Air,
    Element::Water,
    Element::Nature,
];

/// How an element fares against another element.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Matchup {
    Strong,
    Weak,
    Neutral,
}

/// Base (level 1, no size upgrades) numbers for a sword.
#[derive(Clone, Copy, Debug)]
pub struct WeaponStats {
    pub damage: f32,
    pub range: f32,
    pub attack_interval: f32,
    pub crit: f32,
    pub block: f32,
    pub move_speed: f32,
}

impl Element {
    pub fn name(self) -> &'static str {
        match self {
            Element::Lightning => "Lightning",
            Element::Fire => "Fire",
            Element::Earth => "Earth",
            Element::Air => "Air",
            Element::Water => "Water",
            Element::Nature => "Nature",
        }
    }

    /// Character/sword colour as required by the design document.
    pub fn color(self) -> Color {
        match self {
            Element::Fire => Color::Red,
            Element::Water => Color::LightBlue,
            Element::Nature => Color::Green,
            Element::Earth => Color::Rgb(166, 108, 58),
            Element::Air => Color::White,
            Element::Lightning => Color::LightMagenta,
        }
    }

    /// A dimmer variant used for trails and secondary decoration.
    pub fn dim(self) -> Color {
        match self {
            Element::Fire => Color::Rgb(120, 30, 30),
            Element::Water => Color::Rgb(60, 110, 140),
            Element::Nature => Color::Rgb(40, 100, 40),
            Element::Earth => Color::Rgb(90, 60, 30),
            Element::Air => Color::Gray,
            Element::Lightning => Color::Rgb(110, 80, 150),
        }
    }

    pub fn base_stats(self) -> WeaponStats {
        match self {
            Element::Lightning => WeaponStats {
                damage: 8.0,
                range: 7.2,
                attack_interval: 0.42,
                crit: 0.05,
                block: 0.55,
                move_speed: 27.0,
            },
            Element::Fire => WeaponStats {
                damage: 9.0,
                range: 6.6,
                attack_interval: 0.48,
                crit: 0.08,
                block: 0.50,
                move_speed: 25.0,
            },
            Element::Earth => WeaponStats {
                damage: 11.5,
                range: 6.2,
                attack_interval: 0.66,
                crit: 0.05,
                block: 0.62,
                move_speed: 21.0,
            },
            Element::Air => WeaponStats {
                damage: 6.2,
                range: 10.5,
                attack_interval: 0.34,
                crit: 0.07,
                block: 0.45,
                move_speed: 32.0,
            },
            Element::Water => WeaponStats {
                damage: 8.2,
                range: 7.4,
                attack_interval: 0.50,
                crit: 0.05,
                block: 0.52,
                move_speed: 26.0,
            },
            Element::Nature => WeaponStats {
                damage: 8.0,
                range: 8.2,
                attack_interval: 0.50,
                crit: 0.06,
                block: 0.66,
                move_speed: 24.0,
            },
        }
    }

    pub fn strengths(self) -> &'static [Element] {
        match self {
            Element::Lightning => &[Element::Fire, Element::Water],
            Element::Fire => &[Element::Nature, Element::Air],
            Element::Earth => &[Element::Water],
            Element::Air => &[Element::Water, Element::Earth],
            Element::Water => &[Element::Fire],
            Element::Nature => &[Element::Water, Element::Earth],
        }
    }

    pub fn weaknesses(self) -> &'static [Element] {
        match self {
            Element::Lightning => &[Element::Earth, Element::Nature],
            Element::Fire => &[Element::Water, Element::Earth],
            Element::Earth => &[Element::Air, Element::Nature, Element::Fire],
            Element::Air => &[Element::Nature, Element::Fire],
            Element::Water => &[Element::Lightning, Element::Earth, Element::Nature],
            Element::Nature => &[Element::Fire, Element::Lightning],
        }
    }

    pub fn matchup_against(self, other: Element) -> Matchup {
        if self.strengths().contains(&other) {
            Matchup::Strong
        } else if self.weaknesses().contains(&other) {
            Matchup::Weak
        } else {
            Matchup::Neutral
        }
    }

    /// Short description of the passive, shown in the selection menu.
    pub fn passive(self) -> &'static str {
        match self {
            Element::Lightning => {
                "Every 10th hit calls a paralysing bolt. 5% crit. Punishes Water \
                 and chains through Nature at long range."
            }
            Element::Fire => {
                "Ignites for 1.5s: burn damage, weakened defence and crit \
                 windows while the foe burns."
            }
            Element::Earth => {
                "Hits cause quakes that root the foe. Water foes are frozen in \
                 mud. Nature is immune."
            }
            Element::Air => {
                "Long reach with a weak tip, but a razor edge up close. Freezes \
                 Water, and Fire burns it at range."
            }
            Element::Water => {
                "Summons a 3s tsunami that can deal up to 30% of a foe's HP. \
                 Lightning strikes it back."
            }
            Element::Nature => {
                "Sharpened long reach and the strongest guard, unless Fire dries \
                 it out. Immune to Earth tremors."
            }
        }
    }
}
