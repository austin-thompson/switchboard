use super::*;
use crossterm::event::{KeyCode::*, KeyEvent, KeyModifiers};
use ratatui::backend::TestBackend;

fn press(app: &mut App, code: event::KeyCode) {
    assert!(!app.key(KeyEvent::new(code, KeyModifiers::NONE)));
}

fn advance(app: &mut App) {
    for _ in 0..50 {
        app.tick();
    }
}

#[test]
fn background_approval_does_not_take_focus_or_input() {
    let mut app = App::demo();
    press(&mut app, Char('a'));
    advance(&mut app);
    assert_eq!(app.focus, 0);
    assert!(app.sessions[1].unread);
    assert_eq!(app.sessions[1].state, State::Waiting);
    assert_eq!(app.sessions[2].state, State::Idle);
    press(&mut app, Tab);
    press(&mut app, Char('y'));
    assert_eq!(app.sessions[1].state, State::Waiting);
    press(&mut app, F(4));
    press(&mut app, Tab);
    assert_eq!(app.focus, 1);
    press(&mut app, Char('n'));
    assert_eq!(app.sessions[1].state, State::Idle);
    assert_eq!(app.sessions[1].draft, "y");
    press(&mut app, BackTab);
    assert_eq!(app.sessions[0].draft, "a");
}

#[test]
fn stale_request_cannot_authorize_a_new_one() {
    let mut app = App::demo();
    advance(&mut app);
    press(&mut app, Tab);
    press(&mut app, F(4));
    app.sessions[1].request.advance();
    press(&mut app, Char('y'));
    assert_eq!(app.sessions[1].state, State::Waiting);
    press(&mut app, F(4));
    press(&mut app, Char('y'));
    assert_eq!(app.sessions[1].state, State::Running);
    advance(&mut app);
    assert_eq!(app.sessions[1].state, State::Idle);
}

#[test]
fn cancellation_and_failure_are_local() {
    let mut app = App::demo();
    press(&mut app, Tab);
    app.key(KeyEvent::new(Char('c'), KeyModifiers::CONTROL));
    assert_eq!(app.sessions[1].state, State::Stopping);
    app.tick();
    assert_eq!(app.sessions[1].state, State::Cancelled);
    assert_eq!(app.sessions[2].state, State::Running);
    app.sessions[1].draft = "/error".into();
    press(&mut app, Enter);
    advance(&mut app);
    assert_eq!(app.sessions[1].state, State::Failed);
    press(&mut app, F(6));
    press(&mut app, F(5));
    let new = &app.sessions[app.focus];
    assert_eq!((new.provider, new.model), (1, 1));
    assert!(new.log.is_empty());
}

#[test]
fn narrow_render_preserves_state_and_hides_sidebar() {
    let mut app = App::demo();
    for (w, h) in [(100, 25), (40, 12), (20, 5)] {
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        term.draw(|f| draw(f, &mut app)).unwrap();
        let text: String = term
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert_eq!(text.contains("SESSIONS"), w >= 78);
        assert_eq!(text.contains("Antigravity Streaming"), w >= 78);
        assert!(app.sidebar);
        assert_eq!(app.focus, 0);
    }
}

#[test]
fn scroll_is_independent_and_output_is_bounded() {
    let mut app = App::demo();
    for _ in 0..40 {
        app.sessions[0].draft = "/quick".into();
        press(&mut app, Enter);
        advance(&mut app);
    }
    assert_eq!(app.sessions[0].log.len(), 64);
    press(&mut app, PageUp);
    press(&mut app, Tab);
    assert_eq!(app.sessions[1].scroll, 0);
    press(&mut app, BackTab);
    assert_eq!(app.sessions[0].scroll, 4);
    press(&mut app, End);
    assert_eq!(app.sessions[0].scroll, 0);
}

#[test]
fn approval_requires_the_waiting_owner_and_current_request() {
    for owner in 0..3 {
        for current in [true, false] {
            for answer in ['y', 'n'] {
                let mut app = App::demo();
                advance(&mut app);
                app.focus = 1;
                app.panel = Panel::Review(owner, app.sessions[1].request);
                if !current {
                    app.sessions[1].request.advance();
                }
                press(&mut app, Char(answer));
                let expected = match (owner, current, answer) {
                    (1, true, 'y') => State::Running,
                    (1, true, 'n') => State::Idle,
                    _ => State::Waiting,
                };
                assert_eq!(
                    app.sessions[1].state, expected,
                    "{owner} {current} {answer}"
                );
                assert!(app.panel == Panel::Main);
            }
        }
    }
}
