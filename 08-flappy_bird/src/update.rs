use macroquad::prelude::*;

use super::bird::Bird;
use super::model::{Cloud, GameState, Obstacle, OBSTACLE_SPACING};

pub(crate) fn move_obstacles(obstacles: &mut Vec<Obstacle>, score: u32) {
    let obstacle_speed = (300.0 + (((score / 5) as f32) * 25.0)).min(500.0);
    for obstacle in obstacles.iter_mut() {
        obstacle.position.x -= obstacle_speed * get_frame_time();
    }

    let mut rightmost_x = obstacles
        .iter()
        .max_by(|a, b| a.position.x.total_cmp(&b.position.x))
        .map(|obstacle| obstacle.position.x)
        .unwrap_or(0.0);

    for obstacle in obstacles.iter_mut() {
        if obstacle.position.x + obstacle.width + 10.0 <= 0.0 {
            rightmost_x += OBSTACLE_SPACING;
            *obstacle = Obstacle::spawn_at(rightmost_x, obstacle.width);
        }
    }
}

pub(crate) fn move_clouds(clouds: &mut Vec<Cloud>) {
    let cloud_speed = 30.0;
    for cloud in clouds.iter_mut() {
        cloud.position.x -= cloud_speed * get_frame_time();
    }

    for cloud in clouds.iter_mut() {
        if cloud.position.x + cloud.size * 1.5 <= 0.0 {
            let mut c = Cloud::spawn_random();
            c.position.x = screen_width() + c.size * 1.5;
            *cloud = c;
        }
    }
}

pub(crate) fn detect_collision(bird: &Bird, obstacles: &Vec<Obstacle>) -> bool {
    let bird_circle = Circle::new(bird.position.x, bird.position.y, bird.size);
    let mut collided = false;
    for obstacle in obstacles {
        let obstacle_rect = Rect::new(
            obstacle.position.x,
            obstacle.position.y,
            obstacle.width,
            obstacle.height,
        );
        let obstacle_end_rect = Rect::new(
            obstacle.position.x - 10.0,
            obstacle.cap_y(),
            obstacle.width + 20.0,
            15.0,
        );
        if bird_circle.overlaps_rect(&obstacle_rect)
            || bird_circle.overlaps_rect(&obstacle_end_rect)
        {
            collided = true;
            break;
        }
    }
    collided
}

pub(crate) fn rescore(bird: &Bird, obstacles: &mut Vec<Obstacle>, score: &mut u32) {
    for obstacle in obstacles {
        if !obstacle.counted && (bird.position.x >= obstacle.position.x + obstacle.width) {
            *score += 1;
            obstacle.counted = true;
        }
    }
}

pub(crate) fn reset_game(
    game_state: &mut GameState,
    bird: &mut Bird,
    obstacles: &mut Vec<Obstacle>,
    has_collided: &mut bool,
    score: &mut u32,
    clouds: &mut Vec<Cloud>,
) {
    *game_state = GameState::Ready;
    *bird = Bird::default_spawn();
    obstacles.clear();
    clouds.clear();

    let spacing = OBSTACLE_SPACING;
    let count = (screen_width() / spacing).ceil() as usize + 2;

    obstacles.push(Obstacle::default_spawn());

    for _ in 1..count {
        let next = Obstacle::spaced_spawn(obstacles.last().unwrap(), spacing);
        obstacles.push(next);

        let c = Cloud::spawn_random();
        clouds.push(c);
    }

    *has_collided = false;
    *score = 0;
}
