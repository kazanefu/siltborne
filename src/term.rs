//! Terminal plugins used instead of Clione's `TerminalInputPlugin` and
//! `TerminalRenderPlugin`.
//!
//! - Input additionally reports the mouse, ignores letter case, and drops key repeats.
//! - Output reuses Clione's `TerminalRenderer` on its own thread, so that a slow
//!   terminal skips frames instead of slowing the game, wraps every frame in a
//!   synchronized update, and supports double-width characters.

use clione::prelude::*;
use crossterm::event::{self, Event, KeyCode as CtKey, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind};
use std::{
    collections::HashSet,
    io::{self, Write},
    sync::mpsc::{Receiver, SyncSender, sync_channel},
    thread::JoinHandle,
    time::Duration,
};

/// Marks the cell covered by the right half of a double-width character.
pub const WIDE_TAIL: char = '\u{E000}';

#[derive(Default)]
pub struct Mouse {
    pub col: i32,
    pub row: i32,
    pub left: bool,
    pub right: bool,
    pub clicked: bool,
    pub right_clicked: bool,
    pub moved: bool,
    pub wheel: i32,
}

pub struct InputTerminal {
    held: HashSet<CtKey>,
    active: bool,
}

pub struct TermInputPlugin;

impl Plugin for TermInputPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<InputEvent>();
        app.insert_resource(InputTerminal { held: HashSet::new(), active: true });
        crossterm::terminal::enable_raw_mode().expect("raw mode");
        crossterm::execute!(io::stdout(), event::EnableMouseCapture).expect("mouse capture");
        app.add_systems(ScheduleStage::PreInput, poll);
        app.add_exit_hook(|w| {
            w.resource_mut::<InputTerminal>().unwrap().restore();
        });
    }
}

impl InputTerminal {
    fn restore(&mut self) {
        if std::mem::take(&mut self.active) {
            let _ = crossterm::execute!(io::stdout(), event::DisableMouseCapture);
            let _ = crossterm::terminal::disable_raw_mode();
        }
    }
}

impl Drop for InputTerminal {
    fn drop(&mut self) {
        self.restore();
    }
}

fn convert(code: CtKey) -> Option<Key> {
    Some(match code {
        CtKey::Char(c) => Key::Char(c),
        CtKey::Enter => Key::Enter,
        CtKey::Esc => Key::Escape,
        CtKey::Backspace => Key::Backspace,
        CtKey::Up => Key::Up,
        CtKey::Down => Key::Down,
        CtKey::Left => Key::Left,
        CtKey::Right => Key::Right,
        CtKey::Tab | CtKey::BackTab => Key::Code(KeyCode::Tab),
        CtKey::Delete => Key::Code(KeyCode::Delete),
        _ => return None,
    })
}

fn poll(ctx: &mut SystemContext) {
    let term = ctx.resource_mut::<InputTerminal>().unwrap();
    let mouse = ctx.resource_mut::<Mouse>().unwrap();
    let mut out = ctx.message_writer::<InputEvent>();
    (mouse.clicked, mouse.right_clicked, mouse.moved, mouse.wheel) = (false, false, false, 0);
    let mut key = |k: Key, state: ButtonState| {
        out.write(InputEvent::Keyboard(KeyboardEvent { key: k, key_code: None, modifiers: KeyboardModifiers::default(), state }));
    };
    let mut resized = None;
    let mut quit = false;
    for _ in 0..256 {
        if !matches!(event::poll(Duration::ZERO), Ok(true)) {
            break;
        }
        let Ok(ev) = event::read() else { break };
        match ev {
            Event::Key(k) => {
                // Shift or Caps Lock must not change which key is held.
                let code = match k.code {
                    CtKey::Char(c) => CtKey::Char(c.to_ascii_lowercase()),
                    other => other,
                };
                if code == CtKey::Char('c') && k.modifiers.contains(KeyModifiers::CONTROL) {
                    quit = true;
                    continue;
                }
                let Some(name) = convert(code) else { continue };
                if k.kind == KeyEventKind::Release {
                    term.held.remove(&code);
                    key(name, ButtonState::Released);
                } else if term.held.insert(code) {
                    key(name, ButtonState::Pressed);
                }
            }
            Event::Mouse(m) => {
                (mouse.col, mouse.row) = (i32::from(m.column), i32::from(m.row));
                mouse.moved = true;
                match m.kind {
                    MouseEventKind::Down(MouseButton::Left) => (mouse.left, mouse.clicked) = (true, true),
                    MouseEventKind::Up(MouseButton::Left) => mouse.left = false,
                    MouseEventKind::Down(MouseButton::Right) => (mouse.right, mouse.right_clicked) = (true, true),
                    MouseEventKind::Up(MouseButton::Right) => mouse.right = false,
                    MouseEventKind::ScrollUp => mouse.wheel -= 1,
                    MouseEventKind::ScrollDown => mouse.wheel += 1,
                    _ => {}
                }
            }
            Event::Resize(w, h) => resized = Some(Size::new(w, h)),
            Event::FocusLost => {
                for c in term.held.drain() {
                    if let Some(name) = convert(c) {
                        key(name, ButtonState::Released);
                    }
                }
                (mouse.left, mouse.right) = (false, false);
            }
            _ => {}
        }
    }
    if let Some(s) = resized {
        out.write(InputEvent::Resize(s));
    }
    if quit {
        out.write(InputEvent::Quit);
    }
}

/// Collects one rendered frame and presents it at once.
struct FrameWriter {
    buf: Vec<u8>,
}

impl Write for FrameWriter {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.buf.extend_from_slice(data);
        Ok(data.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        if self.buf.is_empty() {
            return Ok(());
        }
        let text = present(&String::from_utf8_lossy(&self.buf));
        self.buf.clear();
        let mut out = io::stdout().lock();
        out.write_all(text.as_bytes())?;
        out.flush()
    }
}

/// Removes the wide-character markers and adds synchronized-update marks.
fn present(frame: &str) -> String {
    let mut s = String::with_capacity(frame.len() + 16);
    s.push_str("\x1b[?2026h");
    s.extend(frame.chars().filter(|c| *c != WIDE_TAIL));
    s.push_str("\x1b[?2026l");
    s
}

pub struct Screenwriter {
    tx: Option<SyncSender<Frame>>,
    thread: Option<JoinHandle<()>>,
}

impl Screenwriter {
    fn close(&mut self) {
        self.tx = None;
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Drop for Screenwriter {
    fn drop(&mut self) {
        self.close();
    }
}

fn write_frames(rx: Receiver<Frame>) {
    let mut r = TerminalRenderer::new(FrameWriter { buf: Vec::new() });
    let _ = r.disable_wrap().and_then(|_| r.enter_alternate_screen()).and_then(|_| r.hide_cursor());
    let mut size = None;
    for f in rx {
        if size.replace(f.size()) != Some(f.size()) {
            // The terminal may have reflowed: wipe it and redraw everything.
            let _ = io::stdout().write_all(b"\x1b[0m\x1b[2J");
            r.invalidate();
            let _ = r.hide_cursor();
        }
        if r.render(&f).is_err() {
            return;
        }
    }
    // Dropping the renderer restores the terminal.
}

pub struct TermRenderPlugin;

impl Plugin for TermRenderPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(windows)]
        crossterm::ansi_support::supports_ansi(); // also enables escape sequences
        let (tx, rx) = sync_channel(0);
        let thread = std::thread::spawn(move || write_frames(rx));
        app.insert_resource(Screenwriter { tx: Some(tx), thread: Some(thread) });
        app.add_systems(ScheduleStage::Render, |ctx: &mut SystemContext| {
            let frame = ctx.resource::<OutputFrame>().unwrap();
            let w = ctx.resource::<Screenwriter>().unwrap();
            // Only succeeds while the thread is idle; otherwise this frame is skipped.
            if let Some(tx) = &w.tx {
                let _ = tx.try_send(frame.frame.clone());
            }
        });
        app.add_exit_hook(|w| w.resource_mut::<Screenwriter>().unwrap().close());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_characters_keep_the_columns_aligned() {
        let mut out = Vec::new();
        let mut r = TerminalRenderer::new(&mut out);
        let mut f = Frame::new(Size::new(4, 1));
        for (i, c) in ['水', WIDE_TAIL, 'a', 'b'].into_iter().enumerate() {
            f.set(Vec2i::new(i as i32, 0), Cell::new(c));
        }
        r.render(&f).unwrap();
        drop(r);
        let s = present(&String::from_utf8(out).unwrap());
        assert!(s.contains("水ab"));
        assert!(s.starts_with("\x1b[?2026h"));
    }
}
