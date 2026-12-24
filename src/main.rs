mod app;
mod native;
mod process;
use app::*;
use crossterm::event::{self, Event, KeyEventKind};
use ratatui::{
    prelude::*,
    widgets::{Block, Clear, Paragraph, Wrap},
};
use std::{io, time::Duration};
const BG: Color = Color::Rgb(15, 20, 31);
const CARD: Color = Color::Rgb(26, 34, 49);
const MINT: Color = Color::Rgb(102, 225, 196);
const AMBER: Color = Color::Rgb(255, 199, 110);
const DIM: Color = Color::Rgb(159, 176, 202);

fn tone(state: State) -> Color {
    match state {
        State::Waiting => AMBER,
        State::Failed => Color::LightRed,
        State::Running => MINT,
        _ => DIM,
    }
}

fn draw(f: &mut Frame, app: &mut App) {
    let area = f.area();
    f.render_widget(Block::default().bg(BG).fg(Color::White), area);
    if area.width < 40 || area.height < 12 {
        f.render_widget(
            Paragraph::new("Resize to 40 × 12 or larger\nCtrl-Q then Enter to quit").fg(AMBER),
            area,
        );
        return;
    }
    let [head, body, foot] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .areas(area);
    let pending = app
        .sessions
        .iter()
        .enumerate()
        .filter(|(_, s)| s.state == State::Waiting)
        .map(|(i, _)| (i + 1).to_string())
        .collect::<Vec<_>>();
    let status = if pending.is_empty() {
        String::from("  No pending requests")
    } else {
        format!("  ! Review #{}", pending.join(","))
    };
    f.render_widget(
        Line::from(vec![
            " SWB ".bg(MINT).fg(BG).bold(),
            "  SIMULATED ".fg(MINT),
            status.fg(AMBER),
        ])
        .bg(CARD),
        head,
    );
    let sidebar = app.sidebar && area.width >= 78;
    let [side, main] = Layout::horizontal([
        Constraint::Length(if sidebar { 26 } else { 0 }),
        Constraint::Min(1),
    ])
    .areas(body);
    if sidebar {
        let mut rows = vec!["  SESSIONS".fg(DIM).bold().into()];
        let count = ((side.height - 1) / 2) as usize;
        let start = (app.focus + 1).saturating_sub(count);
        for (i, s) in app.sessions.iter().enumerate().skip(start).take(count) {
            let bg = if i == app.focus {
                Color::Rgb(43, 60, 79)
            } else {
                CARD
            };
            rows.push(
                Line::from(format!(
                    " {} {}  {}",
                    if i == app.focus {
                        "›"
                    } else if s.unread {
                        "•"
                    } else {
                        " "
                    },
                    i + 1,
                    s.name
                ))
                .bg(bg)
                .bold(),
            );
            rows.push(
                Line::from(format!("    {} {}", PROVIDERS[s.provider], s.state.label()))
                    .bg(bg)
                    .fg(tone(s.state)),
            );
        }
        f.render_widget(Paragraph::new(rows).bg(CARD), side);
    }
    let s = &mut app.sessions[app.focus];
    let [title, history, input] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(2),
        Constraint::Length(5),
    ])
    .areas(main.inner(Margin::new(1, 0)));
    let label = format!("#{} {} / {}", app.focus + 1, s.name, PROVIDERS[s.provider]);
    f.render_widget(
        Paragraph::new(vec![
            Line::from(label).bold(),
            Line::from(vec![
                MODELS[s.provider][s.model].fg(DIM),
                format!("   {}", s.state.label()).fg(tone(s.state)),
            ]),
        ]),
        title,
    );
    let mut lines = Vec::new();
    if s.log.is_empty() {
        lines.push(Line::from("Try switching while you type.").fg(MINT).bold());
        lines.push(Line::from("Write a draft here. When #2 asks to write a test, press Tab and F4. Return with Shift-Tab.").fg(DIM));
        lines.push(Line::from(""));
        lines.push(Line::from("Enter sends a simulated task. F1 shows all keys.").fg(DIM));
    }
    for item in &s.log {
        let color = if item.starts_with("You  ") {
            MINT
        } else if item.starts_with("Write ") {
            AMBER
        } else {
            Color::White
        };
        for line in item.lines() {
            lines.push(Line::from(line).fg(color))
        }
        lines.push(Line::from(""));
    }
    let wrap = Wrap { trim: false };
    let transcript = Paragraph::new(lines).wrap(wrap);
    let bottom = transcript
        .line_count(history.width)
        .saturating_sub(history.height as usize)
        .min(u16::MAX as usize) as u16;
    s.scroll = s.scroll.min(bottom);
    f.render_widget(transcript.scroll((bottom - s.scroll, 0)), history);
    let caption = if s.scroll > 0 {
        " Draft · End follows latest "
    } else {
        " Draft · Enter sends "
    };
    let draft = Paragraph::new(format!("{}▏", s.draft))
        .wrap(wrap)
        .fg(Color::White);
    let offset = draft.line_count(input.width - 2).saturating_sub(3) as u16;
    f.render_widget(
        draft
            .scroll((offset, 0))
            .block(Block::bordered().title(caption).border_style(MINT)),
        input,
    );
    let footer: &str = if !app.message.is_empty() {
        &app.message
    } else if area.width < 78 {
        " Tab next  F4 review  F1 help  ^Q quit"
    } else {
        " Tab switch   F2 sidebar   F4 review   F5 model   ^C cancel   F1 help   ^Q quit"
    };
    f.render_widget(Line::from(footer).fg(DIM).bg(CARD), foot);
    let (heading,text)=match app.panel{
        Panel::Main=>return,
        Panel::Help=>(" Shortcuts ","Tab / Shift-Tab   Change session\nF2 sidebar    F5 cycle model\nF3 new Codex   F6 new Antigravity\nF4 review     Ctrl-C stop\nPgUp / PgDn   End follow\nAlt-Enter newline   Ctrl-Q quit\n/quick success    /error failure\nEsc close".to_owned()),
        Panel::Review(i,id)=>(" Simulated approval ",format!("#{} {} / {} · request {}\n\nWrite tests/empty.rs?\n\ny allow once   n deny   Esc back",i+1,s.name,PROVIDERS[s.provider],id)),
        Panel::Exit=>(" Leave Switchboard? ","Active simulations will stop. All drafts and sessions will be lost.\n\nEnter quit   Esc back".to_owned())
    };
    let w = area.width.min(58);
    let h = area.height.min(12);
    let popup = Rect::new((area.width - w) / 2, (area.height - h) / 2, w, h);
    f.render_widget(Clear, popup);
    f.render_widget(
        Paragraph::new(text).wrap(wrap).block(
            Block::bordered()
                .title(heading)
                .border_style(AMBER)
                .bg(CARD),
        ),
        popup,
    );
}

async fn run(terminal: &mut ratatui::DefaultTerminal) -> io::Result<()> {
    let mut app = App::demo();
    let mut frames = tokio::time::interval(Duration::from_millis(33));
    frames.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut tick = 0;
    loop {
        frames.tick().await;
        tick = (tick + 1) % 6;
        if tick == 0 {
            app.tick()
        }
        terminal.draw(|f| draw(f, &mut app))?;
        for _ in 0..32 {
            if !event::poll(Duration::ZERO)? {
                break;
            }
            if let Event::Key(k) = event::read()? {
                if k.kind == KeyEventKind::Press && app.key(k) {
                    return Ok(());
                }
            }
        }
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        match args.as_slice() {
            [cmd] if cmd == "doctor" => {
                let codex = native::doctor("codex");
                if let Err(e) = &codex {
                    eprintln!("Codex: {e}")
                }
                let agy = native::doctor("agy");
                if let Err(e) = &agy {
                    eprintln!("Antigravity: {e}")
                }
                return codex.and(agy);
            }
            [cmd, p] if matches!(p.as_str(), "codex" | "agy") => {
                if cmd == "doctor" {
                    return native::doctor(p);
                }
                if cmd == "--provider" {
                    let mut terminal = ratatui::init();
                    let result = native::run(&mut terminal, p);
                    ratatui::restore();
                    return result;
                }
            }
            _ => (),
        }
        println!("swb | swb doctor [codex|agy] | swb --provider codex|agy");
        return Ok(());
    }
    let mut terminal = ratatui::init();
    let result = run(&mut terminal).await;
    ratatui::restore();
    result
}

#[cfg(test)]
mod tests;
