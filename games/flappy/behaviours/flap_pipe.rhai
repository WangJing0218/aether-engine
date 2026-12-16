// One half of a pipe pair. The bottom half scrolls the pair, rolls a new gap on wrap and
// resets its score flag; the top half mirrors the gap above the bottom pipe.
fn tick(ctx) {
    let dt = ctx.dt();
    let k = ctx.to_i(ctx.prop_num("k", 0.0));
    let speed = ctx.prop_num("speed", 3.3);
    let role = ctx.prop_str("role", "bottom");
    let x = ctx.pos_x() - speed * dt;
    if x < -9.6 {
        x = x + 26.0;
        if role == "bottom" {
            let gap = 2.5 + ctx.rand() * 3.6;
            ctx.gset(ctx.id_of("gap:", k), gap);
            ctx.gset(ctx.id_of("scored:", k), 0.0);
        }
    }
    let gap = ctx.gnum(ctx.id_of("gap:", k), 4.0);
    if role == "bottom" {
        ctx.set_pos(x, gap - 1.0 - 2.3, 0.0);
    } else if role == "top" {
        ctx.set_pos(x, gap + 1.0 + 2.3, 0.0);
    } else if role == "cap-b" {
        ctx.set_pos(x, gap - 1.0 - 0.17, 0.0);
    } else {
        ctx.set_pos(x, gap + 1.0 + 0.17, 0.0);
    }
}
