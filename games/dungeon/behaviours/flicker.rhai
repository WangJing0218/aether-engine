// Torch flicker: bobs the flame and pulses its emissive glow deterministically.
fn start(ctx) {
    ctx.st_set("by", ctx.pos_y());
    ctx.st_set("seed", ctx.pos_x() * 3.1 + ctx.pos_z() * 1.7);
}

fn tick(ctx) {
    let t = ctx.time();
    let s = ctx.st_num("seed", 0.0);
    let amp = ctx.prop_num("amp", 0.16);
    let sp = ctx.prop_num("speed", 8.0);
    let wob = (t * sp + s).sin() * 0.6 + (t * sp * 1.7 + s * 2.3).sin() * 0.4;
    ctx.set_pos(ctx.pos_x(), ctx.st_num("by", 0.0) + wob * amp * 0.35, ctx.pos_z());
    let k = 1.0 + wob * 0.25;
    ctx.set_emissive(1.0, 0.52 * k.min(1.0), 0.16 * k);
    ctx.set_scale(0.7 * (0.9 + 0.12 * k), 0.7 * (0.9 + 0.12 * k), 0.7 * (0.9 + 0.12 * k));
    // rising embers
    let em = ctx.st_num("emb", 0.0) - ctx.dt();
    if em <= 0.0 {
        ctx.burst_self(1, 0.9, 1.0, 0.55, 0.22);
        em = 0.24;
    }
    ctx.st_set("emb", em);
}
