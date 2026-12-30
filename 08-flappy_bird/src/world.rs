use macroquad::prelude::*;

use super::model::{ground_y, Cloud, Obstacle, GROUND_HEIGHT};

pub(crate) fn draw_obstacles(obstacles: &Vec<Obstacle>) {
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

        draw_rectangle(x, y, w, h, base);
        draw_rectangle(x + 8.0, y, 10.0, h, highlight);
        draw_rectangle(x + w - 14.0, y, 14.0, h, shadow);
        draw_rectangle_lines(x, y, w, h, 2.0, border);
        draw_rectangle(x - 10.0, cap_y, w + 20.0, 15.0, base);
        draw_rectangle(x - 3.0, cap_y + 3.0, 12.0, 9.0, highlight);
        draw_rectangle(x - 10.0, cap_y + 10.0, w + 20.0, 5.0, shadow);
        draw_rectangle_lines(x - 10.0, cap_y, w + 20.0, 15.0, 2.0, border);
    }
}

pub(crate) fn draw_clouds(clouds: &Vec<Cloud>) {
    let white = Color::from_rgba(249, 252, 255, 255);
    let shadow = Color::from_rgba(220, 238, 248, 255);

    for cloud in clouds {
        let x = cloud.position.x;
        let y = cloud.position.y;
        let s = cloud.size;

        draw_ellipse(x, y + s * 0.2, s * 1.5, s * 0.52, 0.0, shadow);
        draw_ellipse(x - s * 0.85, y, s * 0.65, s * 0.57, 0.0, white);
        draw_ellipse(x - s * 0.13, y - s * 0.45, s * 0.8, s * 0.78, 0.0, white);
        draw_ellipse(x + s * 0.72, y - s * 0.18, s * 0.67, s * 0.62, 0.0, white);
        draw_ellipse(x, y + s * 0.05, s * 1.37, s * 0.47, 0.0, white);
    }
}

pub(crate) fn draw_sky() {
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

pub(crate) fn draw_hills() {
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

pub(crate) fn draw_ground(offset: f32) {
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
