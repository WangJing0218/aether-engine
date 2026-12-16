// Glowing collectible: bobs, spins, and disappears when the player rolls close.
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
    let ph = bx * 0.7 + bz * 0.3;
    let bob = ctx.prop_num("bob", 0.15);
    let sp = ctx.prop_num("speed", 2.0);
    ctx.set_pos(bx, by + (t * sp + ph).sin() * bob, bz);
    ctx.set_rot(0.0, t * ctx.prop_num("spin", 1.2) + ph, 0.0);

    if ctx.dist_to("player") < ctx.prop_num("pickup", 1.25) {
        ctx.burst_self(14, 3.2, 1.0, 0.80, 0.38);
        ctx.set_active(ctx.self_id(), false);
        ctx.emit("orb");
    }
}
