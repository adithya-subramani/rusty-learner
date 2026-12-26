use macroquad::prelude::*;
use macroquad::audio::{load_sound, play_sound, PlaySoundParams};

const OBSTACLE_SPACING: f32 = 250.0;
const GROUND_HEIGHT: f32 = 35.0;

fn ground_y() -> f32 {
    screen_height() - GROUND_HEIGHT
}

enum GameState {
    Ready,
    Playing,
    GameOver,
}

struct Bird {
    position: Position,
    size: f32,
    velocity: f32,
    direction: f32,
    flap_timer: f32,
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

    fn default_spawn() -> Self {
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

struct Position {
    x: f32,
    y: f32,
}

impl Position {
    fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

enum ObstacleAnchor {
    Top,
    Bottom,
}

struct Obstacle {
    position: Position,
    width: f32,
    height: f32,
    counted: bool,
    anchor: ObstacleAnchor,
}

impl Obstacle {
    fn new(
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
    fn spawn_at(x: f32, width: f32) -> Self {
        let height = rand::gen_range(80.0, 300.0);

        let (anchor, y) = if rand::gen_range(0, 2) == 0 {
            (ObstacleAnchor::Top, 0.0)
        } else {
            (ObstacleAnchor::Bottom, ground_y() - height)
        };

        Self::new(Position::new(x, y), width, height, false, anchor)
    }
    fn default_spawn() -> Self {
        Self::spawn_at(screen_width() - 60.0, 60.0)
    }
    fn spaced_spawn(obstacle: &Obstacle, space: f32) -> Self {
        Self::spawn_at(obstacle.position.x + space, obstacle.width)
    }
    fn cap_y(&self) -> f32 {
        match self.anchor {
            ObstacleAnchor::Top => self.position.y + self.height,
            ObstacleAnchor::Bottom => self.position.y - 15.0,
        }
    }
}

struct Cloud {
    position: Position,
    size: f32,
}

impl Cloud {
    fn new(position: Position, size: f32) -> Self {
        Self { position, size }
    }
    fn spawn_random() -> Self {
        let x = rand::gen_range(80.0, screen_width() - 80.0);
        let y = rand::gen_range(80.0, screen_height() - 80.0);
        let size = rand::gen_range(10.0, 50.0);
        Self::new(Position::new(x, y), size)
    }
}

#[macroquad::main("Flappy bird")]
async fn main() {
    let font = load_ttf_font("assets/Nunito-Bold.ttf").await.ok();
    let flap_sound = load_sound("assets/flap.wav").await.ok();
    let score_sound = load_sound("assets/score.wav").await.ok();
    let collision_sound = load_sound("assets/collision.wav").await.ok();
    let mut high_score = 0;
    let mut game_state = GameState::Ready;
    let mut birdie = Bird::default_spawn();
    let mut obstacles: Vec<Obstacle> = Vec::new();
    let mut clouds: Vec<Cloud> = Vec::new();
    let mut has_collided = false;
    let mut score = 0;
    let mut particles: Vec<Particle> = Vec::new();
    let mut ground_offset = 0.0_f32;
    let mut shake_timer = 0.0_f32;
    let mut score_timer = 0.0_f32;
    let mut ready_time = 0.0_f32;
    reset_game(
        &mut game_state,
        &mut birdie,
        &mut obstacles,
        &mut has_collided,
        &mut score,
        &mut clouds,
    );
    loop {
        let dt = get_frame_time();
        shake_timer = (shake_timer - dt).max(0.0);
        score_timer = (score_timer - dt).max(0.0);
        update_particles(&mut particles, dt);
        match game_state {
            GameState::Ready => {
                ready_time += dt;
                if is_key_pressed(KeyCode::Space) {
                    game_state = GameState::Playing;
                }
            }
            GameState::Playing => {
                if is_key_pressed(KeyCode::Space) {
                    if birdie.position.y >= 30.0 {
                        birdie.velocity = -480.0;
                        birdie.flap_timer = 0.2;
                        spawn_particles(&mut particles, &birdie, false);
                        if let Some(sound) = flap_sound.as_ref() {
                            play_sound(sound, PlaySoundParams { looped: false, volume: 0.45 });
                        }
                    }
                }
                birdie.flap_timer = (birdie.flap_timer - get_frame_time()).max(0.0);
                gravity(&mut birdie);
                let speed = (300.0 + (score / 5) as f32 * 25.0).min(500.0);
                ground_offset = (ground_offset + speed * dt) % 40.0;
                move_obstacles(&mut obstacles, score);
                move_clouds(&mut clouds);
                has_collided = detect_collision(&birdie, &obstacles)
                    || birdie.position.y + birdie.size >= ground_y();
                if has_collided {
                    game_state = GameState::GameOver;
                    shake_timer = 0.18;
                    spawn_particles(&mut particles, &birdie, true);
                    if let Some(sound) = collision_sound.as_ref() {
                        play_sound(sound, PlaySoundParams { looped: false, volume: 0.55 });
                    }
                } else {
                    let previous_score = score;
                    rescore(&birdie, &mut obstacles, &mut score);
                    if score > previous_score {
                        score_timer = 0.25;
                        if let Some(sound) = score_sound.as_ref() {
                            play_sound(sound, PlaySoundParams { looped: false, volume: 0.5 });
                        }
                    }
                }
            }
            GameState::GameOver => {
                if is_key_pressed(KeyCode::R) {
                    particles.clear();
                    ground_offset = 0.0;
                    shake_timer = 0.0;
                    score_timer = 0.0;
                    ready_time = 0.0;
                    reset_game(
                        &mut game_state,
                        &mut birdie,
                        &mut obstacles,
                        &mut has_collided,
                        &mut score,
                        &mut clouds,
                    );
                }
            }
        }
        clear_background(SKYBLUE);
        draw_sky();
        // Shake the world, not the UI or collision coordinates.
        let shake = shake_timer / 0.18 * 5.0;
        let offset = vec2((shake_timer * 170.0).sin(), (shake_timer * 213.0).cos()) * shake;
        set_camera(&Camera2D {
            target: vec2(screen_width() / 2.0, screen_height() / 2.0) - offset,
            zoom: vec2(2.0 / screen_width(), 2.0 / screen_height()),
            ..Default::default()
        });
        draw_clouds(&clouds);
        draw_hills();
        let idle = matches!(game_state, GameState::Ready);
        draw_bird(
            &birdie,
            if idle {
                (ready_time * 3.0).sin() * 7.0
            } else {
                0.0
            },
            idle,
        );
        draw_particles(&particles);
        if !matches!(game_state, GameState::Ready) {
            draw_obstacles(&obstacles);
        }
        draw_ground(ground_offset);
        set_default_camera();
        if score > high_score {
            high_score = score;
        }
        match game_state {
            GameState::Ready => draw_ready_screen(high_score, font.as_ref()),
            GameState::Playing => draw_hud(score, high_score, font.as_ref(), score_timer),
            GameState::GameOver => {
                // Allow the impact burst to finish before covering the world.
                if shake_timer <= 0.0 && particles.is_empty() {
                    draw_game_over_screen(score, high_score, font.as_ref());
                }
            }
        }
        next_frame().await
    }
}

fn draw_bird(bird: &Bird, bob: f32, idle: bool) {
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

fn rotate_point(x: f32, y: f32, angle: f32) -> Vec2 {
    let radians = angle.to_radians();

    vec2(
        x * radians.cos() - y * radians.sin(),
        x * radians.sin() + y * radians.cos(),
    )
}

fn draw_obstacles(obstacles: &Vec<Obstacle>) {
    let base = Color::from_rgba(101, 184, 93, 255);
    let highlight = Color::from_rgba(157, 217, 129, 255);
    let shadow = Color::from_rgba(67, 156, 82, 255);
    let border = Color::from_rgba(56, 139, 73, 255);

    for obstacle in obstacles {
        let x = obstacle.position.x;
        let y = obstacle.position.y;
        let w = obstacle.width;
        let h = obstacle.height;
        let cap_y = obstacle.cap_y();

        // Pipe body
        draw_rectangle(x, y, w, h, base);

        // Highlight
        draw_rectangle(x + 8.0, y, 10.0, h, highlight);

        // Shadow
        draw_rectangle(x + w - 14.0, y, 14.0, h, shadow);

        // Body outline
        draw_rectangle_lines(x, y, w, h, 2.0, border);

        // Pipe cap
        draw_rectangle(x - 10.0, cap_y, w + 20.0, 15.0, base);

        // Cap highlight
        draw_rectangle(x - 3.0, cap_y + 3.0, 12.0, 9.0, highlight);

        // Cap shadow
        draw_rectangle(x - 10.0, cap_y + 10.0, w + 20.0, 5.0, shadow);

        // Cap outline
        draw_rectangle_lines(x - 10.0, cap_y, w + 20.0, 15.0, 2.0, border);
    }
}

fn draw_clouds(clouds: &Vec<Cloud>) {
    let white = Color::from_rgba(249, 252, 255, 255);
    let shadow = Color::from_rgba(220, 238, 248, 255);

    for cloud in clouds {
        let x = cloud.position.x;
        let y = cloud.position.y;
        let s = cloud.size;

        // Soft bottom shadow
        draw_ellipse(x, y + s * 0.2, s * 1.5, s * 0.52, 0.0, shadow);

        // Left puff
        draw_ellipse(x - s * 0.85, y, s * 0.65, s * 0.57, 0.0, white);

        // Main puff
        draw_ellipse(x - s * 0.13, y - s * 0.45, s * 0.8, s * 0.78, 0.0, white);

        // Right puff
        draw_ellipse(x + s * 0.72, y - s * 0.18, s * 0.67, s * 0.62, 0.0, white);

        // Smooth connecting base
        draw_ellipse(x, y + s * 0.05, s * 1.37, s * 0.47, 0.0, white);
    }
}

fn gravity(bird: &mut Bird) {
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

fn move_obstacles(obstacles: &mut Vec<Obstacle>, score: u32) {
    let obstacle_speed = (300.0 + (((score / 5) as f32) * 25.0)).min(500.0);
    // Move every obstacle first
    for obstacle in obstacles.iter_mut() {
        obstacle.position.x -= obstacle_speed * get_frame_time();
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
            *obstacle = Obstacle::spawn_at(rightmost_x, obstacle.width);
        }
    }
}

fn move_clouds(clouds: &mut Vec<Cloud>) {
    let cloud_speed = 30.0;
    // Move every cloud first
    for cloud in clouds.iter_mut() {
        cloud.position.x -= cloud_speed * get_frame_time();
    }

    // Recycle off-screen clouds
    for cloud in clouds.iter_mut() {
        if cloud.position.x + cloud.size * 1.5 <= 0.0 {
            let mut c = Cloud::spawn_random();
            c.position.x = screen_width() + c.size * 1.5;
            *cloud = c;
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
    return collided;
}

fn rescore(bird: &Bird, obstacles: &mut Vec<Obstacle>, score: &mut u32) {
    // Check birdie's center with Obstacle's right
    for obstacle in obstacles {
        if !obstacle.counted && (bird.position.x >= obstacle.position.x + obstacle.width) {
            *score += 1;
            obstacle.counted = true;
        }
    }
}

fn reset_game(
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

fn draw_sky() {
    let top = Color::from_rgba(121, 201, 245, 255);
    let bottom = Color::from_rgba(208, 237, 249, 255);
    let strip_height = screen_height() / 100.0;
    for i in 0..100 {
        let t = i as f32 / 99.0;
        let color = Color::new(
            top.r + (bottom.r - top.r) * t,
            top.g + (bottom.g - top.g) * t,
            top.b + (bottom.b - top.b) * t,
            1.0,
        );
        draw_rectangle(
            0.0,
            i as f32 * strip_height,
            screen_width(),
            strip_height + 1.0,
            color,
        );
    }
}

fn draw_hills() {
    let w = screen_width();
    let y = ground_y();
    let distant = Color::from_rgba(177, 220, 195, 255);
    let near = Color::from_rgba(141, 203, 167, 255);
    for i in 0..4 {
        draw_ellipse(i as f32 * w / 3.0, y, w * 0.23, 120.0, 0.0, distant);
    }
    for i in 0..3 {
        draw_ellipse(w * 0.15 + i as f32 * w * 0.4, y, w * 0.27, 65.0, 0.0, near);
    }
}

fn draw_ground(offset: f32) {
    let y = ground_y();
    let w = screen_width();
    let soil = Color::from_rgba(232, 199, 139, 255);
    let grass = Color::from_rgba(101, 184, 93, 255);
    let grass_light = Color::from_rgba(157, 217, 129, 255);
    let soil_shadow = Color::from_rgba(209, 174, 116, 255);
    draw_rectangle(0.0, y, w, GROUND_HEIGHT, soil);
    draw_rectangle(0.0, y, w, 9.0, grass);
    draw_rectangle(0.0, y, w, 3.0, grass_light);
    let mut x = 10.0 - offset - 40.0;
    while x < w {
        draw_rectangle(x, y + 18.0, 12.0, 3.0, soil_shadow);
        draw_rectangle(x + 17.0, y + 27.0, 8.0, 3.0, soil_shadow);
        x += 40.0;
    }
}

fn draw_centered_text(text: &str, y: f32, size: u16, color: Color, font: Option<&Font>) {
    let dimensions = measure_text(text, font, size, 1.0);
    draw_text_ex(
        text,
        (screen_width() - dimensions.width) / 2.0,
        y,
        TextParams {
            font,
            font_size: size,
            color,
            ..Default::default()
        },
    );
}

fn draw_hud(score: u32, high_score: u32, font: Option<&Font>, timer: f32) {
    let dark = Color::from_rgba(49, 87, 108, 255);
    let score_text = score.to_string();
    let size = (52.0 + (timer / 0.25 * std::f32::consts::PI).sin() * 12.0) as u16;
    draw_centered_text(&score_text, 63.0, size, dark, font);
    draw_centered_text(&score_text, 60.0, size, WHITE, font);
    draw_centered_text(&format!("Best: {}", high_score), 87.0, 20, dark, font);
}

fn draw_ready_screen(high_score: u32, font: Option<&Font>) {
    let cx = screen_width() / 2.0;
    let cy = screen_height() / 2.0;
    let dark = Color::from_rgba(49, 87, 108, 255);
    draw_centered_text("Flappy Bird", cy - 110.0, 52, dark, font);
    draw_rectangle(
        cx - 120.0,
        cy + 59.0,
        240.0,
        48.0,
        Color::from_rgba(35, 65, 82, 255),
    );
    draw_rectangle(cx - 120.0, cy + 55.0, 240.0, 48.0, dark);
    draw_centered_text("SPACE TO PLAY", cy + 86.0, 24, WHITE, font);
    draw_centered_text(
        &format!("Best score: {}", high_score),
        cy + 140.0,
        22,
        dark,
        font,
    );
}

fn draw_game_over_screen(score: u32, high_score: u32, font: Option<&Font>) {
    let cx = screen_width() / 2.0;
    let cy = screen_height() / 2.0;
    let dark = Color::from_rgba(49, 87, 108, 255);
    let muted = Color::from_rgba(99, 129, 149, 255);
    let panel = Color::from_rgba(249, 252, 255, 255);
    let green = Color::from_rgba(67, 156, 82, 255);
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::from_rgba(20, 45, 64, 110),
    );
    draw_rectangle(
        cx - 170.0,
        cy - 132.0,
        340.0,
        280.0,
        Color::from_rgba(20, 45, 64, 70),
    );
    draw_rectangle(cx - 170.0, cy - 140.0, 340.0, 280.0, panel);
    draw_centered_text("Game over!", cy - 85.0, 40, dark, font);
    draw_centered_text("SCORE", cy - 43.0, 18, muted, font);
    draw_centered_text(&score.to_string(), cy + 2.0, 48, dark, font);
    draw_centered_text(&format!("Best: {}", high_score), cy + 35.0, 24, muted, font);
    draw_rectangle(cx - 140.0, cy + 65.0, 280.0, 48.0, green);
    draw_centered_text("PRESS R TO RETRY", cy + 96.0, 24, WHITE, font);
}

struct Particle {
    position: Vec2,
    velocity: Vec2,
    life: f32,
    duration: f32,
    size: f32,
    color: Color,
    angle: f32,
}

fn spawn_particles(particles: &mut Vec<Particle>, bird: &Bird, impact: bool) {
    let count = if impact { 22 } else { 5 };
    for i in 0..count {
        // Deterministic variation keeps visual effects separate from obstacle RNG.
        let phase = i as f32 * 2.399963;
        let direction = vec2(phase.cos(), phase.sin());
        let duration = if impact {
            0.35 + (i % 5) as f32 * 0.045
        } else {
            0.28 + i as f32 * 0.035
        };
        let velocity = if impact {
            direction * (90.0 + (i % 7) as f32 * 20.0)
        } else {
            vec2(-95.0 - i as f32 * 12.0, 45.0 + direction.y * 55.0)
        };
        particles.push(Particle {
            position: vec2(
                bird.position.x - if impact { 0.0 } else { 23.0 },
                bird.position.y + direction.y * 9.0,
            ),
            velocity,
            life: duration,
            duration,
            size: 3.0 + (i % 4) as f32,
            color: if i % 2 == 0 {
                Color::from_rgba(255, 211, 78, 255)
            } else {
                Color::from_rgba(255, 241, 182, 255)
            },
            angle: phase.to_degrees(),
        });
    }
}

fn update_particles(particles: &mut Vec<Particle>, dt: f32) {
    for particle in particles.iter_mut() {
        particle.life -= dt;
        particle.velocity.y += 220.0 * dt;
        particle.position += particle.velocity * dt;
        particle.angle += 180.0 * dt;
    }
    particles.retain(|particle| particle.life > 0.0);
}

fn draw_particles(particles: &[Particle]) {
    for particle in particles {
        let remaining = (particle.life / particle.duration).clamp(0.0, 1.0);
        let mut color = particle.color;
        color.a = remaining;
        draw_ellipse(
            particle.position.x,
            particle.position.y,
            particle.size * remaining,
            particle.size * 0.45 * remaining,
            particle.angle,
            color,
        );
    }
}
