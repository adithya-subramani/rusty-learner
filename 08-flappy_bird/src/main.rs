mod bird;
mod effects;
mod game;
mod model;
mod ui;
mod update;
mod world;

#[macroquad::main("Flappy bird")]
async fn main() {
    game::run().await;
}
