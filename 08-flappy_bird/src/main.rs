use macroquad::prelude::*;


const OBSTACLE_SPACING: f32 = 250.0;


struct Bird {
    position: Position,
    size: f32,
    velocity: f32,
    direction: f32,
}

impl Bird {
    fn new(position: Position, size: f32, velocity: f32, direction: f32) -> Self {
        Self {
            position,
            size,
            velocity,
            direction,
        }
    }

    fn default_spawn() -> Self {
        Self::new(
            Position {
                x: screen_width() / 2.0,
                y: screen_height() / 2.0,
            },
            30.0,
            2.0,
            1.0,
        )
    }
}

struct Position {
    x: f32,
    y: f32,
}

impl Position {
    fn new(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
        }
    }
}

struct Obstacle {
    position: Position,
    width: f32,
    height: f32,
    counted: bool,
}

impl Obstacle {
    fn new(position: Position, width: f32, height: f32, counted: bool) -> Self {
        Self {
            position,
            width,
            height,
            counted,
        }
    }
    fn default_spawn() -> Self {
        Self::new(
            Position {
                x: screen_width() - 60.0,
                y: 0.0,
            },
            60.0,
            120.0,
            false,
        )
    }
    fn spaced_spawn(obstacle: &Obstacle, space: f32) -> Self {
        Self::new(
            Position {
                x: obstacle.position.x + space,
                y: obstacle.position.y,
            },
            obstacle.width,
            obstacle.height,
            false,
        )
    }
}

#[macroquad::main("Flappy bird")]
async fn main() {
    let mut birdie = Bird::default_spawn();
    // let mut obstacle = Obstacle::default_spawn();
    let mut obstacles: Vec<Obstacle> = Vec::new(); 
    let mut has_collided = false;
    let mut score = 0;
    reset_game(&mut birdie, &mut obstacles, &mut has_collided, &mut score);
    loop {
        if has_collided {
            // GAME OVER
            clear_background(RED);
            draw_text("GAME OVER!", screen_width()/2.0, screen_width()/2.0, 30.0, BLACK);
            if is_key_pressed(KeyCode::R) {
                reset_game(&mut birdie, &mut obstacles, &mut has_collided, &mut score);
            }

            // show_game_over();
        } else {
            clear_background(BLUE);
            if is_key_pressed(KeyCode::Space) {
                if birdie.position.y >= 30.0 {
                    birdie.velocity = -8.0;
                }
            }
            gravity(&mut birdie);
            move_obstacles(&mut obstacles);
            has_collided = detect_collision(&birdie, &obstacles) || birdie.position.y + birdie.size >= screen_height();
            rescore(&birdie, &mut obstacles, &mut score);
        }
        draw_bird(&birdie);
        draw_obstacle(&obstacles);
        draw_text(format!("Your score: {}", score), 20.0, 20.0, 30.0, BLACK);
        next_frame().await
    }
}

fn draw_bird(bird: &Bird) {
    // Body
    draw_circle(bird.position.x, bird.position.y, bird.size, YELLOW);

    // Beak
    let v1: Vec2 = Vec2 {
        x: bird.position.x,
        y: bird.position.y,
    };
    let v2: Vec2 = Vec2 {
        x: bird.position.x,
        y: bird.position.y + 15.0,
    };
    let v3: Vec2 = Vec2 {
        x: bird.position.x + 45.0,
        y: bird.position.y,
    };
    draw_triangle(v1, v2, v3, ORANGE);

    // Eye
    draw_circle(bird.position.x + 12.0, bird.position.y - 15.0, 10.0, WHITE);
    draw_circle(bird.position.x + 12.0, bird.position.y - 15.0, 5.0, BLACK);

    // Wings
    // let v4: Vec2 = Vec2 {
    //     x: bird.position.x,
    //     y: bird.position.y + 35.0,
    // };
    // let v5: Vec2 = Vec2 {
    //     x: bird.position.x - 50.0,
    //     y: bird.position.y,
    // };
    // draw_triangle(v1, v4, v5, BLACK);
}

fn draw_obstacle(obstacles: &Vec<Obstacle>) {
    for obstacle in obstacles {
        draw_rectangle(
            obstacle.position.x,
            obstacle.position.y,
            obstacle.width,
            obstacle.height,
            GREEN,
        );
        draw_rectangle(
            obstacle.position.x - 10.0,
            obstacle.height,
            obstacle.width + 20.0,
            15.0,
            GREEN,
        );
    }
}

fn gravity(bird: &mut Bird) {
    if bird.position.y <= screen_height() - bird.size {
        bird.velocity += 0.4;
        bird.position.y += bird.velocity;
    } else {
        bird.velocity = 0.0;
        bird.position.y = screen_height() - bird.size;
    }
}

fn move_obstacles(obstacles: &mut Vec<Obstacle>) {
    // Move every obstacle first
    for obstacle in obstacles.iter_mut() {
        obstacle.position.x -= 10.0;
    }

    // Find the rightmost position
    let mut rightmost_x = obstacles
        .iter()
        .max_by(|a, b| a.position.x.total_cmp(&b.position.x))
        .map(|obstacle| obstacle.position.x)
        .unwrap_or(0.0);

    // Recycle off-screen obstacles
    for obstacle in obstacles.iter_mut() {
        if obstacle.position.x + obstacle.width + 10.0 <= 0.0 {
            rightmost_x += OBSTACLE_SPACING;
            obstacle.position.x = rightmost_x;
            obstacle.counted = false;
        }
    }
}
fn detect_collision(bird: &Bird, obstacles: &Vec<Obstacle>) -> bool {
    let bird_circle = Circle::new(bird.position.x, bird.position.y, bird.size);
    let mut collided = false;
    for obstacle in obstacles {
        let obstacle_rect = Rect::new(
            obstacle.position.x,
            obstacle.position.y,
            obstacle.width,
            obstacle.height,
        );
        if bird_circle.overlaps_rect(&obstacle_rect) {
            collided = true;
            break;
        }
    }
    return collided;
}

fn rescore(bird: &Bird, obstacles:&mut Vec<Obstacle>,score: &mut u32) {
    // Check birdie's center with Obstacle's right
    for obstacle in obstacles {    
        if !obstacle.counted && (bird.position.x >= obstacle.position.x + obstacle.width) {
            *score += 1;
            obstacle.counted = true;
        }
    }
}

fn reset_game(
    bird: &mut Bird,
    obstacles: &mut Vec<Obstacle>,
    has_collided: &mut bool,
    score: &mut u32,
) {
    *bird = Bird::default_spawn();
    obstacles.clear();

    let spacing = OBSTACLE_SPACING;
    let count = (screen_width() / spacing).ceil() as usize + 2;

    obstacles.push(Obstacle::default_spawn());

    for _ in 1..count {
        let next = Obstacle::spaced_spawn(
            obstacles.last().unwrap(),
            spacing,
        );
        obstacles.push(next);
    }

    *has_collided = false;
    *score = 0;
}
