// Sword hero: WASD to move (turns smoothly to face travel), Space to jump, J/K/E to slash.
// The sword is a separate model attached to the right-hand bone; the attack drives its local rotation
// with a smoothstep arc, spawns slash VFX and hits drones inside the forward radius.
fn tick(ctx) {
    let dt = ctx.dt();
    let speed = ctx.prop_num("speed", 6.2);
    let accel = ctx.prop_num("accel", 16.0) * dt;
    let k = if accel > 1.0 { 1.0 } else { accel };
    let ix = ctx.input_axis("left", "right");
    let iz = ctx.input_axis("forward", "back");
    ctx.set_vel_x(ctx.vel_x() + (ix * speed - ctx.vel_x()) * k);
    ctx.set_vel_z(ctx.vel_z() + (iz * speed - ctx.vel_z()) * k);
    if ctx.input("jump") && ctx.grounded() {
        ctx.set_vel_y(9.4);
        ctx.emit("jump");
        ctx.sfx("jump");
    }

    let hx = ctx.pos_x();
    let hy = ctx.pos_y();
    let hz = ctx.pos_z();
    let vx = ctx.vel_x();
    let vz = ctx.vel_z();
    let spd = sqrt(vx * vx + vz * vz);
    let pi = 3.14159265;

    // keep the hero inside the arena
    let rr = sqrt(hx * hx + hz * hz);
    if rr > 6.4 {
        ctx.set_pos(hx / rr * 6.4, hy, hz / rr * 6.4);
        ctx.set_vel_x(0.0);
        ctx.set_vel_z(0.0);
    }

    // smooth facing (model forward = +Z)
    let face = ctx.st_num("face", 0.0);
    if spd > 0.4 {
        let target = atan2(vx, vz);
        let d = target - face;
        if d > pi { d = d - 2.0 * pi; }
        if d < -pi { d = d + 2.0 * pi; }
        let tk = if dt * 12.0 > 1.0 { 1.0 } else { dt * 12.0 };
        face = face + d * tk;
        ctx.st_set("face", face);
    }
    ctx.set_rot(0.0, face, 0.0);

    // walk cycle speeds up with movement, settles to a slow idle sway when standing
    if spd > 0.5 { ctx.anim_speed(1.3); } else { ctx.anim_speed(0.25); }

    // ---- attack ----
    let cd = ctx.st_num("cd", 0.0) - dt;
    let atk = ctx.st_num("atk", 0.0);
    let dur = ctx.prop_num("swing", 0.30);
    let swing_id = ctx.st_num("swing_id", 0.0);
    let atk_new = atk;
    if ctx.input("attack") && cd <= 0.0 && atk <= 0.0 {
        atk_new = dur;
        swing_id = swing_id + 1.0;
        ctx.st_set("swing_id", swing_id);
        ctx.gset("swing", swing_id);
        ctx.st_set("hit_done", 0.0);
        ctx.sfx("whoosh");
        // small forward lunge
        ctx.set_vel_x(ctx.vel_x() + sin(face) * 2.2);
        ctx.set_vel_z(ctx.vel_z() + cos(face) * 2.2);
    }
    if atk_new > 0.0 {
        let p = 1.0 - atk_new / dur;
        let e = p * p * (3.0 - 2.0 * p);
        let ang = -1.05 + e * 3.0;
        ctx.set_rot_of("sword", 0.25, 0.0, ang);
        let fx = hx + sin(face) * 1.05;
        let fz = hz + cos(face) * 1.05;
        if p > 0.18 && p < 0.85 {
            // glowing slash trail in front of the hero
            ctx.burst(fx, hy + 0.25, fz, 1, 0.35, 0.45, 0.86, 1.0);
        }
        if p >= 0.42 && ctx.st_num("hit_done", 0.0) < 0.5 {
            ctx.st_set("hit_done", 1.0);
            ctx.ring(fx, hy + 0.1, fz, 0.45, 0.85, 1.0, 2.8);
            ctx.burst(fx, hy + 0.25, fz, 16, 4.8, 0.55, 0.88, 1.0);
            let rng = ctx.prop_num("range", 2.7);
            let hit_any = false;
            for id2 in ctx.in_radius(hx, hy, hz, rng, "enemy") {
                let hp = ctx.gnum("hp:" + id2, 0.0);
                if hp > 0.0 && ctx.gnum("hitmark:" + id2, 0.0) != swing_id {
                    ctx.gset("hitmark:" + id2, swing_id);
                    ctx.gadd("hp:" + id2, -1.0);
                    hit_any = true;
                }
            }
            if hit_any {
                ctx.shake(0.65);
                ctx.sfx("brick");
                ctx.flash(0.55, 0.85, 1.0, 0.16);
                ctx.emit("slash_hit");
            }
        }
        atk_new = atk_new - dt;
        if atk_new <= 0.0 {
            atk_new = 0.0;
        }
    }
    if atk_new <= 0.0 {
        // resting guard pose: sword held up and slightly forward
        ctx.set_rot_of("sword", 0.15, 0.0, 0.55);
    }
    ctx.st_set("cd", cd);
    ctx.st_set("atk", atk_new);

    // ---- contact damage from drones ----
    let inv = ctx.st_num("inv", 0.0) - dt;
    ctx.st_set("inv", inv);
    if inv <= 0.0 {
        let near = ctx.in_radius(hx, hy, hz, 1.15, "enemy");
        if near.len() > 0 {
            let hp = ctx.gadd("hp", -1.0);
            ctx.st_set("inv", 1.15);
            ctx.shake(0.9);
            ctx.flash(1.0, 0.25, 0.20, 0.30);
            ctx.sfx("hit");
            ctx.burst(hx, hy, hz, 14, 3.5, 1.0, 0.35, 0.28);
            let e0 = near[0];
            let dx = hx - ctx.pos_of_x(e0);
            let dz = hz - ctx.pos_of_z(e0);
            let l = sqrt(dx * dx + dz * dz) + 0.001;
            ctx.set_vel_x(ctx.vel_x() + dx / l * 5.5);
            ctx.set_vel_z(ctx.vel_z() + dz / l * 5.5);
            ctx.emit("hurt");
            if hp <= 0.0 { ctx.emit("lose"); }
        }
    }
}
