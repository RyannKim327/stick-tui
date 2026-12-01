use rand::Rng;

use crate::weapon::{ELEMENTS, Element, WeaponStats};

pub const WEAPON_MAX_HP: i32 = 100;
const NORMAL_DROP_MIN: f32 = 0.30;
const NORMAL_DROP_MAX: f32 = 0.45;
const LOW_HP_THRESHOLD: f32 = 0.15;
const WIN_GAIN_MAX: f32 = 0.30;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UpgradeKind {
    Longer,
    Wider,
}

impl UpgradeKind {
    pub fn label(self) -> &'static str {
        match self {
            UpgradeKind::Longer => "The blade grew longer (more reach).",
            UpgradeKind::Wider => "The blade grew wider (more crit, but heavier).",
        }
    }
}

/// Persistent state of one sword/character, kept for the whole session.
#[derive(Clone, Copy, Debug)]
pub struct WeaponProgress {
    pub hp: i32,
    pub level: u32,
    pub length_bonus: f32,
    pub width_bonus: f32,
}

impl Default for WeaponProgress {
    fn default() -> Self {
        Self {
            hp: WEAPON_MAX_HP,
            level: 1,
            length_bonus: 0.0,
            width_bonus: 0.0,
        }
    }
}

impl WeaponProgress {
    pub fn is_broken(&self) -> bool {
        self.hp <= 0
    }

    pub fn hp_fraction(&self) -> f32 {
        (self.hp as f32 / WEAPON_MAX_HP as f32).clamp(0.0, 1.0)
    }

    /// Attack speed starts at 100 and drops by 5 per level gained, floored at 25.
    pub fn attack_speed(&self) -> f32 {
        let lost = (self.level.saturating_sub(1) as f32) * 5.0;
        (100.0 - lost).max(25.0)
    }

    /// Converts the persistent sword into in-battle stats.
    pub fn stats(&self, element: Element) -> WeaponStats {
        let mut s = element.base_stats();
        // Longer blades reach further. Wider blades crit more, but both make
        // the sword heavier and therefore slower to swing.
        let heaviness = 1.0 + (self.length_bonus + self.width_bonus) * 0.25;
        s.range *= 1.0 + self.length_bonus;
        s.crit += self.width_bonus * 0.10;
        // Attack speed 100 = 0.28s interval, 25 = 0.85s interval.
        let speed = self.attack_speed();
        s.attack_interval = (1.15 - (speed / 100.0) * 0.87) * heaviness;
        s
    }
}

/// The outcome of updating a sword after a fight.
#[derive(Clone, Copy, Debug)]
pub struct Upkeep {
    pub old_hp: i32,
    pub new_hp: i32,
    pub old_level: u32,
    pub new_level: u32,
    pub upgrade: Option<UpgradeKind>,
    pub broken: bool,
}

impl Upkeep {
    pub fn hp_delta(&self) -> i32 {
        self.new_hp - self.old_hp
    }
}

pub struct Roster {
    entries: [WeaponProgress; 6],
}

impl Default for Roster {
    fn default() -> Self {
        Self {
            entries: [WeaponProgress::default(); 6],
        }
    }
}

impl Roster {
    fn index(element: Element) -> usize {
        ELEMENTS
            .iter()
            .position(|e| *e == element)
            .expect("element must be in the roster")
    }

    pub fn get(&self, element: Element) -> &WeaponProgress {
        &self.entries[Self::index(element)]
    }

    fn get_mut(&mut self, element: Element) -> &mut WeaponProgress {
        let i = Self::index(element);
        &mut self.entries[i]
    }

    pub fn is_broken(&self, element: Element) -> bool {
        self.get(element).is_broken()
    }

    /// Apply the post-battle result. `won` is true when the player won.
    pub fn settle(&mut self, element: Element, won: bool) -> Upkeep {
        let mut rng = rand::rng();
        let entry = self.get_mut(element);
        let old_hp = entry.hp;
        let old_level = entry.level;

        if won {
            // Winning lets the sword recover up to 30% of its current HP.
            // It always recovers at least a little, and levels up.
            let max_gain = (entry.hp as f32 * WIN_GAIN_MAX).ceil() as i32;
            let gain = if max_gain > 0 {
                rng.random_range(1..=max_gain)
            } else {
                1
            };
            entry.hp = (entry.hp + gain).min(WEAPON_MAX_HP);
            entry.level += 1;

            let upgrade = if entry.level % 5 == 0 {
                if rng.random_bool(0.5) {
                    entry.length_bonus += 0.12;
                    Some(UpgradeKind::Longer)
                } else {
                    entry.width_bonus += 0.12;
                    Some(UpgradeKind::Wider)
                }
            } else {
                None
            };

            Upkeep {
                old_hp,
                new_hp: entry.hp,
                old_level,
                new_level: entry.level,
                upgrade,
                broken: entry.is_broken(),
            }
        } else {
            // Losing damages the sword. Above 15% it loses at least 30% of
            // total durability; below 15% it only chips for 3-5 HP.
            let loss = if (entry.hp as f32) > WEAPON_MAX_HP as f32 * LOW_HP_THRESHOLD {
                let min = (WEAPON_MAX_HP as f32 * NORMAL_DROP_MIN).round() as i32;
                let max = (WEAPON_MAX_HP as f32 * NORMAL_DROP_MAX).round() as i32;
                rng.random_range(min..=max)
            } else {
                rng.random_range(3..=5)
            };
            entry.hp = (entry.hp - loss).max(0);

            Upkeep {
                old_hp,
                new_hp: entry.hp,
                old_level,
                new_level: entry.level,
                upgrade: None,
                broken: entry.is_broken(),
            }
        }
    }
}
