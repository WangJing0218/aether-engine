// Wave director: spawns pooled enemies in 5 waves, tracks lives/gold, decides win/lose.
fn start(ctx) {
    ctx.gset("wave", 0.0);
    ctx.gset("lives", 10.0);
    ctx.gset("gold", 60.0);
    ctx.gset("kills", 0.0);
    ctx.gset("alive", 0.0);
    ctx.gset("spawned_total", 0.0);
    ctx.st_set("timer", 3.0);
    ctx.st_set("spawn_left", 0.0);
    ctx.st_set("spawn_cd", 0.0);
    ctx.st_set("won", 0.0);
    ctx.st_set("lost", 0.0);
}

fn tick(ctx) {
    let dt = ctx.dt();
    if ctx.gnum("lives", 10.0) <= 0.0 {
        if ctx.st_num("lost", 0.0) < 0.5 {
            ctx.st_set("lost", 1.0);
            ctx.emit("lose");
        }
        return;
    }
    let wave = ctx.gnum("wave", 0.0);
    let total = ctx.gnum("spawned_total", 0.0);
    let alive = ctx.gnum("alive", 0.0);
    if wave >= 5.0 && total >= 30.0 && alive <= 0.0 {
        if ctx.st_num("won", 0.0) < 0.5 {
            ctx.st_set("won", 1.0);
            ctx.emit("win");
            ctx.ring(0.0, 1.0, 0.0, 0.5, 0.9, 1.0, 8.0);
            ctx.burst(0.0, 1.2, 0.0, 40, 6.5, 1.0, 0.85, 0.45);
            ctx.flash(1.0, 0.90, 0.65, 0.35);
        }
        return;
    }
    let left = ctx.st_num("spawn_left", 0.0);
    if left > 0.0 {
        let cd = ctx.st_num("spawn_cd", 0.0) - dt;
        if cd <= 0.0 {
            let idx = ctx.to_i(total);
            let id = ctx.id_of("enemy-", idx);
            let hp = 34.0 + wave * 16.0;
            ctx.gset("hp:" + id, hp);
            ctx.gadd("alive", 1.0);
            ctx.set_active(id, true);
            ctx.gset("spawned_total", total + 1.0);
            left = left - 1.0;
            ctx.st_set("spawn_left", left);
            if left <= 0.0 {
                ctx.st_set("timer", 4.5);
            }
            cd = 0.78;
        }
        ctx.st_set("spawn_cd", cd);
        return;
    }
    let timer = ctx.st_num("timer", 0.0) - dt;
    if timer <= 0.0 && wave < 5.0 {
        let next = wave + 1.0;
        let count = if next == 1.0 { 4.0 } else if next == 2.0 { 5.0 } else if next == 3.0 { 6.0 } else if next == 4.0 { 7.0 } else { 8.0 };
        ctx.gset("wave", next);
        ctx.st_set("spawn_left", count);
        ctx.st_set("spawn_cd", 0.0);
        ctx.st_set("timer", 0.0);
        ctx.emit_num("wave", next);
    } else {
        ctx.st_set("timer", timer);
    }
}
