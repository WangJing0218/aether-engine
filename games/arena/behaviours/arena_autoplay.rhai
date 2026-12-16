// Autoplay: walk to the nearest drone and slash it when in range.
fn tick(ctx) {
    let hx = ctx.pos_of_x("hero");
    let hz = ctx.pos_of_z("hero");
    let best = 999.0;
    let tx = hx;
    let tz = hz;
    let found = false;
    for id in ctx.find_all("enemy") {
        if ctx.active(id) && ctx.gnum("hp:" + id, 0.0) > 0.0 {
            let dx = ctx.pos_of_x(id) - hx;
            let dz = ctx.pos_of_z(id) - hz;
            let d = sqrt(dx * dx + dz * dz);
            if d < best {
                best = d;
                tx = ctx.pos_of_x(id);
                tz = ctx.pos_of_z(id);
                found = true;
            }
        }
    }
    if !found {
        ctx.press("left", false);
        ctx.press("right", false);
        ctx.press("forward", false);
        ctx.press("back", false);
        ctx.press("attack", false);
        return;
    }
    let dx = tx - hx;
    let dz = tz - hz;
    ctx.press("right", dx > 0.35);
    ctx.press("left", dx < -0.35);
    ctx.press("back", dz > 0.35);
    ctx.press("forward", dz < -0.35);
    ctx.press("attack", best < 2.15);
}
