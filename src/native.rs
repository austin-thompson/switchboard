use crate::process::Process;
use crossterm::event::{self, Event, KeyCode as K, KeyEventKind, KeyModifiers as M};
use ratatui::{
    prelude::*,
    widgets::{Paragraph, Wrap},
};
use std::{
    io::{self, BufRead, BufReader, Write},
    process::Command,
    sync::mpsc::{self, Receiver, TryRecvError},
    time::{Duration, Instant},
};

const WORKER: &str = include_str!("bridge.py");
struct Bridge {
    process: Process,
    events: Receiver<String>,
}
impl Bridge {
    fn connect(provider: &str, mode: &str) -> io::Result<Self> {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let python = std::env::split_paths(&path)
            .filter(|d| d.is_absolute())
            .map(|d| d.join("python.exe"))
            .find(|p| p.is_file())
            .ok_or_else(|| io::Error::other("Native mode needs Python 3 on the Windows PATH"))?;
        let mut cmd = Command::new(python);
        cmd.args(["-I", "-X", "utf8", "-u", "-c", WORKER, provider, mode]);
        let mut process = Process::start(&mut cmd)?;
        let output = process.child.stdout.take().unwrap();
        let (tx, events) = mpsc::sync_channel(64);
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if line.len() > 20000 || tx.send(line).is_err() {
                    break;
                }
            }
        });
        let mut bridge = Self { process, events };
        bridge.command("start")?;
        Ok(bridge)
    }
    fn command(&mut self, value: &str) -> io::Result<()> {
        writeln!(self.process.child.stdin.as_mut().unwrap(), "{value}")
    }
}

pub fn doctor(provider: &str) -> io::Result<()> {
    println!("Checking {provider} without sending a prompt");
    let bridge = Bridge::connect(provider, "doctor")?;
    loop {
        let line = bridge
            .events
            .recv_timeout(Duration::from_secs(65))
            .map_err(|_| io::Error::other("Provider check failed or timed out"))?;
        match line.split_at_checked(1) {
            Some(("I", s)) => println!("{s}"),
            Some(("E", s)) => {
                println!("{s}");
                return Ok(());
            }
            Some(("X", s)) => return Err(io::Error::other(s.to_owned())),
            _ => return Err(io::Error::other("Unexpected check response")),
        }
    }
}
#[derive(PartialEq, Clone, Copy)]
enum Stage {
    Connecting,
    Ready,
    Review,
    Preparing,
    Running,
    Permission,
    Stopping,
    Done,
}
struct Live {
    stage: Stage,
    info: String,
    draft: String,
    permission: String,
    output: String,
    scroll: u16,
}
fn transcript(text: &str) -> Vec<Line<'_>> {
    let mut code = false;
    let mut lines = Vec::new();
    for line in text.split('\n') {
        if let Some(lang) = line.trim_start().strip_prefix("```") {
            code = !code;
            if code && !lang.is_empty() {
                lines.push(Line::from(lang).cyan().bold());
            }
        } else if code {
            lines.push(Line::from(line).light_cyan().on_dark_gray());
        } else {
            lines.push(Line::from(line));
        }
    }
    lines
}

impl Live {
    fn update(&mut self, line: &str) -> io::Result<()> {
        use Stage::*;
        match line.split_at_checked(1) {
            Some(("I", s)) => {
                self.info.push_str(s);
                self.info.push('\n')
            }
            Some(("R", _)) if self.stage == Connecting => self.stage = Ready,
            Some(("P", detail)) if self.stage == Running => {
                self.scroll = 0;
                self.permission = detail.to_owned();
                self.stage = Permission;
            }
            Some(("N", "")) => return self.update("T\n"),
            Some(("T", s)) if matches!(self.stage, Running | Stopping | Permission) => {
                if self.output.len() + s.len() > 65536 {
                    return Err(io::Error::other("Output exceeded 64 KiB. Session closed."));
                }
                self.output.push_str(s)
            }
            Some(("E", s)) => {
                self.stage = Done;
                self.info.push_str(s)
            }
            Some(("X", s)) => return Err(io::Error::other(s.to_owned())),
            _ => return Err(io::Error::other("Unexpected provider event")),
        }
        Ok(())
    }
    fn draw(&mut self, f: &mut Frame, provider: &str) {
        let a = f.area();
        if a.width < 54 || a.height < 16 {
            f.render_widget(
                Paragraph::new("Resize to 54 x 16 or larger. Ctrl-Q quits."),
                a,
            );
            return;
        }
        let [title, details, body, draft, bar] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(5),
            Constraint::Min(2),
            Constraint::Length(3),
            Constraint::Length(5),
        ])
        .areas(a);
        f.render_widget(
            Line::from(format!(" SWB   LIVE / {provider}   Native default model"))
                .black()
                .on_cyan()
                .bold(),
            title,
        );
        let wrap = Wrap { trim: false };
        f.render_widget(
            Paragraph::new(self.info.as_str()).wrap(wrap).gray(),
            details,
        );
        let output = Paragraph::new(transcript(&self.output)).wrap(wrap);
        let bottom = output
            .line_count(body.width)
            .saturating_sub(body.height as usize) as u16;
        if self.stage != Stage::Permission {
            self.scroll = self.scroll.min(bottom);
        }
        if self.stage == Stage::Permission {
            let detail = format!("Provider request (untrusted)\n{}", self.permission);
            let panel = Paragraph::new(detail).wrap(wrap).black().on_yellow();
            let max_scroll = panel
                .line_count(body.width)
                .saturating_sub(body.height as usize) as u16;
            f.render_widget(panel.scroll((self.scroll.min(max_scroll), 0)), body);
        } else {
            f.render_widget(output.scroll((bottom - self.scroll, 0)), body);
        }
        let input = Paragraph::new(format!("> {}", self.draft))
            .wrap(wrap)
            .cyan();
        let offset = input.line_count(draft.width).saturating_sub(3) as u16;
        f.render_widget(input.scroll((offset, 0)), draft);
        let msg=match self.stage{
            Stage::Connecting=>"Checking account and quota...",
            Stage::Ready=>"Enter reviews one prompt. Ctrl-Q quits.",
            Stage::Review=>"Verify the intended personal account and quota.\nReload and credit overages must be off.\nNative tool rules apply. Only use a safe folder.\nF8 confirms these settings and sends. Esc back.",
            Stage::Preparing=>"Checking account before submission. Ctrl-C aborts.",
            Stage::Running=>"Personally verified · Running · Ctrl-C cancel",
            Stage::Permission=>"Native permission required. D denies.\nCtrl-C cancels. Granting access is disabled.",
            Stage::Stopping=>"Cancellation requested. Awaiting confirmation.",
            Stage::Done=>"Turn ended. PgUp/PgDn scroll. Ctrl-Q quits."
        };
        f.render_widget(Paragraph::new(msg).yellow().wrap(wrap), bar);
    }
}
pub fn run(terminal: &mut ratatui::DefaultTerminal, provider: &str) -> io::Result<()> {
    let mut bridge = Bridge::connect(provider, "live")?;
    let mut view = Live {
        stage: Stage::Connecting,
        info: format!(
            "Workspace: {}\n",
            std::env::current_dir()?
                .display()
                .to_string()
                .replace(char::is_control, "")
        ),
        draft: String::new(),
        output: String::new(),
        permission: String::new(),
        scroll: 0,
    };
    let mut since = Instant::now();
    loop {
        for _ in 0..32 {
            if view.stage == Stage::Done {
                break;
            }
            match bridge.events.try_recv() {
                Ok(line) if line == "G" && view.stage == Stage::Preparing => {
                    bridge.command("go")?;
                    view.stage = Stage::Running;
                }
                Ok(line) => view.update(&line)?,
                Err(TryRecvError::Empty) => break,
                Err(_) => return Err(io::Error::other("Provider disconnected")),
            }
        }
        if (matches!(view.stage, Stage::Connecting | Stage::Preparing)
            && since.elapsed().as_secs() > 90)
            || (view.stage == Stage::Stopping && since.elapsed().as_secs() > 15)
        {
            return Err(io::Error::other("Provider timeout. Cleanup unconfirmed."));
        }
        terminal.draw(|f| view.draw(f, provider))?;
        if !event::poll(Duration::from_millis(40))? {
            continue;
        }
        let Event::Key(k) = event::read()? else {
            continue;
        };
        if k.kind != KeyEventKind::Press {
            continue;
        }
        let ctrl = k.modifiers.contains(M::CONTROL);
        use Stage::*;
        match k.code {
            K::Char('q') if ctrl && matches!(view.stage, Running | Permission | Stopping) => {
                return Err(io::Error::other(
                    "Disconnected. Native cancellation unconfirmed. Check for completed changes.",
                ))
            }
            K::Char('q') if ctrl => return Ok(()),
            K::Char('c') if ctrl && view.stage == Preparing => return Ok(()),
            K::Char('c') if ctrl && matches!(view.stage, Running | Permission) => {
                bridge.command("cancel")?;
                view.stage = Stopping;
                since = Instant::now()
            }
            K::PageUp => view.scroll = view.scroll.saturating_add(4),
            K::PageDown => view.scroll = view.scroll.saturating_sub(4),
            K::Char('d' | 'D') if view.stage == Permission && !ctrl => {
                bridge.command("deny")?;
                view.stage = Running
            }
            K::Char(c)
                if view.stage == Ready && !ctrl && !c.is_control() && view.draft.len() < 2048 =>
            {
                view.draft.push(c)
            }
            K::Backspace if view.stage == Ready => {
                view.draft.pop();
            }
            K::Enter if view.stage == Ready && !view.draft.trim().is_empty() => view.stage = Review,
            K::Esc if view.stage == Review => view.stage = Ready,
            K::F(8)
                if view.stage == Review
                    && terminal.size()?.width >= 54
                    && terminal.size()?.height >= 16 =>
            {
                bridge.command(&format!("send {}", view.draft))?;
                since = Instant::now();
                view.stage = Preparing
            }
            _ => (),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fenced_code_preserves_layout() {
        let lines = transcript("```rust\nfn main() {\n    run();\n}\n```\n\nDone");
        assert_eq!(lines.len(), 6);
        assert_eq!(lines[2].to_string(), "    run();");
        assert_eq!(lines[5].to_string(), "Done");
    }

    #[test]
    fn provider_text_cannot_switch_into_permission_mode() {
        let mut view = Live {
            stage: Stage::Running,
            info: String::new(),
            draft: String::new(),
            output: String::new(),
            permission: String::new(),
            scroll: 0,
        };
        view.update("TPpermission required").unwrap();
        assert!(view.stage == Stage::Running);
        view.update("Ppermission required").unwrap();
        assert!(view.stage == Stage::Permission);
        assert!(view.update("Pduplicate").is_err());
        view.update("Einterrupted").unwrap();
        assert!(view.stage == Stage::Done);
        assert!(view.update("Pstale").is_err());
    }
}
