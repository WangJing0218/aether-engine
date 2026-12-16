// Wrecking ball: rolls with WASD, jumps with Space. Every hard landing is a shockwave:
// it pushes nearby rigid bodies (ctx.explode) and spawns ring + sparks + a screen flash.
fn tick(ctx) {
    let speed = ctx.prop_num("speed", 6.6);
    let jump_v = ctx.prop_num("jump", 9.6);
    let accel = ctx.prop_num("accel", 14.0) * ctx.dt();
    let k = if accel > 1.0 { 1.0 } else { accel };

    let ix = ctx.input_axis("left", "right");
    let iz = ctx.input_axis("forward", "back");
    ctx.set_vel_x(ctx.vel_x() + (ix * speed - ctx.vel_x()) * k);
    ctx.set_vel_z(ctx.vel_z() + (iz * speed - ctx.vel_z()) * k);

    if ctx.input("jump") && ctx.grounded() {
        ctx.set_vel_y(jump_v);
        ctx.emit("jump");
    }

    // contact info comes straight from the physics step (hit_speed = impact normal speed)
    let hit = ctx.hit_speed();
    if hit > 4.0 && ctx.grounded() {
        let x = ctx.pos_x();
        let y = ctx.pos_y() - 0.45;
        let z = ctx.pos_z();
        ctx.explode(x, y, z, 5.2, 7.0);
        ctx.ring(x, y + 0.12, z, 0.45, 0.85, 1.0, 3.8);
        ctx.burst(x, y + 0.2, z, 24, 5.2, 0.6, 0.86, 1.0);
        ctx.flash(0.50, 0.78, 1.0, 0.26);
        ctx.emit("shockwave");
    }
    ctx.trail(1.0, 0.52, 0.24, 0.30);
}
