# Hoshino Stage (anime idol showcase)

A chibi anime character built entirely from procedural primitives (45 parts: twin tails,
big eyes with highlights and blush, sailor dress, ribbon, ahoge) and animated by the
native Rust `anime_dance` controller (`src/native.rs`).

The 8-second loop: idle sway -> wave -> 360 spin -> jump -> sway, with constant blink,
twin-tail pendulum lag, skirt flare, beat sparkles, shockwave rings and a soft screen flash.

```
aether validate .
aether shot . --out frame.png --seq 0,45,90,150,190,215 --width 1280 --height 720
aether run .
```
