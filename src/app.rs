use crossterm::event::{KeyCode as K, KeyEvent, KeyModifiers as M};
use std::collections::VecDeque;

pub const PROVIDERS: [&str; 2] = ["Codex", "Antigravity"];
pub const MODELS: [[&str; 2]; 2] = [["GPT fast", "GPT deep"], ["Gemini Flash", "Gemini Pro"]];
const WORK: &str = "Reading the synthetic project tree and checking the current test coverage. Found a missing case for empty input. Preparing a small regression test for review.";
const DONE: &str = "The simulated checks passed. The empty input now returns an empty result. No files were changed.";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Idle,
    Running,
    Waiting,
    Stopping,
    Cancelled,
    Failed,
}

impl State {
    pub fn label(self) -> &'static str {
        match self {
            Self::Idle => "Ready",
            Self::Running => "Streaming",
            Self::Waiting => "Approve?",
            Self::Stopping => "Stopping",
            Self::Cancelled => "Cancelled",
            Self::Failed => "Error",
        }
    }
    pub fn busy(self) -> bool {
        matches!(self, Self::Running | Self::Waiting | Self::Stopping)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RequestId(u64);

impl RequestId {
    pub fn advance(&mut self) {
        self.0 += 1;
    }
}

impl std::fmt::Display for RequestId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

pub struct Session {
    pub name: String,
    pub provider: usize,
    pub model: usize,
    pub state: State,
    pub draft: String,
    pub log: VecDeque<String>,
    pub scroll: u16,
    pub unread: bool,
    pub request: RequestId,
    words: VecDeque<&'static str>,
    approval: bool,
    fail: bool,
}

impl Session {
    fn new(name: String, provider: usize) -> Self {
        Self {
            name,
            provider,
            model: 0,
            state: State::Idle,
            draft: String::new(),
            log: VecDeque::new(),
            scroll: 0,
            unread: false,
            request: RequestId::default(),
            words: VecDeque::new(),
            approval: false,
            fail: false,
        }
    }
    fn push(&mut self, s: String) {
        if self.log.len() >= 64 {
            self.log.pop_front();
        }
        self.log.push_back(s);
    }
    fn stream(&mut self, text: &'static str) {
        self.words = text.split_whitespace().collect();
        self.state = State::Running;
        self.push(format!("{}  ", PROVIDERS[self.provider]));
    }
    fn send(&mut self) {
        if self.state.busy() || self.draft.trim().is_empty() {
            return;
        }
        let draft = std::mem::take(&mut self.draft);
        self.approval = draft.trim() != "/error" && draft.trim() != "/quick";
        self.fail = draft.trim() == "/error";
        self.scroll = 0;
        self.push(format!("You  {draft}"));
        self.stream(if self.fail {
            "Connecting to the simulated runtime…"
        } else if self.approval {
            WORK
        } else {
            DONE
        });
    }
    fn tick(&mut self) {
        match self.state {
            State::Stopping => {
                self.words.clear();
                self.state = State::Cancelled;
                self.push("Stopped by you.".into())
            }
            State::Running => {
                if let Some(word) = self.words.pop_front() {
                    let last = self.log.back_mut().unwrap();
                    last.push_str(word);
                    last.push(' ');
                }
                if self.words.is_empty() {
                    if self.fail {
                        self.state = State::Failed;
                        self.push("Mock connection lost. Send a new prompt to retry.".into());
                    } else if self.approval {
                        self.request.advance();
                        self.state = State::Waiting;
                        self.push("Write tests/empty.rs?   F4 to review".into());
                    } else {
                        self.state = State::Idle;
                    }
                }
            }
            _ => (),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Panel {
    Main,
    Review(usize, RequestId),
    Help,
    Exit,
}

pub struct App {
    pub sessions: Vec<Session>,
    pub focus: usize,
    pub sidebar: bool,
    pub panel: Panel,
    pub message: String,
}

impl App {
    pub fn demo() -> Self {
        let mut app = Self {
            sessions: vec![],
            focus: 0,
            sidebar: true,
            panel: Panel::Main,
            message: String::new(),
        };
        for (name, p, q) in [
            ("console", 0, ""),
            ("atlas", 1, "Add an empty input test"),
            ("tools", 0, "/quick"),
        ] {
            let mut s = Session::new(name.into(), p);
            s.draft = q.into();
            s.send();
            app.sessions.push(s);
        }
        app
    }
    pub fn tick(&mut self) {
        for (i, s) in self.sessions.iter_mut().enumerate() {
            let before = s.state;
            s.tick();
            if i != self.focus && before != s.state {
                s.unread = true;
            }
        }
    }
    pub fn key(&mut self, k: KeyEvent) -> bool {
        let ctrl = k.modifiers.contains(M::CONTROL);
        let i = self.focus;
        let n = self.sessions.len();
        self.message.clear();
        if self.panel != Panel::Main {
            let panel = self.panel;
            if k.code == K::Esc {
                self.panel = Panel::Main;
                return false;
            }
            match (panel, k.code) {
                (Panel::Exit, K::Enter) => return true,
                (Panel::Review(j, id), K::Char(c @ ('y' | 'n'))) if !ctrl => {
                    let s = &mut self.sessions[i];
                    if i == j && s.request == id && s.state == State::Waiting {
                        s.approval = false;
                        if c == 'y' {
                            s.push("Allowed once.".into());
                            s.stream(DONE)
                        } else {
                            s.state = State::Idle;
                            s.push("Denied. No changes.".into())
                        }
                    }
                    self.panel = Panel::Main
                }
                _ => (),
            }
            return false;
        }
        let s = &mut self.sessions[i];
        match k.code {
            K::Char('q') if ctrl => {
                if self.sessions.iter().any(|s| s.state.busy()) {
                    self.panel = Panel::Exit
                } else {
                    return true;
                }
            }
            K::Char('c') if ctrl => {
                if matches!(s.state, State::Running | State::Waiting) {
                    s.state = State::Stopping
                }
            }
            K::F(1) => self.panel = Panel::Help,
            K::F(2) => self.sidebar = !self.sidebar,
            K::F(3) | K::F(6) => {
                if n == 12 {
                    self.message = "Session limit reached (12).".into()
                } else {
                    let p = if k.code == K::F(3) { 0 } else { 1 };
                    self.sessions
                        .push(Session::new(format!("lab-{}", n + 1), p));
                    self.focus = n;
                }
            }
            K::F(4) => {
                if s.state == State::Waiting {
                    self.panel = Panel::Review(i, s.request)
                } else {
                    self.message = "No request here. Tab to the waiting session.".into()
                }
            }
            K::F(5) => {
                if !s.state.busy() {
                    s.model = 1 - s.model
                } else {
                    self.message = "Change models between turns.".into()
                }
            }
            K::Tab => self.focus = (i + 1) % n,
            K::BackTab => self.focus = (i + n - 1) % n,
            K::PageUp => s.scroll = s.scroll.saturating_add(4),
            K::PageDown => s.scroll = s.scroll.saturating_sub(4),
            K::End => s.scroll = 0,
            K::Enter if k.modifiers.intersects(M::ALT | M::SHIFT) => {
                if s.draft.len() < 2048 {
                    s.draft.push('\n')
                }
            }
            K::Enter => {
                if s.state.busy() {
                    self.message = "Busy · draft kept".into()
                } else {
                    s.send()
                }
            }
            K::Backspace => {
                s.draft.pop();
            }
            K::Char(c) if !ctrl && !c.is_control() => {
                if s.draft.len() + c.len_utf8() <= 2048 {
                    s.draft.push(c)
                } else {
                    self.message = "Draft full".into()
                }
            }
            _ => (),
        }
        self.sessions[self.focus].unread = false;
        false
    }
}
