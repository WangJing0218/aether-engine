// Autoplay: keeps the paddle under the ball with a small oscillating aim offset
// so returns fan out and sweep every column of bricks.
fn tick(ctx) {
    let bx = ctx.pos_of_x("ball");
    let px = ctx.pos_of_x("paddle");
    let aim = 0.46 * sin(ctx.time() * 1.15);
    let target = bx - aim;
    ctx.press("right", target > px + 0.12);
    ctx.press("left", target < px - 0.12);
}
