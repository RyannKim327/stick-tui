use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::symbols::Marker;
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::canvas::{Canvas, Circle, Context, Line as CanvasLine};
use ratatui::widgets::{Block, Paragraph, Wrap};

use crate::app::{App, BattleResult, BattleState, Screen};
use crate::battle::{Fighter, GROUND_Y, WORLD_H, WORLD_W, cloud_platforms, lava_pools};
use crate::battlefield::Battlefield;
use crate::roster::WEAPON_MAX_HP;
use crate::weapon::{ELEMENTS, Element};

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    match &app.screen {
        Screen::MainMenu => draw_main_menu(frame, area),
        Screen::CharacterSelect { cursor } => draw_char_select(frame, area, app, *cursor),
        Screen::Battle(state) => draw_battle(frame, area, state),
        Screen::Result(result) => draw_result(frame, area, result),
    }
}

fn centered(area: Rect, w: u16, h: u16) -> Rect {
    let w = w.min(area.width);
    let h = h.min(area.height);
    let x = area.x + (area.width - w) / 2;
    let y = area.y + (area.height - h) / 2;
    Rect::new(x, y, w, h)
}

fn hp_color(frac: f32) -> Color {
    if frac > 0.5 {
        Color::Green
    } else if frac > 0.25 {
        Color::Yellow
    } else {
        Color::Red
    }
}

fn bar_spans(frac: f32, width: usize) -> Vec<Span<'static>> {
    let frac = frac.clamp(0.0, 1.0);
    let filled = ((frac * width as f32).round() as usize).min(width);
    vec![
        Span::styled("█".repeat(filled), Style::default().fg(hp_color(frac))),
        Span::styled(
            "░".repeat(width - filled),
            Style::default().fg(Color::DarkGray),
        ),
    ]
}

fn names(elements: &[Element]) -> String {
    if elements.is_empty() {
        return "—".to_string();
    }
    elements
        .iter()
        .map(|e| e.name())
        .collect::<Vec<_>>()
        .join(", ")
}

fn element_legend() -> Line<'static> {
    let mut spans = Vec::new();
    for (i, e) in ELEMENTS.iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw("  "));
        }
        spans.push(Span::styled("◆ ", Style::default().fg(e.color())));
        spans.push(Span::styled(e.name(), Style::default().fg(e.color())));
    }
    Line::from(spans)
}

fn draw_main_menu(frame: &mut Frame, area: Rect) {
    let box_area = centered(area, 64, 17);
    let block = Block::bordered()
        .border_style(Style::default().fg(Color::Yellow))
        .title(Span::styled(
            " ⚔  STICK TUI  ⚔ ",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ));
    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            "a 2D elemental stick-sword duel",
            Style::default().fg(Color::Gray),
        )),
        Line::from(""),
        element_legend(),
        Line::from(""),
        Line::from(Span::styled(
            "Choose a sword. Read the field. Break your rival.",
            Style::default().fg(Color::White),
        )),
        Line::from(Span::styled(
            "Every victory sharpens a blade; every loss chips it away.",
            Style::default().fg(Color::DarkGray),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("[Enter]", Style::default().fg(Color::Green)),
            Span::raw("  begin"),
        ]),
        Line::from(vec![
            Span::styled("[q]", Style::default().fg(Color::Red)),
            Span::raw("      quit"),
        ]),
    ];
    let paragraph = Paragraph::new(Text::from(lines))
        .block(block)
        .alignment(Alignment::Center);
    frame.render_widget(paragraph, box_area);
}

fn draw_char_select(frame: &mut Frame, area: Rect, app: &App, cursor: usize) {
    let chunks = Layout::horizontal([Constraint::Length(34), Constraint::Min(24)]).split(area);
    let list_area = chunks[0];
    let detail_area = chunks[1];

    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(""));
    for (i, e) in ELEMENTS.iter().enumerate() {
        let progress = app.roster.get(*e);
        let selected = i == cursor;
        let broken = progress.is_broken();
        let marker = if selected { "▶ " } else { "  " };
        let mut spans = vec![
            Span::styled(marker, Style::default().fg(Color::Yellow)),
            Span::styled("██ ", Style::default().fg(e.color())),
            Span::styled(
                format!("{:<9} ", e.name()),
                Style::default().fg(e.color()).add_modifier(if selected {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
            ),
            Span::styled(
                format!("Lv{:<3}", progress.level),
                Style::default().fg(Color::Gray),
            ),
        ];
        if broken {
            spans.push(Span::styled(
                "BROKEN",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ));
        } else {
            spans.push(Span::styled(
                format!("{:>3}%", (progress.hp_fraction() * 100.0).round() as i32),
                Style::default().fg(hp_color(progress.hp_fraction())),
            ));
        }
        let style = if selected {
            Style::default().bg(Color::Rgb(40, 40, 55))
        } else {
            Style::default()
        };
        lines.push(Line::from(spans).style(style));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        " W/S move   Enter choose ",
        Style::default().fg(Color::DarkGray),
    )));

    let list = Paragraph::new(Text::from(lines)).block(
        Block::bordered()
            .title(" SWORDS ")
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    frame.render_widget(list, list_area);

    let player = ELEMENTS[cursor];
    let progress = app.roster.get(player);
    let stats = progress.stats(player);
    let broken = progress.is_broken();

    let mut detail: Vec<Line> = Vec::new();
    detail.push(Line::from(Span::styled(
        format!(" {} ", player.name()),
        Style::default()
            .fg(player.color())
            .add_modifier(Modifier::BOLD),
    )));
    detail.push(Line::from(""));

    let mut hp_spans = vec![Span::raw("Weapon HP  ")];
    hp_spans.extend(bar_spans(progress.hp_fraction(), 16));
    hp_spans.push(Span::styled(
        format!("  {}/{}", progress.hp, WEAPON_MAX_HP),
        Style::default().fg(hp_color(progress.hp_fraction())),
    ));
    detail.push(Line::from(hp_spans));
    detail.push(Line::from(Span::styled(
        format!(
            "Level {}   Reach {:.1}   Spd {:.0}   Crit {:.0}%   Guard {:.0}%",
            progress.level,
            stats.range,
            progress.attack_speed(),
            stats.crit * 100.0,
            stats.block * 100.0
        ),
        Style::default().fg(Color::Gray),
    )));
    if progress.length_bonus > 0.0 || progress.width_bonus > 0.0 {
        detail.push(Line::from(Span::styled(
            format!(
                "Forge: +{:.0}% length, +{:.0}% width",
                progress.length_bonus * 100.0,
                progress.width_bonus * 100.0
            ),
            Style::default().fg(Color::Yellow),
        )));
    }
    detail.push(Line::from(""));
    detail.push(Line::from(Span::styled(
        "PASSIVE",
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )));
    detail.push(Line::from(Span::styled(
        player.passive(),
        Style::default().fg(Color::White),
    )));
    detail.push(Line::from(""));
    detail.push(Line::from(vec![
        Span::styled("STRONG vs  ", Style::default().fg(Color::Green)),
        Span::styled(names(player.strengths()), Style::default().fg(Color::White)),
    ]));
    detail.push(Line::from(vec![
        Span::styled("WEAK vs    ", Style::default().fg(Color::Red)),
        Span::styled(
            names(player.weaknesses()),
            Style::default().fg(Color::White),
        ),
    ]));
    let neutral = ELEMENTS
        .iter()
        .copied()
        .filter(|e| {
            *e != player && !player.strengths().contains(e) && !player.weaknesses().contains(e)
        })
        .collect::<Vec<_>>();
    detail.push(Line::from(vec![
        Span::styled("NEUTRAL    ", Style::default().fg(Color::Gray)),
        Span::styled(names(&neutral), Style::default().fg(Color::Gray)),
    ]));
    detail.push(Line::from(""));
    if broken {
        detail.push(Line::from(Span::styled(
            "This sword is BROKEN and cannot fight.",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )));
    } else {
        detail.push(Line::from(Span::styled(
            "Press Enter to carry this sword to battle.",
            Style::default().fg(Color::Green),
        )));
    }

    let detail_paragraph = Paragraph::new(Text::from(detail))
        .block(
            Block::bordered()
                .title(" DOSSIER ")
                .border_style(Style::default().fg(player.color())),
        )
        .wrap(Wrap { trim: true });
    frame.render_widget(detail_paragraph, detail_area);
}

fn draw_battle(frame: &mut Frame, area: Rect, state: &BattleState) {
    let chunks = Layout::vertical([
        Constraint::Length(5),
        Constraint::Min(10),
        Constraint::Length(7),
    ])
    .split(area);

    let hud = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[0]);
    draw_hud(frame, hud[0], &state.battle.p1, "YOU");
    draw_hud(frame, hud[1], &state.battle.p2, "FOE");

    let field = state.field;
    let canvas = Canvas::default()
        .block(
            Block::bordered()
                .title(Span::styled(
                    format!(" {}  ·  {:.0}s ", field.name(), state.battle.time_left()),
                    Style::default().fg(field.color()),
                ))
                .border_style(Style::default().fg(field.dim_color())),
        )
        .x_bounds([0.0, WORLD_W as f64])
        .y_bounds([0.0, WORLD_H as f64])
        .paint(|ctx| {
            // Dense solid pseudo-pixels make the fighters and blades read as
            // bold shapes instead of thin dotted lines.
            ctx.marker(Marker::Quadrant);
            draw_ground(ctx, field);
            draw_lava_particles(ctx, &state.battle.lava_particles);
            draw_fighter(ctx, &state.battle.p2);
            draw_fighter(ctx, &state.battle.p1);
            for f in &state.battle.floats {
                if f.life > 0.0 {
                    ctx.print(
                        f.x as f64,
                        f.y as f64,
                        Span::styled(
                            f.text.clone(),
                            Style::default().fg(f.color).add_modifier(Modifier::BOLD),
                        ),
                    );
                }
            }
        });
    frame.render_widget(canvas, chunks[1]);

    let bottom = Layout::vertical([Constraint::Min(3), Constraint::Length(1)]).split(chunks[2]);
    let mut log_lines: Vec<Line> = Vec::new();
    for msg in &state.battle.log {
        log_lines.push(Line::from(Span::styled(
            msg.clone(),
            Style::default().fg(Color::Gray),
        )));
    }
    if state.battle.finished {
        log_lines.push(Line::from(Span::styled(
            "— battle over —",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )));
    }
    let log = Paragraph::new(Text::from(log_lines)).block(
        Block::bordered()
            .title(" COMBAT LOG ")
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    frame.render_widget(log, bottom[0]);

    let controls = Paragraph::new(Line::from(Span::styled(
        " A/D move   W jump   S drop   J/K attack   U/I guard   Esc forfeit",
        Style::default().fg(Color::DarkGray),
    )));
    frame.render_widget(controls, bottom[1]);
}

fn draw_hud(frame: &mut Frame, area: Rect, fighter: &Fighter, label: &str) {
    let element = fighter.element;
    let frac = fighter.hp_fraction();
    let mut line2 = vec![Span::raw("HP ")];
    line2.extend(bar_spans(frac, 18));
    line2.push(Span::styled(
        format!(" {:>3.0}", fighter.hp.round()),
        Style::default().fg(hp_color(frac)),
    ));

    let mut status = Vec::new();
    if fighter.block {
        status.push(Span::styled("GUARD ", Style::default().fg(Color::Cyan)));
    }
    if fighter.stun > 0.0 {
        status.push(Span::styled(
            format!("STUN {:.1} ", fighter.stun),
            Style::default().fg(Color::Yellow),
        ));
    }
    if fighter.burn > 0.0 {
        status.push(Span::styled(
            format!("BURN {:.1} ", fighter.burn),
            Style::default().fg(Color::Red),
        ));
    }
    if fighter.tsunami > 0.0 {
        status.push(Span::styled(
            format!("WAVE {:.1} ", fighter.tsunami),
            Style::default().fg(Color::LightBlue),
        ));
    }
    if fighter.hits > 0 && element == Element::Lightning {
        status.push(Span::styled(
            format!("HITS {}/10 ", fighter.hits % 10),
            Style::default().fg(Color::LightMagenta),
        ));
    }
    if status.is_empty() {
        status.push(Span::styled("steady", Style::default().fg(Color::DarkGray)));
    }

    let text = Text::from(vec![
        Line::from(vec![
            Span::styled(format!("{label} "), Style::default().fg(Color::DarkGray)),
            Span::styled(
                element.name(),
                Style::default()
                    .fg(element.color())
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(line2),
        Line::from(status),
    ]);
    let paragraph = Paragraph::new(text)
        .block(Block::bordered().border_style(Style::default().fg(element.dim())));
    frame.render_widget(paragraph, area);
}

fn draw_ground(ctx: &mut Context, field: Battlefield) {
    let gy = GROUND_Y as f64;
    match field {
        Battlefield::Lava => {
            let mut segments: Vec<(f64, f64)> = vec![(0.0, WORLD_W as f64)];
            for (lo, hi) in lava_pools() {
                let mut next = Vec::new();
                for (s, e) in &segments {
                    if *hi as f64 <= *s || *lo as f64 >= *e {
                        next.push((*s, *e));
                    } else {
                        if *lo as f64 > *s {
                            next.push((*s, *lo as f64));
                        }
                        if (*hi as f64) < *e {
                            next.push((*hi as f64, *e));
                        }
                    }
                }
                segments = next;
            }
            for (s, e) in segments {
                ctx.draw(&CanvasLine {
                    x1: s,
                    y1: gy,
                    x2: e,
                    y2: gy,
                    color: Color::Rgb(110, 80, 60),
                });
            }
            for (lo, hi) in lava_pools() {
                for i in 0..5 {
                    let y = gy - (i as f64) * 0.5;
                    ctx.draw(&CanvasLine {
                        x1: *lo as f64,
                        y1: y,
                        x2: *hi as f64,
                        y2: y,
                        color: Color::Rgb(240, 90 + i * 15, 30),
                    });
                }
            }
        }
        Battlefield::Island => {
            ctx.draw(&CanvasLine {
                x1: 0.0,
                y1: gy,
                x2: 100.0,
                y2: gy,
                color: Color::Rgb(110, 150, 80),
            });
            ctx.draw(&CanvasLine {
                x1: 0.0,
                y1: gy - 0.5,
                x2: 8.0,
                y2: gy - 0.5,
                color: Color::Blue,
            });
            ctx.draw(&CanvasLine {
                x1: 92.0,
                y1: gy - 0.5,
                x2: 100.0,
                y2: gy - 0.5,
                color: Color::Blue,
            });
            let mut x = 4.0;
            while x < 98.0 {
                ctx.draw(&CanvasLine {
                    x1: x,
                    y1: gy,
                    x2: x,
                    y2: gy + 0.7,
                    color: Color::Green,
                });
                x += 6.0;
            }
        }
        Battlefield::Sea => {
            ctx.draw(&CanvasLine {
                x1: 0.0,
                y1: gy,
                x2: 100.0,
                y2: gy,
                color: Color::LightBlue,
            });
            let mut x = 1.0;
            while x < 99.0 {
                ctx.draw(&CanvasLine {
                    x1: x,
                    y1: gy + 0.2,
                    x2: x + 1.4,
                    y2: gy + 0.2,
                    color: Color::LightBlue,
                });
                x += 5.0;
            }
        }
        Battlefield::Clouds => {
            for (lo, hi) in cloud_platforms() {
                ctx.draw(&CanvasLine {
                    x1: *lo as f64,
                    y1: gy,
                    x2: *hi as f64,
                    y2: gy,
                    color: Color::White,
                });
                let mut x = *lo as f64 + 1.0;
                while x < *hi as f64 {
                    ctx.draw(&Circle {
                        x,
                        y: gy + 0.5,
                        radius: 0.7,
                        color: Color::Gray,
                    });
                    x += 3.0;
                }
            }
        }
    }
}

fn thick(ctx: &mut Context, x1: f64, y1: f64, x2: f64, y2: f64, color: Color) {
    // Draw a stroke a couple of times with a small offset so it reads as a
    // bold, solid limb or blade instead of a hairline.
    ctx.draw(&CanvasLine {
        x1,
        y1,
        x2,
        y2,
        color,
    });
    ctx.draw(&CanvasLine {
        x1: x1 + 0.45,
        y1: y1 + 0.15,
        x2: x2 + 0.45,
        y2: y2 + 0.15,
        color,
    });
    ctx.draw(&CanvasLine {
        x1: x1 - 0.15,
        y1: y1 + 0.45,
        x2: x2 - 0.15,
        y2: y2 + 0.45,
        color,
    });
}

fn blob(ctx: &mut Context, x: f64, y: f64, radius: f64, color: Color) {
    // Concentric circles fill the head so it is a solid bold dot.
    ctx.draw(&Circle {
        x,
        y,
        radius,
        color,
    });
    ctx.draw(&Circle {
        x,
        y,
        radius: radius * 0.62,
        color,
    });
    ctx.draw(&Circle {
        x,
        y,
        radius: radius * 0.28,
        color,
    });
}

fn draw_lava_particles(ctx: &mut Context, particles: &[crate::battle::LavaParticle]) {
    for p in particles {
        let c = if p.life > 0.45 {
            Color::Rgb(255, 210, 80)
        } else if p.life > 0.2 {
            Color::Rgb(255, 130, 40)
        } else {
            Color::Rgb(220, 60, 20)
        };
        blob(ctx, p.x as f64, p.y as f64, p.size as f64, c);
        ctx.draw(&CanvasLine {
            x1: p.x as f64,
            y1: p.y as f64,
            x2: p.x as f64,
            y2: (p.y - p.size * 1.5) as f64,
            color: c,
        });
    }
}
fn draw_fighter(ctx: &mut Context, f: &Fighter) {
    let x = f.x as f64;
    let y = f.y as f64;
    let col = if f.alive {
        f.element.color()
    } else {
        Color::DarkGray
    };
    let steel = if f.alive {
        Color::White
    } else {
        Color::DarkGray
    };
    let head = y + 8.5;

    blob(ctx, x, head, 1.1, col);
    // Body.
    thick(ctx, x, head - 1.0, x, y + 3.2, col);

    // Legs (tucked when airborne).
    let toe = if f.grounded { 0.0 } else { 1.2 };
    thick(ctx, x, y + 3.2, x - 1.4, y + toe, col);
    thick(ctx, x, y + 3.2, x + 1.4, y + toe, col);

    let dir = f.facing as f64;
    let arm_y = y + 6.3;
    if f.block {
        thick(ctx, x, arm_y, x + dir * 1.6, arm_y - 0.2, col);
        thick(ctx, x + dir * 1.6, y + 3.4, x + dir * 1.6, y + 8.0, steel);
    } else if f.attack_anim > 0.0 {
        let reach = (f.stats.range as f64 * 0.55).clamp(3.0, 7.0);
        thick(ctx, x, arm_y, x + dir * 2.2, arm_y + 0.3, col);
        thick(
            ctx,
            x + dir * 2.2,
            arm_y + 0.3,
            x + dir * (2.2 + reach),
            arm_y + 0.3,
            steel,
        );
    } else {
        let len = (2.5 + f.stats.range as f64 * 0.35).min(6.0);
        thick(ctx, x, arm_y, x + dir * 1.8, arm_y - 0.6, col);
        thick(
            ctx,
            x + dir * 1.8,
            arm_y - 0.6,
            x + dir * (1.8 + len),
            arm_y - 0.6 - len * 0.35,
            steel,
        );
    }

    if f.stun > 0.0 {
        for i in 0..3 {
            let ang = i as f64 * 2.0;
            thick(
                ctx,
                x + ang.cos() * 1.8,
                head + ang.sin() * 1.8,
                x + (ang + 0.6).cos() * 1.8,
                head + (ang + 0.6).sin() * 1.8,
                Color::Yellow,
            );
        }
    }
    if f.burn > 0.0 {
        for i in 0..3 {
            let bx = x - 1.0 + i as f64;
            blob(ctx, bx, y + 4.5 + (i as f64) * 1.2, 0.55, Color::Red);
        }
    }
}

fn draw_result(frame: &mut Frame, area: Rect, result: &BattleResult) {
    let box_area = centered(area, 62, 19);
    let (banner, banner_color) = if result.won {
        ("VICTORY", Color::Green)
    } else {
        ("DEFEAT", Color::Red)
    };

    let delta = result.upkeep.hp_delta();
    let delta_text = if delta >= 0 {
        format!("+{delta}")
    } else {
        format!("{delta}")
    };
    let delta_color = if delta >= 0 { Color::Green } else { Color::Red };

    let mut hp_spans = vec![Span::raw("Weapon HP  ")];
    hp_spans.extend(bar_spans(
        result.upkeep.new_hp as f32 / WEAPON_MAX_HP as f32,
        18,
    ));
    hp_spans.push(Span::styled(
        format!("  {} → {}", result.upkeep.old_hp, result.upkeep.new_hp),
        Style::default().fg(hp_color(result.upkeep.new_hp as f32 / WEAPON_MAX_HP as f32)),
    ));
    hp_spans.push(Span::styled(
        format!("  ({delta_text})"),
        Style::default().fg(delta_color),
    ));

    let mut lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            banner,
            Style::default()
                .fg(banner_color)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!(
                "{} vs {} — {}",
                result.player.name(),
                result.foe.name(),
                result.field.name()
            ),
            Style::default().fg(Color::Gray),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "SWORD UPKEEP",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(hp_spans),
        Line::from(vec![
            Span::styled("Level ", Style::default().fg(Color::Gray)),
            Span::styled(
                format!("{} → {}", result.upkeep.old_level, result.upkeep.new_level),
                Style::default().fg(if result.upkeep.new_level > result.upkeep.old_level {
                    Color::Yellow
                } else {
                    Color::Gray
                }),
            ),
        ]),
    ];

    if let Some(upgrade) = result.upkeep.upgrade {
        lines.push(Line::from(Span::styled(
            format!("FORGED! {}", upgrade.label()),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )));
    }
    if result.upkeep.broken {
        lines.push(Line::from(Span::styled(
            "Your sword has BROKEN.",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )));
    } else if result.upkeep.new_hp as f32 <= WEAPON_MAX_HP as f32 * 0.15 {
        lines.push(Line::from(Span::styled(
            "Your sword is badly worn. A few more losses will break it.",
            Style::default().fg(Color::Yellow),
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        format!("Battle lasted {:.1}s", result.elapsed),
        Style::default().fg(Color::DarkGray),
    )));
    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("[Enter]", Style::default().fg(Color::Green)),
        Span::raw(" choose sword   "),
        Span::styled("[Esc]", Style::default().fg(Color::Red)),
        Span::raw(" menu"),
    ]));

    let paragraph = Paragraph::new(Text::from(lines))
        .block(
            Block::bordered()
                .title(Span::styled(" RESULT ", Style::default().fg(banner_color)))
                .border_style(Style::default().fg(banner_color)),
        )
        .alignment(Alignment::Center);
    frame.render_widget(paragraph, box_area);
}

impl Battlefield {
    fn dim_color(self) -> Color {
        match self {
            Battlefield::Lava => Color::Rgb(120, 50, 30),
            Battlefield::Island => Color::Rgb(80, 90, 60),
            Battlefield::Sea => Color::Rgb(50, 90, 120),
            Battlefield::Clouds => Color::DarkGray,
        }
    }
}
