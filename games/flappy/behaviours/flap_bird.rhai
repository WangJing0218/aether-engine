// Bird: gravity + flap on jump, collides with pipes, scores when passing them, wins at `goal`.
fn start(ctx) {
    ctx.st_set("vy", 0.0);
    ctx.st_set("done", 0.0);
    ctx.gset("score", 0.0);
    for k in 0..5 {
        ctx.gset(ctx.id_of("scored:", k), 0.0);
    }
}

fn tick(ctx) {
    if ctx.st_num("done", 0.0) > 0.5 { return; }
    let dt = ctx.dt();
    let g = ctx.prop_num("gravity", 19.0);
    let flap_v = ctx.prop_num("flap", 5.4);
    let x = ctx.pos_x();
    let y = ctx.pos_y();
    let vy = ctx.st_num("vy", 0.0) - g * dt;
    if ctx.input("jump") && vy <= 0.6 {
        vy = flap_v;
        ctx.emit("flap");
        ctx.burst_self(4, 1.5, 1.0, 0.95, 0.72);
    }
    let ny = y + vy * dt;
    if ny > 9.2 {
        ny = 9.2;
        if vy > 0.0 { vy = 0.0; }
    }
    if ny < 0.35 {
        ctx.emit("lose");
        ctx.st_set("done", 1.0);
        ctx.burst_self(16, 3.2, 1.0, 0.32, 0.26);
        return;
    }

    let r = 0.32;
    let half_gap = 1.0;
    for k in 0..5 {
        let px = ctx.pos_of_x(ctx.id_of("pipe-b-", k));
        let gap = ctx.gnum(ctx.id_of("gap:", k), 4.0);
        if abs(x - px) < 0.45 + r {
            if ny > gap + half_gap - r || ny < gap - half_gap + r {
                ctx.emit("lose");
                ctx.st_set("done", 1.0);
                ctx.burst_self(16, 3.2, 1.0, 0.32, 0.26);
                return;
            }
        }
        let sid = ctx.id_of("scored:", k);
        if px < x && ctx.gnum(sid, 0.0) < 0.5 {
            ctx.gset(sid, 1.0);
            let s = ctx.gadd("score", 1.0);
            ctx.emit("pass");
            ctx.burst_self(8, 2.6, 0.55, 0.95, 0.60);
            ctx.ring_self(0.55, 0.95, 0.62, 1.6);
            if s >= ctx.prop_num("goal", 10.0) {
                ctx.emit("win");
                ctx.st_set("done", 1.0);
                ctx.burst_self(40, 6.5, 1.0, 0.84, 0.38);
                ctx.ring_self(1.0, 0.86, 0.45, 5.0);
                ctx.flash(1.0, 0.92, 0.7, 0.35);
                return;
            }
        }
    }

    ctx.set_pos(x, ny, 0.0);
    ctx.trail(1.0, 0.80, 0.40, 0.26);
    ctx.st_set("vy", vy);
    let tilt = -vy * 0.055;
    if tilt > 0.5 { tilt = 0.5; }
    if tilt < -0.7 { tilt = -0.7; }
    ctx.set_rot(0.0, 0.0, tilt);
}
