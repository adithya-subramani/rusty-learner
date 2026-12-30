use macroquad::prelude::*;

pub(crate) const OBSTACLE_SPACING: f32 = 250.0;
pub(crate) const GROUND_HEIGHT: f32 = 35.0;

pub(crate) fn ground_y() -> f32 {
    screen_height() - GROUND_HEIGHT
}

pub(crate) fn rotate_point(x: f32, y: f32, angle: f32) -> Vec2 {
    let radians = angle.to_radians();

    vec2(
        x * radians.cos() - y * radians.sin(),
        x * radians.sin() + y * radians.cos(),
    )
}

pub(crate) enum GameState {
    Ready,
    Playing,
    GameOver,
}

pub(crate) struct Position {
    pub(crate) x: f32,
    pub(crate) y: f32,
}

impl Position {
    pub(crate) fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

pub(crate) enum ObstacleAnchor {
    Top,
    Bottom,
}

pub(crate) struct Obstacle {
    pub(crate) position: Position,
    pub(crate) width: f32,
    pub(crate) height: f32,
    pub(crate) counted: bool,
    pub(crate) anchor: ObstacleAnchor,
}

impl Obstacle {
    pub(crate) fn new(
        position: Position,
        width: f32,
        height: f32,
        counted: bool,
        anchor: ObstacleAnchor,
    ) -> Self {
        Self {
            position,
            width,
            height,
            counted,
            anchor,
        }
    }

    pub(crate) fn spawn_at(x: f32, width: f32) -> Self {
        let height = rand::gen_range(80.0, 300.0);

        let (anchor, y) = if rand::gen_range(0, 2) == 0 {
            (ObstacleAnchor::Top, 0.0)
        } else {
            (ObstacleAnchor::Bottom, ground_y() - height)
        };

        Self::new(Position::new(x, y), width, height, false, anchor)
    }

    pub(crate) fn default_spawn() -> Self {
        Self::spawn_at(screen_width() - 60.0, 60.0)
    }

    pub(crate) fn spaced_spawn(obstacle: &Obstacle, space: f32) -> Self {
        Self::spawn_at(obstacle.position.x + space, obstacle.width)
    }

    pub(crate) fn cap_y(&self) -> f32 {
        match self.anchor {
            ObstacleAnchor::Top => self.position.y + self.height,
            ObstacleAnchor::Bottom => self.position.y - 15.0,
        }
    }
}

pub(crate) struct Cloud {
    pub(crate) position: Position,
    pub(crate) size: f32,
}

impl Cloud {
    pub(crate) fn new(position: Position, size: f32) -> Self {
        Self { position, size }
    }

    pub(crate) fn spawn_random() -> Self {
        let x = rand::gen_range(80.0, screen_width() - 80.0);
        let y = rand::gen_range(80.0, screen_height() - 80.0);
        let size = rand::gen_range(10.0, 50.0);
        Self::new(Position::new(x, y), size)
    }
}

pub(crate) struct Particle {
    pub(crate) position: Vec2,
    pub(crate) velocity: Vec2,
    pub(crate) life: f32,
    pub(crate) duration: f32,
    pub(crate) size: f32,
    pub(crate) color: Color,
    pub(crate) angle: f32,
}
