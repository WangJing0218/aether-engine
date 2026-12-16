// CesiumMan: walks back and forth in front of the stage (looping glTF skeletal clip).
fn tick(ctx) {
    let t = ctx.time();
    let x = (t * 0.55).sin() * 3.0;
    let dir = (t * 0.55).cos();
    ctx.set_pos(x, 0.62, 3.6);
    if dir >= 0.0 { ctx.set_rot(0.0, 1.5708, 0.0); } else { ctx.set_rot(0.0, -1.5708, 0.0); }
    ctx.trail(0.55, 0.75, 1.0, 0.16);
}
