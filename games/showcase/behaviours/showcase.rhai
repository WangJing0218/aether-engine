// Fox: circles the plaza, switching glTF animation clips (Survey / Run / Walk) on a 14 s cycle.
fn tick(ctx) {
    let ct = ctx.st_num("ct", 0.0) + ctx.dt();
    if ct >= 14.0 { ct = 0.0; }
    ctx.st_set("ct", ct);
    let mode = if ct < 2.6 { 0.0 } else if ct < 8.8 { 1.0 } else { 2.0 };
    if mode != ctx.st_num("mode", -1.0) {
        ctx.st_set("mode", mode);
        if mode == 0.0 { ctx.play_anim("Survey"); ctx.anim_speed(1.0); }
        if mode == 1.0 { ctx.play_anim("Run"); ctx.anim_speed(1.15); }
        if mode == 2.0 { ctx.play_anim("Walk"); ctx.anim_speed(1.0); }
    }
    let moving = if mode == 0.0 { 0.0 } else if mode == 1.0 { 2.3 } else { 0.9 };
    let a = ctx.st_num("ang", 0.6) + moving * ctx.dt() / 3.9;
    ctx.st_set("ang", a);
    let r = 3.9;
    ctx.set_pos(a.cos() * r, 0.0, a.sin() * r);
    ctx.set_rot(0.0, 3.14159 - a, 0.0);
    if mode == 1.0 {
        ctx.burst(ctx.pos_x() - a.cos() * 0.30, 0.30, ctx.pos_z() - a.sin() * 0.30, 1, 0.5, 1.0, 0.55, 0.25);
    }
    let mname = if mode == 0.0 { "SURVEY" } else if mode == 1.0 { "RUN" } else { "WALK" };
    ctx.hud_rect(18.0, 16.0, 356.0, 76.0, 0.03, 0.04, 0.10, 0.58);
    ctx.hud_text(32.0, 28.0, 24.0, "MODEL SHOWCASE", 1.0, 0.86, 0.92, 1.0);
    ctx.hud_text(32.0, 64.0, 15.0, "FOX CLIP: " + mname, 0.72, 0.90, 1.0, 1.0);
}
