// Autoplay: flap to hold the bird just below the centre of the next gap.
fn tick(ctx) {
    let bx = ctx.pos_of_x("bird");
    let by = ctx.pos_of_y("bird");
    let best = 999.0;
    let gap = 4.0;
    for k in 0..5 {
        let px = ctx.pos_of_x(ctx.id_of("pipe-b-", k));
        if px > bx - 1.05 {
            let d = px - bx;
            if d < best {
                best = d;
                gap = ctx.gnum(ctx.id_of("gap:", k), 4.0);
            }
        }
    }
    ctx.press("jump", by < gap - 0.30);
}
