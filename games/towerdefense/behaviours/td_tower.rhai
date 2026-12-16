// Auto-firing tower: hits the nearest active enemy in range through the blackboard hp.
fn tick(ctx) {
    let range = ctx.prop_num("range", 5.8);
    let dmg = ctx.prop_num("dmg", 13.0);
    let rate = ctx.prop_num("rate", 1.5);
    let cd = ctx.st_num("cd", 0.0) - ctx.dt();
    let best = range;
    let target = "";
    for id in ctx.find_all("enemy") {
        if ctx.active(id) && ctx.gnum("hp:" + id, 0.0) > 0.0 {
            let d = ctx.dist_to(id);
            if d < best {
                best = d;
                target = id;
            }
        }
    }
    if target != "" && cd <= 0.0 {
        ctx.gadd("hp:" + target, -dmg);
        cd = 1.0 / rate;
        ctx.set_emissive(0.80, 0.96, 1.0);
        ctx.emit("shot");
        ctx.burst_self(3, 2.2, 0.55, 0.86, 1.0);
        ctx.ring_self(0.50, 0.82, 1.0, 0.9);
    } else if cd <= 0.0 {
        ctx.set_emissive(0.12, 0.52, 1.0);
    }
    ctx.st_set("cd", cd);
    ctx.set_rot(0.0, ctx.time() * 1.4 + ctx.pos_x(), 0.0);
}
