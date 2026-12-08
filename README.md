# Parmbel

A cozy 2D top-down pixel-art farming prototype built with
[macroquad](https://macroquad.rs) (OpenGL). All art is generated procedurally
at startup, so the game has no external asset dependency.

## Running

```sh
cargo run --release      # smooth, playable build
cargo run                # debug build (opt-level 1, still playable)
```

The window is resizable. Save data is written to `parmbel_save.json` in the
working directory.

## Controls

| Input | Action |
| --- | --- |
| `WASD` / arrow keys | Move (or drive, while in the truck) |
| `E` / `Space` | Interact / use tool / feed & pet animals / enter truck / chase pests |
| `Q` | Exit the truck while driving |
| `1`–`9` | Select hotbar slot (hoe, watering can, seeds, Backpack hand) |
| Mouse wheel | Cycle hotbar |
| `Tab` / `I` | Toggle inventory (blank Backpack slots — choose crop for slot 9) |
| `F1` | Toggle help |
| `Esc` | Close the open panel |
| `F5` | Save (also autosaves every 1 minute) |
| `F9` | Load |

## Gameplay loop

1. **Till** a plot with the hoe, **plant** a seed from the hotbar, then
   **water** it from the watering can. Crops only grow while the soil is wet;
   growth pauses when a plot dries out.
2. **Refill** the watering can at the well outside the fence.
3. **Harvest** mature crops into your backpack.
4. **Buy** seeds, animals, can upgrades and a delivery truck at the shop
   outside the fence.
5. Carry produce to the **barn storage**, then **load the truck** parked on
   the road. You must drive it to the **marketplace** to sell — the backpack
   alone cannot be sold.
6. Animals roam freely across the farm and provide passive bonuses when fed and
   petted (each pet triggers a 1–5 minute passive window without stacking;
   choose any harvested crop in the Backpack for slot `9` to feed them): the
   carabao boosts harvest **yield**, the cow speeds **growth**, the **dog
   chases crop robbers**, the **cat chases pests** (crows and rats), and the
   **goat** can mutate harvests into higher-value **Golden** crops. You can also
   press `E` or `Space` near pests or robbers to chase them off manually.
7. Open the **gate** with `E` or `Space` to move between the farm and the road.

Starter state: 4 wheat seeds, 100 money, a full 6-unit watering can, and an
owned pickup parked outside the gate.

## Project layout

```
src/
  main.rs        thin macroquad window + frame loop
  lib.rs         library root (all systems, testable headlessly)
  config.rs      tunable constants (speeds, prices, timings, save path)
  data/          data-driven definitions (crops, animals, items, layout, vehicles)
  world.rs       tile map, collision, fence/gate, day–night clock
  player.rs      player movement and facing
  farming.rs     plot lifecycle, growth, watering, harvest
  animals.rs     animal wandering and passive aggregation
  pests.rs       periodic pest raids
  economy.rs     inventory, shop actions, prices
  vehicle.rs     vehicle movement, cargo, upgrades
  game.rs        central orchestration, interactions, save/load
  render.rs      camera, world/entity rendering, day–night tint
  sprites.rs     procedural pixel-art textures
  ui.rs          HUD, prompts, panels, toasts
  input.rs       input frame abstraction
  tests.rs       headless mechanic tests
```

## Tests

```sh
cargo test
```

The suite covers growth/watering (including partial-frame drying), one crop
per plot, harvest bonuses, animal passives and pest raids, shop transactions,
storage/truck loading, market sales, gate collision, the day/night clock,
vehicle movement, and save round-tripping.

## Developer hooks

Environment variables used for screenshots and demos:

- `PARMBEL_DEMO=1` — populate the farm (tilled, planted plots, all animals,
  stocked storage/cargo, comfortable money) for a representative frame.
- `PARMBEL_OVERLAY=shop|storage|market|inventory|help` — open a panel at boot.
- `PARMBEL_ZOOM=<float>` — override camera zoom (useful on small displays).
- `PARMBEL_SHOT=/path/frame.png` — capture one frame after ~0.8 s and exit.
