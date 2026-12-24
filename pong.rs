use std::{
    io::{self, IsTerminal, Write},
    time::{Duration, Instant},
};

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    execute, queue,
    style::Print,
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};

mod game;
use game::{Game, MIN_ROWS, Phase, Player, TICK_MS, WIDTH};

const TICK: Duration = Duration::from_millis(TICK_MS as u64);

struct Terminal;

impl Terminal {
    fn enter(out: &mut impl Write) -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        let guard = Self;
        execute!(out, EnterAlternateScreen, Hide)?;
        Ok(guard)
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
        let _ = execute!(io::stdout(), Show, LeaveAlternateScreen);
    }
}

fn fits((cols, rows): (u16, u16)) -> bool {
    cols >= WIDTH as u16 && rows >= MIN_ROWS
}

fn draw(out: &mut impl Write, game: &Game, size: (u16, u16)) -> io::Result<()> {
    queue!(out, MoveTo(0, 0), Clear(ClearType::All))?;
    if fits(size) {
        for (y, row) in game.frame().iter().enumerate() {
            // Avoid writing the final column so narrow terminals never auto-wrap.
            queue!(out, MoveTo(0, y as u16), Print(row.trim_end()))?;
        }
    } else if size.1 > 0 && size.0 > 1 {
        let warning = "Resize to 50 x 20 (Q quits)";
        queue!(
            out,
            Print(&warning[..warning.len().min(usize::from(size.0 - 1))])
        )?;
    }
    out.flush()
}

fn handle_key(game: &mut Game, key: KeyEvent, room: bool) -> bool {
    if key.kind == KeyEventKind::Release {
        return true;
    }
    match key.code {
        KeyCode::Esc | KeyCode::Char('q' | 'Q') => return false,
        KeyCode::Char('c' | 'C') if key.modifiers.contains(KeyModifiers::CONTROL) => return false,
        _ if !room => (),
        KeyCode::Enter if key.kind == KeyEventKind::Press => game.serve(),
        KeyCode::Char('w' | 'W') => game.move_paddle(Player::One, -1),
        KeyCode::Char('s' | 'S') => game.move_paddle(Player::One, 1),
        KeyCode::Up => game.move_paddle(Player::Two, -1),
        KeyCode::Down => game.move_paddle(Player::Two, 1),
        _ => (),
    }
    true
}

fn run(out: &mut impl Write) -> io::Result<()> {
    let _terminal = Terminal::enter(out)?;
    let mut game = Game::new();
    let mut size = terminal::size()?;
    let mut next = Instant::now() + TICK;
    draw(out, &game, size)?;
    loop {
        let mut redraw = false;
        if event::poll(next.saturating_duration_since(Instant::now()))? {
            match event::read()? {
                Event::Key(key) => {
                    let phase = game.phase;
                    if !handle_key(&mut game, key, fits(size)) {
                        return Ok(());
                    }
                    if phase != game.phase {
                        next = Instant::now() + TICK;
                    }
                    redraw = true;
                }
                Event::Resize(cols, rows) => {
                    size = (cols, rows);
                    next = Instant::now() + TICK;
                    redraw = true;
                }
                _ => (),
            }
        }
        let now = Instant::now();
        if now >= next {
            if fits(size) && game.phase == Phase::Rally {
                game.tick();
                redraw = true;
            }
            // A stalled terminal should not cause a burst of unseen ball moves.
            next = now + TICK;
        }
        if redraw {
            draw(out, &game, size)?;
        }
    }
}

fn main() -> io::Result<()> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(io::Error::other("Pong needs an interactive terminal."));
    }
    run(&mut io::stdout())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undersized_terminal_does_not_serve_but_can_quit() {
        let mut game = Game::new();
        let key = |code| KeyEvent::new(code, KeyModifiers::NONE);
        assert!(handle_key(&mut game, key(KeyCode::Enter), false));
        assert_eq!(game.phase, Phase::Ready);
        assert!(!handle_key(&mut game, key(KeyCode::Esc), false));
    }
}
