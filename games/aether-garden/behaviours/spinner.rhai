// slowly spins its entity
fn tick(ctx) {
    ctx.set_rot(0.0, ctx.time() * ctx.prop_num("speed", 0.8), 0.0);
}
