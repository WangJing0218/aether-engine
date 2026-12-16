// anime_dance is a BUILT-IN native Rust behaviour (see src/native.rs, fn anime_tick).
// The engine runs it directly on the simulation state; this file exists as documentation and
// so the scene validates. Rename the module (e.g. to `my_dance`) to run a custom Rhai version.
//
// Loop (8 s): 0.0-2.0 idle sway | 2.0-3.3 wave | 3.3-4.6 360 spin | 4.6-5.9 jump | 5.9-8.0 sway
// Always on: blink every 1.7 s, twin-tail pendulum lag, skirt flare, beat sparkles.
fn tick(ctx) {
}
