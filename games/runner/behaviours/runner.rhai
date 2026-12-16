// Auto-runner: always moves forward (-Z), steers on X, jumps, stays on the track.
fn tick(ctx) {
    let run = ctx.prop_num("runSpeed", 9.5);
    let steer = ctx.prop_num("steerSpeed", 8.5);
    let accel = ctx.prop_num("accel", 13.0) * ctx.dt();
    let k = if accel > 1.0 { 1.0 } else { accel };

    let ix = ctx.input_axis("left", "right");
    ctx.set_vel_z(-run);
    ctx.set_vel_x(ctx.vel_x() + (ix * steer - ctx.vel_x()) * k);

    if ctx.input("jump") && ctx.grounded() {
        ctx.set_vel_y(ctx.prop_num("jump", 8.6));
        ctx.emit("jump");
    }

    // keep the ball inside the rails
    let x = ctx.pos_x();
    if x > 4.35 {
        ctx.set_pos(4.35, ctx.pos_y(), ctx.pos_z());
        ctx.set_vel_x(0.0);
    }
    if x < -4.35 {
        ctx.set_pos(-4.35, ctx.pos_y(), ctx.pos_z());
        ctx.set_vel_x(0.0);
    }

    // squash while airborne, normal on the ground
    if ctx.grounded() {
        ctx.set_scale(0.9, 0.9, 0.9);
    } else if ctx.vel_y() > 0.0 {
        ctx.set_scale(0.85, 0.96, 0.85);
    } else {
        ctx.set_scale(0.94, 0.86, 0.94);
    }
}
