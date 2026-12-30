use macroquad::prelude::*;

use super::bird::Bird;
use super::model::Particle;

pub(crate) fn spawn_particles(particles: &mut Vec<Particle>, bird: &Bird, impact: bool) {
    let count = if impact { 22 } else { 5 };
    for i in 0..count {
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

pub(crate) fn update_particles(particles: &mut Vec<Particle>, dt: f32) {
    for particle in particles.iter_mut() {
        particle.life -= dt;
        particle.velocity.y += 220.0 * dt;
        particle.position += particle.velocity * dt;
        particle.angle += 180.0 * dt;
    }
    particles.retain(|particle| particle.life > 0.0);
}

pub(crate) fn draw_particles(particles: &[Particle]) {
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
