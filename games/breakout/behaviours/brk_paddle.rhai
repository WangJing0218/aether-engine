// Paddle: follows left/right input, clamped to the play field.
fn tick(ctx) {
    let speed = ctx.prop_num("speed", 11.5);
    let half = ctx.prop_num("half", 4.55);
    let x = ctx.pos_x() + ctx.input_axis("left", "right") * speed * ctx.dt();
    if x > half { x = half; }
    if x < -half { x = -half; }
    ctx.set_pos(x, 0.9, 0.0);
    ctx.set_emissive(0.12, 0.70, 1.0);
}
