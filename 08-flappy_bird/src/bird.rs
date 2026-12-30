use macroquad::prelude::*;

use super::model::{ground_y, rotate_point, Position};

pub(crate) struct Bird {
    pub(crate) position: Position,
    pub(crate) size: f32,
    pub(crate) velocity: f32,
    pub(crate) direction: f32,
    pub(crate) flap_timer: f32,
}

impl Bird {
    fn new(position: Position, size: f32, velocity: f32, direction: f32) -> Self {
        Self {
            position,
            size,
            velocity,
            direction,
            flap_timer: 0.0,
        }
    }

    pub(crate) fn default_spawn() -> Self {
        Self::new(
            Position {
                x: screen_width() / 2.0,
                y: screen_height() / 2.0,
            },
            30.0,
            120.0,
            1.0,
        )
    }
}

pub(crate) fn draw_bird(bird: &Bird, bob: f32, idle: bool) {
    let x = bird.position.x;
    let y = bird.position.y + bob;
    let s = bird.size / 30.0;

    let tilt = if idle {
        0.0
    } else {
        (bird.velocity / 12.0).clamp(-25.0, 65.0)
    };

    let point = |dx: f32, dy: f32| vec2(x, y) + rotate_point(dx * s, dy * s, tilt);

    let body = Color::from_rgba(255, 211, 78, 255);
    let belly = Color::from_rgba(255, 241, 182, 255);
    let wing = Color::from_rgba(230, 161, 38, 255);
    let tail = Color::from_rgba(223, 160, 35, 255);
    let beak = Color::from_rgba(240, 124, 50, 255);
    let pupil = Color::from_rgba(37, 42, 50, 255);
    let cheek = Color::from_rgba(244, 162, 103, 255);

    // Tail
    draw_triangle(
        point(-19.0, -6.0),
        point(-43.0, -19.0),
        point(-37.0, 8.0),
        tail,
    );

    // Oval body
    draw_ellipse(x, y, 30.0 * s, 25.0 * s, tilt, body);

    // Belly
    let p = point(5.0, 10.0);
    draw_ellipse(p.x, p.y, 22.0 * s, 14.0 * s, tilt, belly);

    let progress = 1.0 - bird.flap_timer / 0.2;
    let oscillation = (progress * std::f32::consts::TAU).sin();
    let wing_angle = -18.0 + oscillation * 30.0;

    // Wing
    let p = point(-13.0, 5.0);
    draw_ellipse(p.x, p.y, 17.0 * s, 10.0 * s, wing_angle + tilt, wing);

    // Eye
    let p = point(14.0, -10.0);
    draw_ellipse(p.x, p.y, 10.0 * s, 12.0 * s, tilt, WHITE);

    // Pupil
    let p = point(17.0, -10.0);
    draw_circle(p.x, p.y, 5.5 * s, pupil);

    // Eye highlight
    let p = point(19.0, -13.0);
    draw_circle(p.x, p.y, 2.0 * s, WHITE);

    // Beak
    draw_triangle(point(25.0, -3.0), point(42.0, 4.0), point(25.0, 10.0), beak);

    let p = point(25.0, 3.5);
    draw_ellipse(p.x, p.y, 4.0 * s, 6.5 * s, tilt, beak);

    // Cheek
    let p = point(15.0, 9.0);
    draw_ellipse(p.x, p.y, 5.0 * s, 3.0 * s, tilt, cheek);
}

pub(crate) fn gravity(bird: &mut Bird) {
    let dt = get_frame_time();

    // Gravity changes velocity
    bird.velocity += 1440.0 * dt;

    // Velocity changes position
    bird.position.y += bird.velocity * dt;

    if bird.position.y < bird.size {
        bird.velocity = 0.0;
        bird.position.y = bird.size;
    }

    if bird.position.y > ground_y() - bird.size {
        bird.velocity = 0.0;
        bird.position.y = ground_y() - bird.size;
    }
}
