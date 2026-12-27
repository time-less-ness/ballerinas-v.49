//! One body on its feet. It stands still most of the time; its head turns quickly and then holds still.

use super::*;
use crate::form::rig::STANCE;

pub fn walk(b: &mut Bird, k: &Build, crowd: Vec2, dt: f32) {
    b.timer -= dt;
    // ---- what next?
    if b.timer <= 0.0 {
        let u = b.dice.u();
        (b.task, b.timer) = match b.task {
            Task::Stand if u < 0.45 => (Task::Peck, b.dice.between(0.5, 2.2) * k.hip.sqrt().max(0.4) * 2.0),
            Task::Stand | Task::Peck if u < 0.85 => (Task::Step, 6.0),
            _ => (Task::Stand, b.dice.between(0.5, 3.0)),
        };
        if b.task == Task::Step {
            let own = Vec2::from_angle(b.heading.0 + b.dice.between(-1.2, 1.2)) * b.dice.between(1.5, 7.0) * k.hip;
            b.goal = b.at + (own + crowd * k.hip * 6.0).extend(0.0).xzy();
        }
    }
    // ---- where to
    let to = (b.goal - b.at).xz();
    let run = b.task == Task::Run;
    let goes = (b.task == Task::Step && to.length() > 0.6 * k.hip) || run;
    if b.task == Task::Step && !goes {
        b.timer = b.timer.min(0.0);
    }
    let away = if goes { short(b.heading.0, to.y.atan2(to.x)) } else { 0.0 };
    b.heading.to(b.heading.0 + away, if run { 9.0 } else { 5.0 }, dt);
    // it turns before it goes
    let speed = if goes { k.walk * if run { 4.5 } else { 1.0 } * (1.3 - away.abs()).clamp(0.0, 1.0) } else { 0.0 };
    let v = b.v.xz().length();
    let v = v + (speed - v) * (1.0 - (-7.0 * dt).exp());
    b.v = b.ahead() * v;
    // ---- feet
    if k.hops && !run {
        // the phase is the hop: up for a part of it, and it only goes forward in the air
        const UP: f32 = 0.55;
        let on = v > 0.1 * k.walk || b.phase > 0.0;
        let x = if on { b.phase + dt / 0.30 } else { 0.0 };
        b.phase = if x >= 1.0 { if goes { x - 1.0 } else { 0.0 } } else { x };
        let t = (b.phase / UP).min(1.0);
        if b.phase < UP && on {
            b.at += b.v * 2.2 / UP * dt;
        }
        b.at.y = b.floor + 0.9 * k.hip * 4.0 * t * (1.0 - t);
        b.stride.to(0.0, 12.0, dt);
    } else {
        b.at += b.v * dt;
        b.at.y = b.floor;
        let stride = if run { 0.95 } else { 0.55 } * (v / k.walk).min(1.0);
        b.stride.to(stride, 12.0, dt);
        // so many strides that the foot on the ground does not slide
        let half = (b.stride.0 * k.hip).max(0.08 * k.hip);
        b.phase = (b.phase + std::f32::consts::TAU * v * STANCE / (2.0 * half) * dt).rem_euclid(std::f32::consts::TAU);
    }
    // ---- head
    let small = (0.3 / k.hip.sqrt()).clamp(0.4, 1.6);
    let peck = b.task == Task::Peck && v < 0.3 * k.walk;
    // some short pecks at one spot, not one long bow
    let nip = 0.80 + 0.20 * (b.timer * 9.0 * small).sin();
    b.down.to(if peck { nip } else { 0.0 }, 11.0 * small, dt);
    b.bout -= dt;
    if b.bout <= 0.0 {
        b.bout = b.dice.between(0.35, 2.4);
        b.look_to = if goes || peck { b.dice.between(-0.25, 0.25) } else { b.dice.between(-1.35, 1.35) };
    }
    b.look.to(b.look_to, 22.0 * small, dt);
    // ---- the rest comes back from the flight
    b.power.to(0.0, 10.0, dt);
    b.roll.to(0.0, 10.0, dt);
    b.pitch.to(0.0, 10.0, dt);
    b.brake.to(0.0, 6.0, dt);
    b.fold.to(0.0, 6.0, dt);
    b.raise.to(0.0, 6.0, dt);
}
