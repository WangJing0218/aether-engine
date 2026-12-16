// Shadow drone: chases the hero, gets knocked back and flashes when slashed.
fn start(ctx) {
    let id = ctx.self_id();
    let sx = ctx.gnum("sx:" + id, 4.0);
    let sz = ctx.gnum("sz:" + id, 0.0);
    ctx.set_pos(sx, 1.0, sz);
    ctx.st_set("vx", 0.0);
    ctx.st_set("vz", 0.0);
    ctx.st_set("flash", 0.0);
    ctx.st_set("ph", sx * 0.7 + sz * 0.4);
    ctx.st_set("last_hp", ctx.gnum("hp:" + id, 2.0));
}

fn tick(ctx) {
    let id = ctx.self_id();
    let dt = ctx.dt();
    let t = ctx.time();
    let hp = ctx.gnum("hp:" + id, 0.0);
    if hp <= 0.0 {
        ctx.burst_self(18, 4.2, 1.0, 0.42, 0.28);
        ctx.ring_self(1.0, 0.45, 0.30, 2.2);
        ctx.sfx("explode");
        ctx.shake(0.45);
        ctx.set_active(id, false);
        ctx.gadd("alive", -1.0);
        ctx.gadd("kills", 1.0);
        ctx.gadd("score", 10.0);
        ctx.emit("kill");
        return;
    }
    let x = ctx.pos_x();
    let z = ctx.pos_z();
    let vx = ctx.st_num("vx", 0.0);
    let vz = ctx.st_num("vz", 0.0);
    let last = ctx.st_num("last_hp", hp);
    if hp < last {
        ctx.st_set("last_hp", hp);
        ctx.st_set("flash", 0.16);
        let hx = ctx.pos_of_x("hero");
        let hz = ctx.pos_of_z("hero");
        let dx = x - hx;
        let dz = z - hz;
        let l = sqrt(dx * dx + dz * dz) + 0.001;
        vx = vx + dx / l * 9.5;
        vz = vz + dz / l * 9.5;
        ctx.burst_self(8, 3.0, 1.0, 0.75, 0.45);
    }
    // chase the hero
    let hx = ctx.pos_of_x("hero");
    let hz = ctx.pos_of_z("hero");
    let dx = hx - x;
    let dz = hz - z;
    let d = sqrt(dx * dx + dz * dz) + 0.001;
    let sp = ctx.prop_num("speed", 1.95);
    if d > 1.15 {
        let kk = if dt * 3.0 > 1.0 { 1.0 } else { dt * 3.0 };
        vx = vx + (dx / d * sp - vx) * kk;
        vz = vz + (dz / d * sp - vz) * kk;
    } else {
        let kk = if dt * 4.0 > 1.0 { 1.0 } else { dt * 4.0 };
        vx = vx * (1.0 - kk);
        vz = vz * (1.0 - kk);
    }
    let nx = x + vx * dt;
    let nz = z + vz * dt;
    let rr = sqrt(nx * nx + nz * nz);
    if rr > 6.9 {
        nx = nx / rr * 6.9;
        nz = nz / rr * 6.9;
        vx = 0.0;
        vz = 0.0;
    }
    ctx.st_set("vx", vx);
    ctx.st_set("vz", vz);
    let ph = ctx.st_num("ph", 0.0);
    ctx.set_pos(nx, 1.0 + (t * 3.0 + ph).sin() * 0.14, nz);
    ctx.set_rot(0.0, t * 2.4 + ph, 0.0);
    let fl = ctx.st_num("flash", 0.0) - dt;
    ctx.st_set("flash", fl);
    if fl > 0.0 {
        ctx.set_emissive(1.0, 0.92, 0.65);
    } else {
        ctx.set_emissive(1.0, 0.20, 0.14);
    }
    let s = if fl > 0.0 { 1.25 } else { 1.0 };
    ctx.set_scale(s, 1.35 * s, s);
}
