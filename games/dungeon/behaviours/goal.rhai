// The gate wakes up when every orb is collected; touch it to win.
fn tick(ctx) {
    let t = ctx.time();
    let spin = ctx.prop_num("spin", 0.35);
    let radius = ctx.prop_num("radius", 1.9);
    let base = ctx.prop_num("scale", 3.1);
    let tilt = ctx.prop_num("tilt", 1.5708);
    let remaining = ctx.count_active("orb");

    if remaining > 0 {
        ctx.set_rot(tilt, t * spin, 0.0);
        return;
    }

    if ctx.st_num("unlocked", 0.0) < 0.5 {
        ctx.st_set("unlocked", 1.0);
        ctx.set_emissive(0.10, 0.68, 0.95);
        ctx.emit("gate-open");
        ctx.burst_self(24, 4.5, 0.30, 0.80, 1.0);
    }
    let pulse = 1.0 + 0.07 * (t * 3.2).sin();
    ctx.set_scale(base * pulse, base * pulse, base * pulse);
    ctx.set_rot(tilt, t * 1.1, 0.0);

    if ctx.dist_to("player") < radius {
        ctx.set_emissive(0.30, 1.0, 0.62);
        ctx.emit("win");
        ctx.burst_self(36, 6.0, 0.40, 1.0, 0.70);
    }
}
