// Pooled enemy: walks the fixed path; dies at hp <= 0 (blackboard "hp:<id>"), leaks a life at the end.
fn start(ctx) {
    let id = ctx.self_id();
    let path = [[-11.8, 0.0], [-6.5, 0.0], [-6.5, -6.0], [-0.5, -6.0], [-0.5, 6.0], [5.0, 6.0], [5.0, -5.5], [9.6, -5.5], [9.6, 0.4], [11.2, 0.4]];
    ctx.set_pos(path[0][0], 0.5, path[0][1]);
    if ctx.gnum("hp:" + id, 0.0) <= 0.0 {
        ctx.gset("hp:" + id, ctx.prop_num("hp", 36.0));
    }
    ctx.st_set("maxhp", ctx.gnum("hp:" + id, 1.0));
    ctx.st_set("last_hp", ctx.gnum("hp:" + id, 1.0));
    ctx.st_set("wp", 1.0);
    ctx.st_set("flash", 0.0);
    ctx.set_scale(0.86, 0.86, 0.86);
}

fn tick(ctx) {
    let id = ctx.self_id();
    let path = [[-11.8, 0.0], [-6.5, 0.0], [-6.5, -6.0], [-0.5, -6.0], [-0.5, 6.0], [5.0, 6.0], [5.0, -5.5], [9.6, -5.5], [9.6, 0.4], [11.2, 0.4]];
    let hp = ctx.gnum("hp:" + id, 0.0);
    if hp <= 0.0 {
        ctx.burst_self(12, 3.8, 1.0, 0.46, 0.26);
        ctx.ring_self(1.0, 0.45, 0.25, 1.5);
        ctx.set_active(id, false);
        ctx.gadd("alive", -1.0);
        ctx.gadd("kills", 1.0);
        ctx.gadd("gold", ctx.prop_num("reward", 10.0));
        ctx.emit("kill");
        return;
    }
    let wpi = ctx.to_i(ctx.st_num("wp", 1.0));
    if wpi >= path.len() {
        ctx.burst_self(12, 3.0, 0.45, 0.72, 1.0);
        ctx.set_active(id, false);
        ctx.gadd("alive", -1.0);
        ctx.gadd("lives", -1.0);
        ctx.emit("leak");
        return;
    }
    let speed = ctx.prop_num("speed", 1.75) + ctx.gnum("wave", 1.0) * 0.05;
    let tx = path[wpi][0];
    let tz = path[wpi][1];
    let x = ctx.pos_x();
    let z = ctx.pos_z();
    let dx = tx - x;
    let dz = tz - z;
    let d = sqrt(dx * dx + dz * dz);
    if d < 0.2 {
        ctx.st_set("wp", ctx.st_num("wp", 1.0) + 1.0);
    } else {
        let step = speed * ctx.dt();
        ctx.set_pos(x + dx / d * step, 0.5, z + dz / d * step);
    }

    // hit flash + shrink as hp drops
    let last = ctx.st_num("last_hp", hp);
    if hp < last {
        ctx.st_set("flash", 0.1);
        ctx.st_set("last_hp", hp);
    }
    let flash = ctx.st_num("flash", 0.0) - ctx.dt();
    ctx.st_set("flash", flash);
    let frac = hp / ctx.st_num("maxhp", 1.0);
    let s = 0.86 * (0.62 + 0.38 * frac);
    ctx.set_scale(s, s, s);
    if flash > 0.0 {
        ctx.set_emissive(1.0, 0.90, 0.50);
    } else {
        ctx.set_emissive(0.85, 0.10, 0.08);
    }
}
