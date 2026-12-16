// Decorative levitation: bob up and down and turn slowly.
fn start(ctx) {
    ctx.st_set("bx", ctx.pos_x());
    ctx.st_set("by", ctx.pos_y());
    ctx.st_set("bz", ctx.pos_z());
}

fn tick(ctx) {
    let t = ctx.time();
    let bx = ctx.st_num("bx", 0.0);
    let by = ctx.st_num("by", 0.0);
    let bz = ctx.st_num("bz", 0.0);
    let ph = bx * 0.5 + bz * 0.4;
    let amp = ctx.prop_num("amp", 0.25);
    let sp = ctx.prop_num("speed", 0.8);
    ctx.set_pos(bx, by + (t * sp + ph).sin() * amp, bz);
    ctx.set_rot(0.0, t * ctx.prop_num("spin", 0.5) + ph, 0.0);
}
