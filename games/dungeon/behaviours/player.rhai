// Player controller: camera-relative-free world axes (W = -Z, D = +X).
// The engine handles gravity, collisions and the rolling-ball rotation.
fn start(ctx) {
    ctx.st_set("spawn_x", ctx.pos_x());
    ctx.st_set("spawn_y", ctx.pos_y());
    ctx.st_set("spawn_z", ctx.pos_z());
}

fn tick(ctx) {
    let speed = ctx.prop_num("speed", 6.2);
    let jump_v = ctx.prop_num("jump", 9.2);
    let accel = ctx.prop_num("accel", 15.0) * ctx.dt();
    let k = if accel > 1.0 { 1.0 } else { accel };

    let ix = ctx.input_axis("left", "right");
    let iz = ctx.input_axis("forward", "back");
    let target_vx = ix * speed;
    let target_vz = iz * speed;
    ctx.set_vel_x(ctx.vel_x() + (target_vx - ctx.vel_x()) * k);
    ctx.set_vel_z(ctx.vel_z() + (target_vz - ctx.vel_z()) * k);

    if ctx.input("jump") && ctx.grounded() {
        ctx.set_vel_y(jump_v);
        ctx.emit("jump");
    }

    // squash & stretch so jumps read clearly
    let base = ctx.prop_num("scale", 0.9);
    if ctx.grounded() {
        ctx.set_scale(base, base, base);
    } else if ctx.vel_y() > 0.0 {
        ctx.set_scale(base * 0.93, base * 1.07, base * 0.93);
    } else {
        ctx.set_scale(base * 1.05, base * 0.95, base * 1.05);
    }
}
