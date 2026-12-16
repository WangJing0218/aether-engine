// Spawns shadow drones in two waves of three, tracks HP/score, decides win/lose, draws the HUD.
fn start(ctx) {
    ctx.gset("hp", 8.0);
    ctx.gset("score", 0.0);
    ctx.gset("kills", 0.0);
    ctx.gset("alive", 0.0);
    ctx.gset("spawned", 0.0);
    ctx.gset("swing", 0.0);
    ctx.st_set("timer", 1.0);
    ctx.st_set("banner", 0.0);
    ctx.st_set("won", 0.0);
    ctx.st_set("lost", 0.0);
}

fn tick(ctx) {
    let dt = ctx.dt();
    let hp = ctx.gnum("hp", 8.0);
    let score = ctx.gnum("score", 0.0);
    let kills = ctx.gnum("kills", 0.0);
    let alive = ctx.gnum("alive", 0.0);
    let spawned = ctx.gnum("spawned", 0.0);
    let won = ctx.st_num("won", 0.0);
    let lost = ctx.st_num("lost", 0.0);

    // HUD
    ctx.hud_rect(16.0, 14.0, 620.0, 46.0, 0.03, 0.03, 0.08, 0.62);
    ctx.hud_text(28.0, 27.0, 18.0, "HP " + ctx.to_i(hp) + "   SCORE " + ctx.to_i(score) + "   ENEMIES " + ctx.to_i(6.0 - kills), 1.0, 0.86, 0.62, 1.0);
    let banner = ctx.st_num("banner", 0.0) - dt;
    ctx.st_set("banner", banner);
    if banner > 0.0 {
        ctx.hud_text_c(640.0, 110.0, 40.0, "WAVE " + ctx.to_i(spawned / 3.0), 1.0, 0.72, 0.55, 1.0);
    }

    if hp <= 0.0 {
        if lost < 0.5 {
            ctx.st_set("lost", 1.0);
            ctx.sfx("lose");
            ctx.emit("lose");
        }
        ctx.hud_text_c(640.0, 300.0, 56.0, "DEFEATED", 1.0, 0.35, 0.32, 1.0);
        return;
    }
    if spawned >= 6.0 && alive <= 0.0 {
        if won < 0.5 {
            ctx.st_set("won", 1.0);
            ctx.sfx("win");
            ctx.emit("win");
            ctx.ring(ctx.pos_of_x("hero"), 1.0, ctx.pos_of_z("hero"), 0.5, 0.9, 1.0, 6.5);
            ctx.burst(ctx.pos_of_x("hero"), 1.2, ctx.pos_of_z("hero"), 40, 6.5, 1.0, 0.85, 0.45);
            ctx.flash(1.0, 0.90, 0.65, 0.35);
        }
        ctx.hud_text_c(640.0, 300.0, 56.0, "VICTORY", 0.55, 1.0, 0.75, 1.0);
        return;
    }
    if won > 0.5 { return; }

    let timer = ctx.st_num("timer", 0.0) - dt;
    if alive <= 0.0 && spawned < 6.0 && timer <= 0.0 {
        let pts = [[5.2, 0.0], [-5.2, 0.0], [0.0, 5.2], [0.0, -5.2], [3.8, 3.8], [-3.8, -3.8]];
        let i = 0;
        while i < 3 && spawned < 6.0 {
            let idx = ctx.to_i(ctx.gnum("spawned", 0.0));
            let p = pts[idx];
            let id = ctx.id_of("drone-", idx);
            ctx.gset("sx:" + id, p[0]);
            ctx.gset("sz:" + id, p[1]);
            ctx.gset("hp:" + id, 2.0);
            ctx.gset("hitmark:" + id, 0.0);
            ctx.gadd("alive", 1.0);
            ctx.set_active(id, true);
            ctx.gadd("spawned", 1.0);
            i = i + 1;
        }
        ctx.st_set("banner", 1.4);
        ctx.st_set("timer", 2.5);
        ctx.sfx("wave");
    } else if timer > 0.0 {
        ctx.st_set("timer", timer);
    }
}
