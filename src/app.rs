use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use rand::Rng;

use crate::battle::{Battle, InputState};
use crate::battlefield::{BATTLEFIELDS, Battlefield};
use crate::roster::{Roster, Upkeep};
use crate::weapon::{ELEMENTS, Element};

#[derive(Default)]
struct Held {
    left: f32,
    right: f32,
    down: f32,
    block: f32,
}

pub struct BattleState {
    pub battle: Battle,
    pub player: Element,
    pub foe: Element,
    pub field: Battlefield,
    pub end_timer: f32,
}

pub struct BattleResult {
    pub player: Element,
    pub foe: Element,
    pub field: Battlefield,
    pub won: bool,
    pub upkeep: Upkeep,
    pub elapsed: f32,
}

pub enum Screen {
    MainMenu,
    CharacterSelect { cursor: usize },
    Battle(BattleState),
    Result(BattleResult),
}

pub struct App {
    pub roster: Roster,
    pub screen: Screen,
    pub should_quit: bool,
    held: Held,
    pending_attack: bool,
    pending_jump: bool,
}

/// How long a movement key keeps acting after its last key event. Terminal
/// auto-repeat refreshes this while the key is held.
const HOLD_TIME: f32 = 0.25;

impl App {
    pub fn new() -> Self {
        Self {
            roster: Roster::default(),
            screen: Screen::MainMenu,
            should_quit: false,
            held: Held::default(),
            pending_attack: false,
            pending_jump: false,
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(key.code, KeyCode::Char('c') | KeyCode::Char('C'))
        {
            self.should_quit = true;
            return;
        }
        if key.kind == KeyEventKind::Release {
            self.on_release(key.code);
            return;
        }
        if key.kind == KeyEventKind::Repeat {
            self.on_repeat(key.code);
        }
        let pressed = key.kind == KeyEventKind::Press;

        match &mut self.screen {
            Screen::MainMenu => {
                if pressed {
                    match key.code {
                        KeyCode::Enter | KeyCode::Char(' ') => {
                            self.screen = Screen::CharacterSelect { cursor: 0 };
                        }
                        KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
                        _ => {}
                    }
                }
            }
            Screen::CharacterSelect { cursor } => {
                let mut cursor = *cursor;
                let len = ELEMENTS.len();
                match key.code {
                    KeyCode::Up | KeyCode::Char('w') => {
                        if pressed {
                            cursor = (cursor + len - 1) % len;
                        }
                    }
                    KeyCode::Down | KeyCode::Char('s') => {
                        if pressed {
                            cursor = (cursor + 1) % len;
                        }
                    }
                    KeyCode::Esc => {
                        if pressed {
                            self.screen = Screen::MainMenu;
                            return;
                        }
                    }
                    KeyCode::Enter | KeyCode::Char(' ') => {
                        if pressed {
                            let element = ELEMENTS[cursor];
                            if !self.roster.is_broken(element) {
                                self.start_battle(element);
                            }
                            return;
                        }
                    }
                    _ => {}
                }
                if let Screen::CharacterSelect { cursor: c } = &mut self.screen {
                    *c = cursor;
                }
            }
            Screen::Battle(state) => {
                if pressed && key.code == KeyCode::Esc {
                    // Forfeit: counts as a loss.
                    let player = state.player;
                    let foe = state.foe;
                    let field = state.field;
                    let elapsed = state.battle.time;
                    let upkeep = self.roster.settle(player, false);
                    self.screen = Screen::Result(BattleResult {
                        player,
                        foe,
                        field,
                        won: false,
                        upkeep,
                        elapsed,
                    });
                    return;
                }
                self.on_combat_press(key.code, pressed);
            }
            Screen::Result(_) => {
                if pressed {
                    match key.code {
                        KeyCode::Enter | KeyCode::Char(' ') => {
                            self.screen = Screen::CharacterSelect { cursor: 0 };
                        }
                        KeyCode::Esc | KeyCode::Char('q') => {
                            self.screen = Screen::MainMenu;
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    fn on_combat_press(&mut self, code: KeyCode, pressed: bool) {
        match code {
            KeyCode::Left | KeyCode::Char('a') => {
                self.held.left = HOLD_TIME;
            }
            KeyCode::Right | KeyCode::Char('d') => {
                self.held.right = HOLD_TIME;
            }
            KeyCode::Down | KeyCode::Char('s') => {
                self.held.down = HOLD_TIME;
            }
            KeyCode::Char('u') | KeyCode::Char('i') => {
                self.held.block = HOLD_TIME;
            }
            KeyCode::Up | KeyCode::Char('w') => {
                if pressed {
                    self.pending_jump = true;
                }
            }
            KeyCode::Char('j') | KeyCode::Char('k') => {
                if pressed {
                    self.pending_attack = true;
                }
            }
            _ => {}
        }
    }

    fn on_release(&mut self, code: KeyCode) {
        // Only relevant on terminals that report key-release events. On
        // others the hold timer simply expires.
        match code {
            KeyCode::Left | KeyCode::Char('a') => self.held.left = 0.0,
            KeyCode::Right | KeyCode::Char('d') => self.held.right = 0.0,
            KeyCode::Down | KeyCode::Char('s') => self.held.down = 0.0,
            KeyCode::Char('u') | KeyCode::Char('i') => self.held.block = 0.0,
            _ => {}
        }
    }

    fn on_repeat(&mut self, code: KeyCode) {
        match code {
            KeyCode::Left | KeyCode::Char('a') => self.held.left = HOLD_TIME,
            KeyCode::Right | KeyCode::Char('d') => self.held.right = HOLD_TIME,
            KeyCode::Down | KeyCode::Char('s') => self.held.down = HOLD_TIME,
            KeyCode::Char('u') | KeyCode::Char('i') => self.held.block = HOLD_TIME,
            _ => {}
        }
    }

    fn build_input(&self) -> InputState {
        InputState {
            left: self.held.left > 0.0,
            right: self.held.right > 0.0,
            down: self.held.down > 0.0,
            block: self.held.block > 0.0,
            jump: self.pending_jump,
            attack: self.pending_attack,
        }
    }

    fn start_battle(&mut self, player: Element) {
        let mut rng = rand::rng();
        let field = BATTLEFIELDS[rng.random_range(0..BATTLEFIELDS.len())];
        let mut candidates: Vec<Element> =
            ELEMENTS.iter().copied().filter(|e| *e != player).collect();
        candidates.retain(|e| !self.roster.is_broken(*e));
        if candidates.is_empty() {
            candidates = ELEMENTS.iter().copied().filter(|e| *e != player).collect();
        }
        let foe = candidates[rng.random_range(0..candidates.len())];

        let player_stats = self.roster.get(player).stats(player);
        let foe_stats = self.roster.get(foe).stats(foe);

        self.screen = Screen::Battle(BattleState {
            battle: Battle::new(player, player_stats, foe, foe_stats, field),
            player,
            foe,
            field,
            end_timer: 0.0,
        });
    }

    pub fn tick(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        self.held.left = (self.held.left - dt).max(0.0);
        self.held.right = (self.held.right - dt).max(0.0);
        self.held.down = (self.held.down - dt).max(0.0);
        self.held.block = (self.held.block - dt).max(0.0);

        let input = self.build_input();

        if let Screen::Battle(state) = &mut self.screen {
            state.battle.update(dt, &input);
            if state.battle.finished {
                state.end_timer += dt;
            }
        }

        self.pending_attack = false;
        self.pending_jump = false;

        let ready = match &self.screen {
            Screen::Battle(s) => s.battle.finished && s.end_timer > 1.2,
            _ => false,
        };
        if ready {
            let (player, foe, field, won, elapsed) = match &self.screen {
                Screen::Battle(s) => (
                    s.player,
                    s.foe,
                    s.field,
                    s.battle.player_won(),
                    s.battle.time,
                ),
                _ => unreachable!(),
            };
            let upkeep = self.roster.settle(player, won);
            self.screen = Screen::Result(BattleResult {
                player,
                foe,
                field,
                won,
                upkeep,
                elapsed,
            });
        }
    }
}
