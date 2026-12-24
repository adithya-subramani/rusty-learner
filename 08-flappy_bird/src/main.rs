use macroquad::prelude::*;

struct Bird {
    position: Position,
    size: f32,
    velocity: f32,
    direction: f32,
}

struct Position {
    x: f32,
    y: f32,
}

struct Obstacle {
    position: Position,
    width: f32,
    height: f32,
}

#[macroquad::main("Flappy bird")]
async fn main() {
    let mut birdie = Bird {
        position: Position {
            x: screen_width() / 2.0,
            y: screen_height() / 2.0,
        },
        size: 30.0,
        velocity: 2.0,
        direction: 1.0,
    };
    let mut obstacle = Obstacle {
        position: Position {
            x: screen_width() - 60.0,
            y: 0.0,
        },
        width: 60.0,
        height: 120.0,
    };
    println!("Screen width: {} and height: {}",screen_width(), screen_height());
    loop {
        clear_background(BLUE);
        let score = 22;
        draw_text(format!("Your score: {}",score), 20.0, 20.0, 30.0, BLACK);
        if is_key_pressed(KeyCode::Space) {
            if birdie.position.y>= 30.0 {
                birdie.velocity = -8.0;
                // birdie.position.y -= birdie.velocity;
            }
        }
        gravity(&mut birdie);
        paint_scenery(&mut obstacle);
        draw_bird(&birdie);
        draw_obstacle(&obstacle);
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

fn draw_obstacle(obstacle: &Obstacle) {
    draw_rectangle(obstacle.position.x, obstacle.position.y, obstacle.width, obstacle.height, GREEN);
    draw_rectangle(obstacle.position.x - 10.0, obstacle.height, obstacle.width + 20.0, 15.0, GREEN);
}

fn gravity(bird: &mut Bird) {        
    if bird.position.y<= screen_height() - bird.size {
        bird.velocity += 0.4;
        bird.position.y += bird.velocity;
    } else {
        bird.velocity = 0.0;
        bird.position.y = screen_height() - bird.size;
    }
}

fn paint_scenery(obstacle: &mut Obstacle) {
    if obstacle.position.x + obstacle.width <= 0.0 {
        obstacle.position.x = screen_width() - obstacle.width;
    } else {
        obstacle.position.x -=10.0;
    }
}