// Ball: script-driven physics. Bounces off the walls, the paddle and bricks;
// loses a life when it falls below the paddle; wins when every brick is gone.
fn start(ctx) {
    ctx.st_set("vx", 4.9);
    ctx.st_set("vy", 7.8);
    ctx.st_set("speed", 9.2);
    ctx.st_set("done", 0.0);
    let n = 0.0;
    for id in ctx.find_all("brick") {
        if ctx.active(id) { n = n + 1.0; }
    }
    ctx.gset("bricks_left", n);
    ctx.gset("lives", 3.0);
    ctx.gset("score", 0.0);
}

fn tick(ctx) {
    if ctx.st_num("done", 0.0) > 0.5 { return; }
    let dt = ctx.dt();
    let r = 0.24;
    let x = ctx.pos_x();
    let y = ctx.pos_y();
    let vx = ctx.st_num("vx", 4.9);
    let vy = ctx.st_num("vy", 7.8);
    let speed = ctx.st_num("speed", 9.2);

    x = x + vx * dt;
    y = y + vy * dt;

    // walls
    if x > 5.72 { x = 5.72; vx = -abs(vx); }
    if x < -5.72 { x = -5.72; vx = abs(vx); }
    if y > 10.02 { y = 10.02; vy = -abs(vy); }

    // paddle
    let px = ctx.pos_of_x("paddle");
    let py = 0.9;
    let near = abs(x - px) < 1.42 + r;
    if vy < 0.0 && near && y - r < py + 0.22 && y > py - 0.1 {
        let off = (x - px) / 1.42;
        if off > 1.0 { off = 1.0; }
        if off < -1.0 { off = -1.0; }
        let ang = off * 1.02;
        speed = speed * 1.012;
        if speed > 13.5 { speed = 13.5; }
        vx = speed * sin(ang);
        vy = speed * cos(ang);
        y = py + 0.22 + r;
        ctx.emit("bounce");
        ctx.burst(px, 1.3, 0.3, 6, 2.2, 0.25, 0.80, 1.0);
        ctx.ring(px, 1.05, 0.3, 0.25, 0.80, 1.0, 1.3);
    }

    // bricks: circle vs AABB, resolve along the shallower axis
    let hit = false;
    for id in ctx.find_all("brick") {
        if !hit && ctx.active(id) {
            let bx = ctx.pos_of_x(id);
            let by = ctx.pos_of_y(id);
            let dx = 0.85 + r - abs(x - bx);
            let dy = 0.30 + r - abs(y - by);
            if dx > 0.0 && dy > 0.0 {
                if dx < dy {
                    vx = -vx;
                    if x < bx { x = bx - 0.85 - r; } else { x = bx + 0.85 + r; }
                } else {
                    vy = -vy;
                    if y < by { y = by - 0.30 - r; } else { y = by + 0.30 + r; }
                }
                ctx.set_active(id, false);
                ctx.gadd("bricks_left", -1.0);
                ctx.gadd("score", 10.0);
                ctx.emit("brick");
                ctx.burst(bx, by, 0.35, 12, 4.8, 1.0, 0.86, 0.58);
                ctx.ring(bx, by, 0.35, 1.0, 0.80, 0.45, 1.5);
                ctx.flash(1.0, 0.85, 0.55, 0.10);
                hit = true;
            }
        }
    }

    // fell below the paddle
    if y < -1.6 {
        let lives = ctx.gadd("lives", -1.0);
        ctx.emit("miss");
        ctx.burst(x, -0.5, 0.35, 16, 3.6, 1.0, 0.28, 0.26);
        ctx.flash(1.0, 0.20, 0.18, 0.30);
        if lives <= 0.0 {
            ctx.emit("lose");
            ctx.st_set("done", 1.0);
            return;
        }
        x = 0.0;
        y = 2.2;
        vx = 4.2;
        vy = 7.8;
        speed = 9.2;
    }

    if ctx.gnum("bricks_left", 1.0) <= 0.0 {
        ctx.st_set("done", 1.0);
        ctx.emit("win");
        ctx.burst(0.0, 5.2, 0.4, 48, 7.5, 1.0, 0.82, 0.40);
        ctx.ring(0.0, 5.2, 0.4, 1.0, 0.85, 0.5, 7.0);
        ctx.flash(1.0, 0.90, 0.65, 0.45);
        return;
    }

    ctx.set_pos(x, y, 0.0);
    ctx.burst_self(1, 0.35, 1.0, 0.80, 0.42);
    ctx.set_rot(0.0, 0.0, ctx.time() * 3.0);
    ctx.st_set("vx", vx);
    ctx.st_set("vy", vy);
    ctx.st_set("speed", speed);
}
