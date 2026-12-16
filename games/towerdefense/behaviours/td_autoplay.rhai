// Project-shipped autoplay (used by `aether bot` / critic_play): walks to each build pad
// and raises a tower as soon as there is enough gold.
fn tick(ctx) {
    let pads = [[-8.8, -2.0], [-8.8, 2.2], [-3.5, -3.0], [-3.5, 3.2], [2.2, 3.0], [7.2, -2.6]];
    let idx = ctx.to_i(ctx.st_num("pad", 0.0));
    if idx >= pads.len() {
        ctx.press("left", false);
        ctx.press("right", false);
        ctx.press("forward", false);
        ctx.press("back", false);
        ctx.press("jump", false);
        return;
    }
    let tower = ctx.id_of("tower-", idx);
    if ctx.active(tower) {
        ctx.st_set("pad", ctx.st_num("pad", 0.0) + 1.0);
        return;
    }
    if ctx.gnum("gold", 0.0) < 20.0 {
        ctx.press("left", false);
        ctx.press("right", false);
        ctx.press("forward", false);
        ctx.press("back", false);
        ctx.press("jump", false);
        return;
    }
    let p = pads[idx];
    let dx = p[0] - ctx.pos_of_x("player");
    let dz = p[1] - ctx.pos_of_z("player");
    ctx.press("right", dx > 0.22);
    ctx.press("left", dx < -0.22);
    ctx.press("back", dz > 0.22);
    ctx.press("forward", dz < -0.22);
    let near = dx * dx + dz * dz < 0.8;
    ctx.press("jump", near && ctx.grounded_of("player"));
}
