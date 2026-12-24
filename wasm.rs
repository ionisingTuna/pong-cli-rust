#![cfg(target_arch = "wasm32")]

mod game;

use game::{Game, Phase, Player};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct WebPong(Game);

#[wasm_bindgen]
impl WebPong {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self(Game::new())
    }

    pub fn cols() -> u16 {
        game::WIDTH as u16
    }

    pub fn rows() -> u16 {
        game::MIN_ROWS
    }

    pub fn tick_ms() -> u32 {
        game::TICK_MS
    }

    pub fn serve(&mut self) {
        self.0.serve();
    }

    pub fn reset(&mut self) {
        self.0 = Game::new();
    }

    pub fn move_paddle(&mut self, player: u8, direction: i16) {
        let player = match player {
            1 => Player::One,
            2 => Player::Two,
            _ => return,
        };
        self.0.move_paddle(player, direction.signum());
    }

    pub fn tick(&mut self) {
        self.0.tick();
    }

    pub fn status(&self) -> String {
        match self.0.phase {
            Phase::Ready => "Ready to serve",
            Phase::Rally => "Rally in progress",
            Phase::Won(Player::One) => "Player 1 wins",
            Phase::Won(Player::Two) => "Player 2 wins",
        }
        .into()
    }

    pub fn frame(&self) -> String {
        self.0
            .frame()
            .iter()
            .map(|row| row.trim_end())
            .collect::<Vec<_>>()
            .join("\r\n")
    }
}
