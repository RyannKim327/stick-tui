mod app;
mod battle;
mod battlefield;
mod roster;
mod ui;
mod weapon;

use std::io::{self, Stdout};
use std::time::{Duration, Instant};

use crossterm::event::{
    self, Event, KeyboardEnhancementFlags, PopKeyboardEnhancementFlags,
    PushKeyboardEnhancementFlags,
};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;

use app::App;

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;

    // Ask the terminal for key release events so held keys are reliable.
    // If the terminal does not support it, we fall back to repeat events.
    let reliable_keys = execute!(
        stdout,
        PushKeyboardEnhancementFlags(
            KeyboardEnhancementFlags::REPORT_EVENT_TYPES
                | KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
        )
    )
    .is_ok();

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let outcome = run(&mut terminal);

    let mut stdout = io::stdout();
    if reliable_keys {
        let _ = execute!(stdout, PopKeyboardEnhancementFlags);
    }
    let _ = execute!(stdout, LeaveAlternateScreen);
    let _ = disable_raw_mode();

    outcome
}

fn run(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> io::Result<()> {
    let mut app = App::new();
    let mut last = Instant::now();

    loop {
        terminal.draw(|frame| ui::draw(frame, &app))?;

        if event::poll(Duration::from_millis(16))? {
            if let Event::Key(key) = event::read()? {
                app.handle_key(key);
            }
        }

        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32();
        last = now;
        app.tick(dt);

        if app.should_quit {
            break;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{BattleResult, BattleState, Screen};
    use crate::battle::{Battle, InputState};
    use crate::battlefield::{BATTLEFIELDS, Battlefield};
    use crate::roster::{Upkeep, WEAPON_MAX_HP};
    use crate::weapon::Element;
    use ratatui::backend::TestBackend;

    fn render(app: &App) {
        let backend = TestBackend::new(120, 40);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| ui::draw(frame, app)).unwrap();
    }

    #[test]
    fn idle_battle_finishes() {
        let mut battle = Battle::new(
            Element::Fire,
            Element::Fire.base_stats(),
            Element::Water,
            Element::Water.base_stats(),
            Battlefield::Island,
        );
        let input = InputState::default();
        for _ in 0..500_000 {
            battle.update(0.016, &input);
            if battle.finished {
                break;
            }
        }
        assert!(battle.finished, "battle should resolve");
    }

    #[test]
    fn a_and_d_move_the_player() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

        let field = Battlefield::Island;
        let mut app = App::new();
        app.screen = Screen::Battle(BattleState {
            battle: Battle::new(
                Element::Lightning,
                Element::Lightning.base_stats(),
                Element::Fire,
                Element::Fire.base_stats(),
                field,
            ),
            player: Element::Lightning,
            foe: Element::Fire,
            field,
            end_timer: 0.0,
        });

        let start = match &app.screen {
            Screen::Battle(s) => s.battle.p1.x,
            _ => unreachable!(),
        };
        app.handle_key(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE));
        for _ in 0..12 {
            app.tick(0.02);
        }
        let after_d = match &app.screen {
            Screen::Battle(s) => s.battle.p1.x,
            _ => unreachable!(),
        };
        assert!(
            after_d > start + 1.0,
            "D should move right: {start} -> {after_d}"
        );

        app.screen = Screen::Battle(BattleState {
            battle: Battle::new(
                Element::Lightning,
                Element::Lightning.base_stats(),
                Element::Fire,
                Element::Fire.base_stats(),
                field,
            ),
            player: Element::Lightning,
            foe: Element::Fire,
            field,
            end_timer: 0.0,
        });
        let start = match &app.screen {
            Screen::Battle(s) => s.battle.p1.x,
            _ => unreachable!(),
        };
        app.handle_key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE));
        for _ in 0..12 {
            app.tick(0.02);
        }
        let after_a = match &app.screen {
            Screen::Battle(s) => s.battle.p1.x,
            _ => unreachable!(),
        };
        assert!(
            after_a < start - 1.0,
            "A should move left: {start} -> {after_a}"
        );
    }

    #[test]
    fn all_screens_render() {
        let mut app = App::new();
        render(&app);

        app.screen = Screen::CharacterSelect { cursor: 0 };
        render(&app);
        app.screen = Screen::CharacterSelect { cursor: 5 };
        render(&app);

        for field in BATTLEFIELDS {
            let battle = Battle::new(
                Element::Nature,
                Element::Nature.base_stats(),
                Element::Air,
                Element::Air.base_stats(),
                field,
            );
            app.screen = Screen::Battle(BattleState {
                battle,
                player: Element::Nature,
                foe: Element::Air,
                field,
                end_timer: 0.0,
            });
            render(&app);
        }

        app.screen = Screen::Result(BattleResult {
            player: Element::Fire,
            foe: Element::Water,
            field: Battlefield::Lava,
            won: true,
            upkeep: Upkeep {
                old_hp: 60,
                new_hp: 72,
                old_level: 4,
                new_level: 5,
                upgrade: Some(crate::roster::UpgradeKind::Wider),
                broken: false,
            },
            elapsed: 12.5,
        });
        render(&app);
    }

    #[test]
    fn weapon_durability_rules() {
        let mut roster = crate::roster::Roster::default();
        let up = roster.settle(Element::Fire, false);
        assert!(
            up.new_hp <= up.old_hp - (WEAPON_MAX_HP as f32 * 0.30) as i32,
            "a healthy loss should cost at least 30% of total HP"
        );
    }
}
