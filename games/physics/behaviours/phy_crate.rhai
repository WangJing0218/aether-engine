// Wooden crate: reports its own impacts from the physics contacts (sparks + ring + thud event).
fn tick(ctx) {
    let hit = ctx.hit_speed();
    if hit > 1.8 {
        let x = ctx.pos_x();
        let y = ctx.pos_y();
        let z = ctx.pos_z();
        ctx.burst(x, y, z, 6, 2.4, 1.0, 0.72, 0.36);
        ctx.ring(x, y, z, 1.0, 0.65, 0.30, 1.15);
        ctx.emit("thud");
    }
}
