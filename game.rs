pub(crate) const WIDTH: i16 = 50;
pub(crate) const HEIGHT: i16 = 15;
pub(crate) const MIN_ROWS: u16 = 20;
const LEFT_FACE: i16 = 2;
const RIGHT_FACE: i16 = WIDTH - 3;
pub(crate) const TICK_MS: u32 = 100;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Player {
    One,
    Two,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Phase {
    Ready,
    Rally,
    Won(Player),
}

#[derive(Debug)]
pub(crate) struct Game {
    pub(crate) phase: Phase,
    paddles: [i16; 2],
    x: i16,
    y: i16,
    dx: i16,
    dy: i16,
}

impl Game {
    pub(crate) fn new() -> Self {
        Self {
            phase: Phase::Ready,
            paddles: [HEIGHT / 2; 2],
            x: 3,
            y: 3,
            dx: 1,
            dy: 1,
        }
    }

    pub(crate) fn serve(&mut self) {
        if self.phase != Phase::Rally {
            *self = Self {
                phase: Phase::Rally,
                ..Self::new()
            };
        }
    }

    pub(crate) fn move_paddle(&mut self, player: Player, dy: i16) {
        if self.phase == Phase::Rally {
            let centre = &mut self.paddles[match player {
                Player::One => 0,
                Player::Two => 1,
            }];
            *centre = (*centre + dy).clamp(1, HEIGHT - 2);
        }
    }

    pub(crate) fn tick(&mut self) {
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

    pub(crate) fn frame(&self) -> Vec<String> {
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
}
