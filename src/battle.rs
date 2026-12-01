use rand::Rng;
use ratatui::style::Color;

use crate::battlefield::Battlefield;
use crate::weapon::{Element, Matchup, WeaponStats};

pub const WORLD_W: f32 = 100.0;
pub const WORLD_H: f32 = 40.0;
pub const GROUND_Y: f32 = 6.0;
pub const BATTLE_TIME_LIMIT: f32 = 90.0;

const GRAVITY: f32 = 60.0;
const JUMP_VELOCITY: f32 = 26.0;
const MAX_HP: f32 = 500.0;
const CLOUD_PLATFORMS: [(f32, f32); 3] = [(6.0, 34.0), (40.0, 60.0), (66.0, 94.0)];
pub const LAVA_POOLS: [(f32, f32); 2] = [(25.0, 40.0), (60.0, 75.0)];

#[derive(Clone, Copy, Default)]
pub struct InputState {
    pub left: bool,
    pub right: bool,
    pub down: bool,
    pub jump: bool,
    pub attack: bool,
    pub block: bool,
}

#[derive(Clone, Copy)]
pub struct Fighter {
    pub element: Element,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub stats: WeaponStats,
    pub block: bool,
    pub grounded: bool,
    pub attack_cd: f32,
    pub attack_anim: f32,
    pub stun: f32,
    pub burn: f32,
    pub burn_tick: f32,
    pub hits: u32,
    pub tsunami: f32,
    pub tsunami_accum: f32,
    pub drown: f32,
    pub alive: bool,
}

impl Fighter {
    fn new(element: Element, stats: WeaponStats, x: f32, is_player: bool) -> Self {
        Self {
            element,
            x,
            y: GROUND_Y,
            vx: 0.0,
            vy: 0.0,
            facing: if is_player { 1.0 } else { -1.0 },
            hp: MAX_HP,
            max_hp: MAX_HP,
            stats,
            block: false,
            grounded: true,
            attack_cd: 0.0,
            attack_anim: 0.0,
            stun: 0.0,
            burn: 0.0,
            burn_tick: 0.0,
            hits: 0,
            tsunami: 0.0,
            tsunami_accum: 0.0,
            drown: 0.0,
            alive: true,
        }
    }

    pub fn hp_fraction(&self) -> f32 {
        (self.hp / self.max_hp).clamp(0.0, 1.0)
    }
}

pub struct Floater {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub life: f32,
    pub color: Color,
}

#[derive(Clone, Copy, Debug)]
pub struct LavaParticle {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub life: f32,
    pub size: f32,
}

struct Ai {
    jump_timer: f32,
}

pub struct Battle {
    pub p1: Fighter,
    pub p2: Fighter,
    pub field: Battlefield,
    pub time: f32,
    pub log: Vec<String>,
    pub floats: Vec<Floater>,
    pub lava_particles: Vec<LavaParticle>,
    pub finished: bool,
    pub winner: Option<usize>,
    ai: Ai,
}

impl Battle {
    pub fn new(
        player: Element,
        player_stats: WeaponStats,
        foe: Element,
        foe_stats: WeaponStats,
        field: Battlefield,
    ) -> Self {
        let mut battle = Self {
            p1: Fighter::new(player, player_stats, 30.0, true),
            p2: Fighter::new(foe, foe_stats, 70.0, false),
            field,
            time: 0.0,
            log: Vec::new(),
            floats: Vec::new(),
            lava_particles: Vec::new(),
            finished: false,
            winner: None,
            ai: Ai { jump_timer: 0.0 },
        };
        battle.log(format!(
            "{} vs {} on {}!",
            player.name(),
            foe.name(),
            field.name()
        ));
        battle.log(format!(
            "{} sword: {}",
            player.name(),
            field.element_note(player)
        ));
        battle.log(field.hazard_summary().to_string());
        battle
    }

    fn fighter(&self, i: usize) -> &Fighter {
        if i == 0 { &self.p1 } else { &self.p2 }
    }

    fn fighter_mut(&mut self, i: usize) -> &mut Fighter {
        if i == 0 { &mut self.p1 } else { &mut self.p2 }
    }

    pub fn log(&mut self, msg: String) {
        self.log.push(msg);
        if self.log.len() > 7 {
            self.log.remove(0);
        }
    }

    fn spawn_float(&mut self, text: String, x: f32, y: f32, color: Color) {
        self.floats.push(Floater {
            text,
            x,
            y,
            life: 0.9,
            color,
        });
    }

    pub fn update(&mut self, dt: f32, input: &InputState) {
        let dt = dt.clamp(0.0, 0.05);

        // Age floating combat text even after the fight ends.
        for f in &mut self.floats {
            f.life -= dt;
            f.y += dt * 6.0;
        }
        self.floats.retain(|f| f.life > 0.0);

        self.update_lava(dt);

        if self.finished {
            return;
        }

        self.time += dt;

        let ai_input = self.ai_input(dt);
        self.step_fighter(0, dt, input);
        self.step_fighter(1, dt, &ai_input);
        self.check_end();
        self.check_timeout();
    }

    fn step_fighter(&mut self, i: usize, dt: f32, input: &InputState) {
        let opp = *self.fighter(1 - i);
        let field = self.field;
        let mut f = *self.fighter(i);

        f.attack_cd = (f.attack_cd - dt).max(0.0);
        f.attack_anim = (f.attack_anim - dt).max(0.0);
        f.stun = (f.stun - dt).max(0.0);

        // Burn damage-over-time (cannot bring the foe below 1% HP).
        if f.burn > 0.0 {
            f.burn_tick -= dt;
            if f.burn_tick <= 0.0 {
                f.burn_tick = 0.25;
                let floor = f.max_hp * 0.01;
                if f.hp > floor {
                    f.hp = (f.hp - 1.5).max(floor);
                }
            }
            f.burn = (f.burn - dt).max(0.0);
        }

        // Tsunami wash on the target, capped at 30% of max HP in total.
        if f.tsunami > 0.0 {
            let per_sec = f.max_hp * 0.30 / 3.0;
            let cap = f.max_hp * 0.30 - f.tsunami_accum;
            let dmg = (per_sec * dt).min(cap.max(0.0));
            f.tsunami_accum += dmg;
            f.hp = (f.hp - dmg).max(0.0);
            f.tsunami = (f.tsunami - dt).max(0.0);
        }

        // Face the opponent (makes blocking always face incoming attacks).
        f.facing = if opp.x >= f.x { 1.0 } else { -1.0 };

        let can_act = f.alive && f.stun <= 0.0;
        if can_act {
            let mut dir = 0.0;
            if input.left {
                dir -= 1.0;
            }
            if input.right {
                dir += 1.0;
            }
            f.vx = dir * f.stats.move_speed;

            if input.jump && f.grounded {
                f.vy = JUMP_VELOCITY;
                f.grounded = false;
            }
            if input.down && !f.grounded {
                f.vy -= 40.0 * dt;
            }

            f.block = input.block && f.attack_anim <= 0.0 && f.grounded;
        } else {
            f.vx = 0.0;
            f.block = false;
        }

        // Physics.
        f.vy -= GRAVITY * dt;
        f.x = (f.x + f.vx * dt).clamp(4.0, WORLD_W - 4.0);
        f.y += f.vy * dt;

        let solid = solid_at(field, f.x, f.element);
        if f.y <= GROUND_Y && solid {
            f.y = GROUND_Y;
            if f.vy < 0.0 {
                f.vy = 0.0;
            }
            f.grounded = true;
        } else {
            f.grounded = false;
        }

        // Fell through the clouds.
        if f.y < -6.0 {
            f.hp = 0.0;
            f.alive = false;
        }

        // Arena hazards.
        if !f.alive {
            // keep as-is
        } else if f.grounded {
            match field {
                Battlefield::Lava => {
                    if f.element != Element::Fire && in_lava(f.x) {
                        f.hp = (f.hp - 11.0 * dt).max(0.0);
                        f.burn = f.burn.max(0.4);
                    }
                }
                Battlefield::Island => {
                    if f.element != Element::Water && (f.x < 8.0 || f.x > 92.0) {
                        f.hp = (f.hp - 9.0 * dt).max(0.0);
                    }
                }
                Battlefield::Sea => {
                    if f.element != Element::Water {
                        f.drown += dt;
                        if f.drown > 0.5 {
                            f.hp = (f.hp - 8.0 * dt).max(0.0);
                        }
                    }
                }
                Battlefield::Clouds => {}
            }
        } else if field == Battlefield::Sea {
            f.drown = 0.0;
        }

        if f.hp > 0.0 && f.hp < f.max_hp {
            f.alive = true;
        }
        if f.hp <= 0.0 {
            f.alive = false;
        }

        *self.fighter_mut(i) = f;

        if can_act && input.attack && f.attack_cd <= 0.0 && f.attack_anim <= 0.0 {
            self.try_attack(i);
        }
    }

    fn try_attack(&mut self, ai: usize) {
        let a = *self.fighter(ai);
        if !a.alive || a.stun > 0.0 || a.attack_cd > 0.0 || a.attack_anim > 0.0 {
            return;
        }
        {
            let f = self.fighter_mut(ai);
            f.attack_cd = f.stats.attack_interval;
            f.attack_anim = 0.16;
            f.block = false;
        }

        let di = 1 - ai;
        let d = *self.fighter(di);
        let dx = d.x - a.x;
        let dy = (d.y - a.y).abs();
        let dist = dx.abs();

        let mut range = a.stats.range;
        // Lightning chains energy to Nature even at long range.
        if a.element == Element::Lightning && d.element == Element::Nature {
            range += 6.0;
        }
        // Fire reaches farther against Air and can burn it at range.
        if a.element == Element::Fire && d.element == Element::Air {
            range += 4.0;
        }

        if dist <= range && dy <= 11.0 {
            self.resolve_hit(ai, di);
        }
    }

    fn resolve_hit(&mut self, ai: usize, di: usize) {
        let mut rng = rand::rng();
        let field = self.field;
        let a = *self.fighter(ai);
        let d = *self.fighter(di);
        let power = field.passive_power(a.element);
        let dist = (d.x - a.x).abs();

        let mut dmg = a.stats.damage;
        let mut note: Option<&'static str> = None;

        match a.element {
            Element::Air => {
                if dist <= 5.5 {
                    dmg *= 1.4;
                } else {
                    dmg *= 0.8;
                }
            }
            Element::Nature => {
                if d.element == Element::Fire {
                    dmg *= 0.7;
                    note = Some("dried out by fire");
                } else if dist > 8.0 {
                    dmg *= 1.25;
                }
            }
            _ => {}
        }

        // Crit chance: base + weakness punishment + burning target bonus.
        let mut crit_chance = a.stats.crit;
        if a.element.matchup_against(d.element) == Matchup::Strong {
            crit_chance += 0.25;
        }
        if a.element == Element::Fire && d.burn > 0.0 {
            crit_chance += 0.10;
        }
        let crit = rng.random::<f32>() < crit_chance;

        // Blocking (strengths strengthen the guard, Nature guards best).
        let blocking = d.block && d.stun <= 0.0 && d.attack_anim <= 0.0;
        let mut knock = if crit { 14.0 } else { 9.0 };
        if a.element == Element::Earth {
            knock += 2.5;
        }
        if blocking {
            let mut reduction = d.stats.block;
            if d.element.matchup_against(a.element) == Matchup::Strong {
                reduction += 0.20;
            }
            if d.element == Element::Nature {
                reduction += 0.08;
            }
            if d.burn > 0.0 {
                reduction -= 0.20;
            }
            reduction = reduction.clamp(0.05, 0.95);
            dmg *= 1.0 - reduction;
            knock *= 0.35;
        }
        if crit {
            dmg *= 1.75;
        }
        dmg = dmg.max(0.5);

        let knock_dir = if (d.x - a.x).abs() < 0.1 {
            a.facing.signum()
        } else {
            (d.x - a.x).signum()
        };
        let hitstun = if blocking { 0.08 } else { 0.18 };

        {
            let d = self.fighter_mut(di);
            d.hp = (d.hp - dmg).max(0.0);
            d.vx = knock_dir * knock;
            d.vy = d.vy.max(3.0);
            d.stun = d.stun.max(hitstun);
        }
        {
            let a = self.fighter_mut(ai);
            a.hits += 1;
        }

        let col = if crit {
            Color::Yellow
        } else if blocking {
            Color::Gray
        } else {
            Color::White
        };
        self.spawn_float(
            format!("{:.0}{}", dmg.ceil(), if crit { "!" } else { "" }),
            d.x,
            d.y + 11.0,
            col,
        );

        let aname = a.element.name();
        let dname = d.element.name();
        let mut msg = if crit {
            format!("{aname} lands a CRIT for {:.0}!", dmg.ceil())
        } else if blocking {
            format!("{dname} blocks; {aname} chips {:.0}.", dmg.ceil())
        } else {
            format!("{aname} hits {dname} for {:.0}.", dmg.ceil())
        };
        if let Some(n) = note {
            msg.push_str(&format!(" ({n})"));
        }
        self.log(msg);

        // ---------- on-hit passives ----------
        self.fire_passive(ai, di, power);
        self.earth_passive(ai, di, power, &mut rng);
        self.water_passive(ai, di, power);
        self.lightning_passive(ai, di, power, &mut rng);
        self.air_passive(ai, di, power, dist, &mut rng);

        // ---------- strike-back reactions ----------
        if a.element == Element::Water && d.element == Element::Lightning && power > 0.0 {
            let back = (a.stats.damage * 0.6).max(2.0);
            let ax = self.fighter(ai).x;
            let ay = self.fighter(ai).y;
            {
                let a = self.fighter_mut(ai);
                a.hp = (a.hp - back).max(0.0);
            }
            self.spawn_float(
                format!("ZAP {:.0}", back.ceil()),
                ax,
                ay + 13.0,
                Color::LightMagenta,
            );
            self.log("The storm strikes back at the water sword!".into());
        }
        if a.element == Element::Lightning
            && d.element == Element::Water
            && power > 0.0
            && rng.random::<f32>() < 0.35
        {
            let dx = self.fighter(di).x;
            let dy = self.fighter(di).y;
            {
                let d = self.fighter_mut(di);
                d.hp = (d.hp - 3.0).max(0.0);
            }
            self.spawn_float("ARC".into(), dx, dy + 13.0, Color::LightCyan);
            self.log("The bolt arcs through the water!".into());
        }
    }

    fn fire_passive(&mut self, ai: usize, di: usize, power: f32) {
        if self.fighter(ai).element != Element::Fire || power <= 0.0 {
            return;
        }
        let dname = self.fighter(di).element.name();
        let dx = self.fighter(di).x;
        let dy = self.fighter(di).y;
        {
            let d = self.fighter_mut(di);
            d.burn = d.burn.max(1.5 * power.min(1.5));
            d.burn_tick = 0.0;
        }
        self.spawn_float("BURN".into(), dx, dy + 13.0, Color::Red);
        self.log(format!("{dname} is set ablaze!"));
    }

    fn earth_passive(&mut self, ai: usize, di: usize, power: f32, rng: &mut impl Rng) {
        if self.fighter(ai).element != Element::Earth || power <= 0.0 {
            return;
        }
        let d = *self.fighter(di);
        if d.element == Element::Nature {
            self.log("Nature stands firm against the quake.".into());
        } else if d.element == Element::Water {
            {
                let d = self.fighter_mut(di);
                d.stun = d.stun.max(1.25 * power.min(1.5));
            }
            self.spawn_float("MUD!".into(), d.x, d.y + 13.0, Color::Rgb(150, 110, 60));
            self.log(format!("Mud freezes {} in place!", d.element.name()));
        } else if rng.random::<f32>() < 0.35 * power.min(1.5) {
            {
                let d = self.fighter_mut(di);
                d.stun = d.stun.max(0.7);
            }
            self.spawn_float("QUAKE".into(), d.x, d.y + 13.0, Color::Rgb(166, 108, 58));
            self.log(format!("The quake roots {}!", d.element.name()));
        }
    }

    fn water_passive(&mut self, ai: usize, di: usize, power: f32) {
        if self.fighter(ai).element != Element::Water || power <= 0.0 {
            return;
        }
        let hits = self.fighter(ai).hits;
        if hits > 0 && hits % 4 == 0 {
            let d = *self.fighter(di);
            if d.tsunami <= 0.0 {
                {
                    let d = self.fighter_mut(di);
                    d.tsunami = 3.0;
                    d.tsunami_accum = 0.0;
                }
                self.spawn_float("TSUNAMI!".into(), d.x, d.y + 13.0, Color::LightBlue);
                self.log("A tsunami crashes over the arena!".into());
            }
        }
    }

    fn lightning_passive(&mut self, ai: usize, di: usize, power: f32, rng: &mut impl Rng) {
        if self.fighter(ai).element != Element::Lightning || power <= 0.0 {
            return;
        }
        let hits = self.fighter(ai).hits;
        if hits == 0 || hits % 10 != 0 {
            return;
        }
        let a = *self.fighter(ai);
        let d = *self.fighter(di);
        let bolt = (a.stats.damage * 2.5 * power.min(1.5)).max(5.0);
        let paralyze = rng.random::<f32>() < 0.6 * power.min(1.5);
        {
            let d = self.fighter_mut(di);
            d.hp = (d.hp - bolt).max(0.0);
            if paralyze {
                d.stun = d.stun.max(1.5);
            }
        }
        self.spawn_float(
            format!("BOLT {:.0}", bolt.ceil()),
            d.x,
            d.y + 15.0,
            Color::LightMagenta,
        );
        let suffix = if paralyze {
            " and paralyses them!"
        } else {
            "!"
        };
        self.log(format!(
            "Lightning calls down a bolt on {}{suffix}",
            d.element.name()
        ));
    }

    fn air_passive(&mut self, ai: usize, di: usize, power: f32, dist: f32, rng: &mut impl Rng) {
        let a = *self.fighter(ai);
        let d = *self.fighter(di);

        // Air freezes water foes.
        if a.element == Element::Air
            && d.element == Element::Water
            && power > 0.0
            && rng.random::<f32>() < 0.4 * power.min(1.5)
        {
            {
                let d = self.fighter_mut(di);
                d.stun = d.stun.max(1.0);
            }
            self.spawn_float("FROZEN".into(), d.x, d.y + 13.0, Color::LightCyan);
            self.log(format!("The wind freezes {}!", d.element.name()));
        }

        // Fire catches Air at long range.
        if a.element == Element::Fire && d.element == Element::Air && dist > 8.0 {
            {
                let d = self.fighter_mut(di);
                d.burn = d.burn.max(1.5);
                d.burn_tick = 0.0;
            }
            self.log("Fire licks through the air at long range!".into());
        }
    }

    fn ai_input(&mut self, dt: f32) -> InputState {
        let mut input = InputState::default();
        if self.finished {
            return input;
        }
        let ai = *self.fighter(1);
        let opp = *self.fighter(0);
        if !ai.alive || ai.stun > 0.0 {
            return input;
        }

        self.ai.jump_timer = (self.ai.jump_timer - dt).max(0.0);
        let dx = opp.x - ai.x;
        let dist = dx.abs();
        let in_range = dist <= ai.stats.range * 0.95;

        let mut dir = 0.0;
        if !in_range {
            dir = dx.signum();
        }

        if let Some(escape) = self.avoid_hazard(&ai) {
            dir = escape;
        }

        if dir < 0.0 {
            input.left = true;
        } else if dir > 0.0 {
            input.right = true;
        }

        let mut rng = rand::rng();

        // Guard against incoming swings, and recover behind the guard while a
        // swing is on cooldown.
        let threatened = opp.attack_anim > 0.0 && dist < opp.stats.range + 2.5;
        let recovering = in_range && ai.attack_cd > 0.15;
        if (threatened || recovering) && rng.random::<f32>() < 0.45 {
            input.block = true;
        }

        // Attack when the foe is in reach and the swing is ready.
        if in_range && ai.attack_cd <= 0.0 && ai.attack_anim <= 0.0 {
            input.attack = true;
        }

        if ai.grounded && rng.random::<f32>() < 0.02 {
            input.jump = true;
        }
        // In the sea, keep hopping to stay afloat.
        if self.field == Battlefield::Sea && ai.element != Element::Water && ai.grounded {
            input.jump = true;
        }
        // In lava, leap molten pools instead of wading through them.
        if self.field == Battlefield::Lava
            && ai.element != Element::Fire
            && ai.grounded
            && self.ai.jump_timer <= 0.0
            && near_lava_edge(ai.x)
        {
            self.ai.jump_timer = 1.0;
            input.jump = true;
        }
        // In the clouds, hop across gaps.
        if self.field == Battlefield::Clouds
            && ai.element != Element::Air
            && ai.grounded
            && self.ai.jump_timer <= 0.0
        {
            self.ai.jump_timer = 0.8;
            input.jump = true;
        }

        input
    }

    fn avoid_hazard(&self, f: &Fighter) -> Option<f32> {
        match self.field {
            Battlefield::Lava => {
                // Crossing is handled by jumping; do not turn back at the edge.
                None
            }
            Battlefield::Island => {
                if f.element == Element::Water {
                    None
                } else if f.x < 12.0 {
                    Some(1.0)
                } else if f.x > 88.0 {
                    Some(-1.0)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    fn check_end(&mut self) {
        if self.finished {
            return;
        }
        self.p1.alive = self.p1.hp > 0.0 && self.p1.y >= -6.0;
        self.p2.alive = self.p2.hp > 0.0 && self.p2.y >= -6.0;
        if !self.p1.alive || !self.p2.alive {
            self.finished = true;
            self.winner = match (self.p1.alive, self.p2.alive) {
                (true, false) => Some(0),
                (false, true) => Some(1),
                _ => None,
            };
            match self.winner {
                Some(0) => self.log(format!("{} wins!", self.p1.element.name())),
                Some(1) => self.log(format!("{} wins!", self.p2.element.name())),
                _ => self.log("Both fighters fall. A draw!".into()),
            }
        }
    }

    fn check_timeout(&mut self) {
        if self.finished || self.time <= BATTLE_TIME_LIMIT {
            return;
        }
        self.finished = true;
        let p1 = self.p1.hp_fraction();
        let p2 = self.p2.hp_fraction();
        self.winner = if p1 > p2 {
            Some(0)
        } else if p2 > p1 {
            Some(1)
        } else {
            None
        };
        self.log("Time is up! The fresher fighter takes it.".into());
    }

    pub fn time_left(&self) -> f32 {
        (BATTLE_TIME_LIMIT - self.time).max(0.0)
    }

    fn update_lava(&mut self, dt: f32) {
        for p in &mut self.lava_particles {
            p.vy -= GRAVITY * dt;
            p.y += p.vy * dt;
            p.x += (self.time * 1.7 + p.y * 0.2).sin() * dt * 0.8;
            p.life -= dt;
        }
        self.lava_particles
            .retain(|p| p.life > 0.0 && p.y > GROUND_Y - 1.5);

        if self.field != Battlefield::Lava {
            return;
        }
        let mut rng = rand::rng();
        for (lo, hi) in LAVA_POOLS {
            let count = rng.random_range(1..=3);
            for _ in 0..count {
                self.lava_particles.push(LavaParticle {
                    x: rng.random_range(lo..hi),
                    y: GROUND_Y + rng.random_range(0.0..0.6),
                    vy: rng.random_range(10.0..22.0),
                    life: rng.random_range(0.35..0.9),
                    size: rng.random_range(0.35..0.9),
                });
            }
        }
    }

    pub fn player_won(&self) -> bool {
        self.winner == Some(0)
    }
}

pub fn lava_pools() -> &'static [(f32, f32)] {
    &LAVA_POOLS
}

fn in_lava(x: f32) -> bool {
    LAVA_POOLS.iter().any(|(lo, hi)| x > *lo && x < *hi)
}

fn near_lava_edge(x: f32) -> bool {
    LAVA_POOLS
        .iter()
        .any(|(lo, hi)| (x > *lo - 4.0 && x < *lo) || (x > *hi && x < *hi + 4.0))
}

pub fn cloud_platforms() -> &'static [(f32, f32)] {
    &CLOUD_PLATFORMS
}

pub fn solid_at(field: Battlefield, x: f32, element: Element) -> bool {
    match field {
        Battlefield::Lava | Battlefield::Island | Battlefield::Sea => true,
        Battlefield::Clouds => {
            element == Element::Air || CLOUD_PLATFORMS.iter().any(|(lo, hi)| x >= *lo && x <= *hi)
        }
    }
}
