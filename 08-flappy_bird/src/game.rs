use macroquad::audio::{load_sound, play_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;

use super::bird::{draw_bird, gravity, Bird};
use super::effects::{draw_particles, spawn_particles, update_particles};
use super::model::{ground_y, Cloud, GameState, Obstacle, Particle};
use super::ui::{draw_game_over_screen, draw_hud, draw_ready_screen};
use super::update::{
    detect_collision, move_clouds, move_obstacles, rescore, reset_game,
};
use super::world::{
    draw_clouds, draw_ground, draw_hills, draw_obstacles, draw_sky,
};

struct Game {
    font: Option<Font>,
    flap_sound: Option<Sound>,
    score_sound: Option<Sound>,
    collision_sound: Option<Sound>,
    high_score: u32,
    state: GameState,
    bird: Bird,
    obstacles: Vec<Obstacle>,
    clouds: Vec<Cloud>,
    has_collided: bool,
    score: u32,
    particles: Vec<Particle>,
    ground_offset: f32,
    shake_timer: f32,
    score_timer: f32,
    ready_time: f32,
}

impl Game {
    async fn new() -> Self {
        let mut game = Self {
            font: load_ttf_font("assets/Nunito-Bold.ttf").await.ok(),
            flap_sound: load_sound("assets/flap.wav").await.ok(),
            score_sound: load_sound("assets/score.wav").await.ok(),
            collision_sound: load_sound("assets/collision.wav").await.ok(),
            high_score: 0,
            state: GameState::Ready,
            bird: Bird::default_spawn(),
            obstacles: Vec::new(),
            clouds: Vec::new(),
            has_collided: false,
            score: 0,
            particles: Vec::new(),
            ground_offset: 0.0,
            shake_timer: 0.0,
            score_timer: 0.0,
            ready_time: 0.0,
        };
        game.reset();
        game
    }

    fn reset(&mut self) {
        reset_game(
            &mut self.state,
            &mut self.bird,
            &mut self.obstacles,
            &mut self.has_collided,
            &mut self.score,
            &mut self.clouds,
        );
    }

    fn update(&mut self, dt: f32) {
        self.shake_timer = (self.shake_timer - dt).max(0.0);
        self.score_timer = (self.score_timer - dt).max(0.0);
        update_particles(&mut self.particles, dt);

        match self.state {
            GameState::Ready => self.update_ready(dt),
            GameState::Playing => self.update_playing(dt),
            GameState::GameOver => self.update_game_over(),
        }
    }

    fn update_ready(&mut self, dt: f32) {
        self.ready_time += dt;
        if is_key_pressed(KeyCode::Space) {
            self.state = GameState::Playing;
        }
    }

    fn update_playing(&mut self, dt: f32) {
        if is_key_pressed(KeyCode::Space) && self.bird.position.y >= 30.0 {
            self.bird.velocity = -480.0;
            self.bird.flap_timer = 0.2;
            spawn_particles(&mut self.particles, &self.bird, false);
            if let Some(sound) = self.flap_sound.as_ref() {
                play_sound(sound, PlaySoundParams { looped: false, volume: 0.45 });
            }
        }

        self.bird.flap_timer = (self.bird.flap_timer - get_frame_time()).max(0.0);
        gravity(&mut self.bird);
        let speed = (300.0 + (self.score / 5) as f32 * 25.0).min(500.0);
        self.ground_offset = (self.ground_offset + speed * dt) % 40.0;
        move_obstacles(&mut self.obstacles, self.score);
        move_clouds(&mut self.clouds);
        self.has_collided = detect_collision(&self.bird, &self.obstacles)
            || self.bird.position.y + self.bird.size >= ground_y();

        if self.has_collided {
            self.state = GameState::GameOver;
            self.shake_timer = 0.18;
            spawn_particles(&mut self.particles, &self.bird, true);
            if let Some(sound) = self.collision_sound.as_ref() {
                play_sound(sound, PlaySoundParams { looped: false, volume: 0.55 });
            }
        } else {
            let previous_score = self.score;
            rescore(&self.bird, &mut self.obstacles, &mut self.score);
            if self.score > previous_score {
                self.score_timer = 0.25;
                if let Some(sound) = self.score_sound.as_ref() {
                    play_sound(sound, PlaySoundParams { looped: false, volume: 0.5 });
                }
            }
        }
    }

    fn update_game_over(&mut self) {
        if is_key_pressed(KeyCode::R) {
            self.particles.clear();
            self.ground_offset = 0.0;
            self.shake_timer = 0.0;
            self.score_timer = 0.0;
            self.ready_time = 0.0;
            self.reset();
        }
    }

    fn draw(&mut self) {
        clear_background(SKYBLUE);
        draw_sky();
        let shake = self.shake_timer / 0.18 * 5.0;
        let offset = vec2(
            (self.shake_timer * 170.0).sin(),
            (self.shake_timer * 213.0).cos(),
        ) * shake;
        set_camera(&Camera2D {
            target: vec2(screen_width() / 2.0, screen_height() / 2.0) - offset,
            zoom: vec2(2.0 / screen_width(), 2.0 / screen_height()),
            ..Default::default()
        });
        draw_clouds(&self.clouds);
        draw_hills();
        let idle = matches!(self.state, GameState::Ready);
        draw_bird(
            &self.bird,
            if idle {
                (self.ready_time * 3.0).sin() * 7.0
            } else {
                0.0
            },
            idle,
        );
        draw_particles(&self.particles);
        if !matches!(self.state, GameState::Ready) {
            draw_obstacles(&self.obstacles);
        }
        draw_ground(self.ground_offset);
        set_default_camera();

        if self.score > self.high_score {
            self.high_score = self.score;
        }
        match self.state {
            GameState::Ready => draw_ready_screen(self.high_score, self.font.as_ref()),
            GameState::Playing => {
                draw_hud(self.score, self.high_score, self.font.as_ref(), self.score_timer)
            }
            GameState::GameOver => {
                if self.shake_timer <= 0.0 && self.particles.is_empty() {
                    draw_game_over_screen(self.score, self.high_score, self.font.as_ref());
                }
            }
        }
    }
}

pub(crate) async fn run() {
    let mut game = Game::new().await;
    loop {
        let dt = get_frame_time();
        game.update(dt);
        game.draw();
        next_frame().await;
    }
}
