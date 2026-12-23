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

const WIDTH: i16 = 50;
const HEIGHT: i16 = 15;
const MIN_ROWS: u16 = 20;
const LEFT_FACE: i16 = 2;
const RIGHT_FACE: i16 = WIDTH - 3;
const TICK: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Player {
    One,
    Two,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Phase {
    Ready,
    Rally,
    Won(Player),
}

#[derive(Debug)]
struct Game {
    phase: Phase,
    paddles: [i16; 2],
    x: i16,
    y: i16,
    dx: i16,
    dy: i16,
}

impl Game {
    fn new() -> Self {
        Self {
            phase: Phase::Ready,
            paddles: [HEIGHT / 2; 2],
            x: 3,
            y: 3,
            dx: 1,
            dy: 1,
        }
    }

    fn serve(&mut self) {
        if self.phase != Phase::Rally {
            *self = Self {
                phase: Phase::Rally,
                ..Self::new()
            };
        }
    }

    fn move_paddle(&mut self, player: Player, dy: i16) {
        if self.phase == Phase::Rally {
            let centre = &mut self.paddles[match player {
                Player::One => 0,
                Player::Two => 1,
            }];
            *centre = (*centre + dy).clamp(1, HEIGHT - 2);
        }
    }

    fn tick(&mut self) {
        if self.phase != Phase::Rally {
            return;
        }
        // Judge a return at the ball's current row, as in the original.
        let side = match (self.x, self.dx) {
            (LEFT_FACE, -1) => Some((0, Player::Two)),
            (RIGHT_FACE, 1) => Some((1, Player::One)),
            _ => None,
        };
        if let Some((paddle, winner)) = side {
            if (self.y - self.paddles[paddle]).abs() > 1 {
                self.phase = Phase::Won(winner);
                return;
            }
            self.dx = -self.dx;
        }
        if self.y == 0 || self.y == HEIGHT - 1 {
            self.dy = -self.dy;
        }
        self.x += self.dx;
        self.y += self.dy;
    }

    fn frame(&self) -> Vec<String> {
        let mut rows = vec![
            format!(" PONG CLI  /  v{}", env!("CARGO_PKG_VERSION")),
            String::new(),
        ];
        for y in 0..HEIGHT {
            let mut row = String::with_capacity(WIDTH as usize);
            for x in 0..WIDTH {
                row.push(if x == 1 || x == WIDTH - 2 {
                    let player = usize::from(x != 1);
                    if (y - self.paddles[player]).abs() <= 1 {
                        'X'
                    } else {
                        '|'
                    }
                } else if self.phase != Phase::Ready && (x, y) == (self.x, self.y) {
                    'O'
                } else if x == WIDTH / 2 && y % 2 == 0 {
                    ':'
                } else {
                    ' '
                });
            }
            rows.push(row);
        }
        rows.push(String::new());
        rows.push(
            match self.phase {
                Phase::Ready => " Press Enter to serve",
                Phase::Rally => " In play | First miss loses",
                Phase::Won(Player::One) => " Player 1 wins | Enter to play again",
                Phase::Won(Player::Two) => " Player 2 wins | Enter to play again",
            }
            .into(),
        );
        rows.push(" P1: W/S   P2: Up/Down   Q or Esc: quit".into());
        rows
    }
}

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
    fn enter_serves_and_does_not_reset_an_active_rally() {
        let mut game = Game::new();
        game.serve();
        game.tick();
        game.serve();
        assert_eq!((game.phase, game.x, game.y), (Phase::Rally, 4, 4));
    }

    #[test]
    fn paddles_move_independently_and_stay_inside_the_court() {
        let mut game = Game::new();
        game.serve();
        for _ in 0..HEIGHT {
            game.move_paddle(Player::One, -1);
            game.move_paddle(Player::Two, 1);
        }
        assert_eq!(game.paddles, [1, HEIGHT - 2]);
    }

    #[test]
    fn ball_reflects_off_both_horizontal_walls() {
        let mut game = Game::new();
        game.serve();
        game.y = 0;
        game.dy = -1;
        game.tick();
        assert_eq!((game.y, game.dy), (1, 1));
        game.y = HEIGHT - 1;
        game.tick();
        assert_eq!((game.y, game.dy), (HEIGHT - 2, -1));
    }

    #[test]
    fn paddle_edges_count_as_hits_in_both_directions() {
        let mut game = Game::new();
        game.serve();
        for (x, dx, y) in [(LEFT_FACE, -1, 6), (RIGHT_FACE, 1, 8)] {
            (game.x, game.dx, game.y) = (x, dx, y);
            game.tick();
            assert_eq!((game.phase, game.x, game.dx), (Phase::Rally, x - dx, -dx));
        }
    }

    #[test]
    fn either_miss_ends_the_round_and_restart_resets_all_state() {
        let mut game = Game::new();
        game.serve();
        for (x, dx, winner) in [(LEFT_FACE, -1, Player::Two), (RIGHT_FACE, 1, Player::One)] {
            game.paddles = [10, 9];
            (game.x, game.dx, game.y) = (x, dx, 2);
            game.tick();
            game.tick();
            assert_eq!((game.phase, game.x, game.y), (Phase::Won(winner), x, 2));
            game.serve();
            assert_eq!(
                (game.phase, game.x, game.y, game.paddles),
                (Phase::Rally, 3, 3, [7, 7])
            );
        }
    }

    #[test]
    fn frame_fits_a_minimum_size_terminal() {
        let frame = Game::new().frame();
        assert_eq!(frame.len(), usize::from(MIN_ROWS));
        assert!(
            frame
                .iter()
                .all(|row| row.trim_end().len() < WIDTH as usize)
        );
    }

    #[test]
    fn undersized_terminal_does_not_serve_but_can_quit() {
        let mut game = Game::new();
        let key = |code| KeyEvent::new(code, KeyModifiers::NONE);
        assert!(handle_key(&mut game, key(KeyCode::Enter), false));
        assert_eq!(game.phase, Phase::Ready);
        assert!(!handle_key(&mut game, key(KeyCode::Esc), false));
    }
}
