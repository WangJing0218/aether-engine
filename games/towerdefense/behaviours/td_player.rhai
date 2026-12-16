// Tower defense hero: rolls around; pressing jump on an empty build pad raises a tower.
fn tick(ctx) {
    let speed = ctx.prop_num("speed", 6.2);
    let jump_v = ctx.prop_num("jump", 9.4);
    let accel = ctx.prop_num("accel", 16.0) * ctx.dt();
    let k = if accel > 1.0 { 1.0 } else { accel };

    let ix = ctx.input_axis("left", "right");
    let iz = ctx.input_axis("forward", "back");
    ctx.set_vel_x(ctx.vel_x() + (ix * speed - ctx.vel_x()) * k);
    ctx.set_vel_z(ctx.vel_z() + (iz * speed - ctx.vel_z()) * k);

    if ctx.input("jump") && ctx.grounded() {
        let pads = [[-8.8, -2.0, "tower-0", "pad-0"], [-8.8, 2.2, "tower-1", "pad-1"], [-3.5, -3.0, "tower-2", "pad-2"], [-3.5, 3.2, "tower-3", "pad-3"], [2.2, 3.0, "tower-4", "pad-4"], [7.2, -2.6, "tower-5", "pad-5"]];
        let px = ctx.pos_x();
        let pz = ctx.pos_z();
        let cost = ctx.prop_num("cost", 20.0);
        let built = false;
        for pad in pads {
            let dx = px - pad[0];
            let dz = pz - pad[1];
            let near = dx * dx + dz * dz < 2.4;
            if near && !built {
                let tower = pad[2];
                if !ctx.active(tower) {
                    let gold = ctx.gnum("gold", 0.0);
                    if gold >= cost {
                        ctx.gadd("gold", -cost);
                        ctx.set_active(tower, true);
                        ctx.set_emissive_of(pad[3], 0.10, 0.11, 0.15);
                        ctx.emit("build");
                        ctx.burst(pad[0], 1.0, pad[1], 16, 3.8, 1.0, 0.78, 0.32);
                        ctx.ring(pad[0], 0.7, pad[1], 1.0, 0.78, 0.35, 2.6);
                        built = true;
                    }
                }
            }
        }
        ctx.set_vel_y(jump_v);
    }

    let base = 0.9;
    if ctx.grounded() {
        ctx.set_scale(base, base, base);
    } else {
        ctx.set_scale(base * 0.95, base * 1.05, base * 0.95);
    }
}
