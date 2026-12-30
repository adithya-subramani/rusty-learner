use macroquad::prelude::*;

pub(crate) fn draw_centered_text(
    text: &str,
    y: f32,
    size: u16,
    color: Color,
    font: Option<&Font>,
) {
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

pub(crate) fn draw_hud(score: u32, high_score: u32, font: Option<&Font>, timer: f32) {
    let dark = Color::from_rgba(49, 87, 108, 255);
    let score_text = score.to_string();
    let size = (52.0 + (timer / 0.25 * std::f32::consts::PI).sin() * 12.0) as u16;
    draw_centered_text(&score_text, 63.0, size, dark, font);
    draw_centered_text(&score_text, 60.0, size, WHITE, font);
    draw_centered_text(&format!("Best: {}", high_score), 87.0, 20, dark, font);
}

pub(crate) fn draw_ready_screen(high_score: u32, font: Option<&Font>) {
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

pub(crate) fn draw_game_over_screen(score: u32, high_score: u32, font: Option<&Font>) {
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
