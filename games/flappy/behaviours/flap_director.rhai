// Sets the initial gap centres for the 5 pipe pairs (each gap is in the "gap:<k>" global).
fn start(ctx) {
    let gaps = [4.3, 5.4, 3.5, 5.9, 4.6];
    for k in 0..5 {
        ctx.gset(ctx.id_of("gap:", k), gaps[k]);
        ctx.gset(ctx.id_of("scored:", k), 0.0);
    }
    ctx.gset("score", 0.0);
}
