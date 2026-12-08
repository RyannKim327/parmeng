# AGENT.md --- Pixel Farm Life

## 1. Project Overview

Create a cozy **2D top-down pixel-art farming simulation** with a
pseudo-3D character appearance created through directional sprites.

The player manages an enclosed farm made of individual crop plots,
raises useful farm animals, collects water from a well outside the farm,
buys supplies from an external shop, and transports harvested products
by vehicle to a separate marketplace.

### Core design pillars

-   2D top-down world and gameplay.
-   Pixel-art visuals with clear depth and readable silhouettes.
-   Four-directional character and vehicle sprites.
-   Individual crop plots: exactly one crop per plot.
-   Fast real-time crop growth measured in seconds or minutes.
-   Individual watering, with water collected from an external well.
-   Functional farm fences and gates.
-   Animals with useful passive abilities.
-   Separate farm shop and marketplace.
-   A vehicle is required to transport products for marketplace sales.
-   Modular, data-driven systems that are easy to expand.

## 2. Perspective, Art Direction & Character

### World perspective

The game is **2D**, viewed from a top-down or slightly elevated top-down
perspective. Do not build a true 3D world or use a traditional 3D
third-person camera.

Create a sense of depth through: - Directional pixel-art sprites. -
Consistent lighting and shadows. - Layered environment tiles and
objects. - Appropriate sprite sorting and occlusion. - Detailed
character and animal designs.

### Four-directional character sprites

The character should visually turn according to movement direction:

-   **North:** back of the character is visible; walking away from the
    camera.
-   **South:** front of the character is visible; facing toward the
    camera.
-   **East:** character's right-facing view.
-   **West:** character's left-facing view.

Provide separate sprite animations for: - Idle North, South, East,
West. - Walk North, South, East, West.

Additional animations should include planting, watering, harvesting,
using tools, interacting, and carrying items when assets are available.

The character should retain the last movement direction while idle. For
diagonal movement, use the dominant direction initially; add diagonal
sprite sets only if the art budget supports them.

Do not rotate one flat sprite to fake different directions. Use
directional sprite artwork.

### Visual references

Use games such as Stardew Valley, Littlewood, Roots of Pacha, and
Eastward as broad visual inspiration only. Do not copy their art,
characters, maps, or assets.

Maintain consistent pixel scale, palette, outlines, proportions, and
animation style throughout the game.

## 3. World Layout & Farm Boundary

The farm is a distinct enclosed area surrounded by fences. The player
enters and exits through a functional gate.

The world should contain three connected areas: 1. **Farm:** crop plots,
animal pens, storage, and farm activity. 2. **External farm services:**
seed/tool shop and well, both outside the farm fence. 3.
**Marketplace:** a separate destination connected by roads or paths.

Conceptual layout (not a strict map):

``` text
                 MARKETPLACE
              +------------------+
              | Product buyers   |
              +------------------+
                       |
                    MAIN ROAD
                       |
       +-------------------------------+
       |  FARM SHOP       WELL         |
       |  (outside)       (outside)    |
       +-------------------------------+
                       |
                   FARM GATE
                       |
        +---------------------------+
        |        FARM FENCE         |
        |                           |
        |  [] [] [] [] []            |
        |  [] [] [] [] []            |
        |  [] [] [] [] []            |
        |  [] [] [] [] []            |
        |                           |
        |  ANIMAL PENS              |
        |  FARM STORAGE             |
        +---------------------------+
```

The player should be able to walk naturally between these areas. Add
roads suitable for vehicle travel between the farm and marketplace.

## 4. Farm Plot System

The farm uses a grid of independent plots. Each plot accommodates
exactly **one crop**.

Example:

``` text
[] [] [] [] []
[] [] [] [] []
[] [] [] [] []
[] [] [] [] []
```

Every plot maintains its own: - Unique plot ID and world position. -
Soil condition. - Current crop, if any. - Crop growth stage and
progress. - Watering state. - Harvest availability.

### Plot states

1.  Empty.
2.  Prepared / tilled.
3.  Planted.
4.  Growing.
5.  Needs water / growth paused.
6.  Ready to harvest.

The player can approach a plot and prepare soil, plant a seed, water it,
inspect it, and harvest it. Each action applies only to the selected
plot. Watering one plot must never water adjacent plots automatically.

Provide clear visual differences between plot states, including soil
appearance and crop growth stages.

## 5. Crop System & Fast Growth

Crops are purchased as seeds from the farm shop. Each crop has
configurable data:

-   Crop ID and name.
-   Seed purchase price.
-   Base selling price.
-   Growth duration in seconds.
-   Growth stages and sprites.
-   Watering requirements.
-   Harvest yield.
-   Optional rarity or category.

### Initial example crop balance

  Crop        Seed Price   Growth Duration   Base Selling Price
  --------- ------------ ----------------- --------------------
  Wheat                8        20 seconds                   16
  Carrot              10        30 seconds                   20
  Potato              15        40 seconds                   30
  Tomato              20        60 seconds                   45
  Corn                30        90 seconds                   65
  Pumpkin             50       120 seconds                  110

These are prototype values, not final balance. Keep them configurable.

### Growth stages

Each crop should have multiple visual stages, such as: 1. Seed. 2.
Sprout. 3. Young plant. 4. Developing crop. 5. Mature / harvestable
crop.

For a 20-second wheat crop, an example progression is: - 0--4 seconds:
seed. - 4--8 seconds: sprout. - 8--13 seconds: young wheat. - 13--17
seconds: developing wheat. - 17--20 seconds: mature wheat.

### Watering and growth rules

-   Crops grow only while their watering requirements are satisfied.
-   When a crop becomes dry, pause its growth until it is watered again.
-   Track watering separately for every plot.
-   Update crop and soil visuals when watered or dry.
-   Do not require the player to stand beside a crop while it grows.
-   The player can perform other activities while crops grow.

Use elapsed time rather than frame-based growth calculations. Growth
duration and modifiers must be configurable.

Conceptual logic:

``` text
if crop.isWatered:
    crop.growthProgress += elapsedTime * growthMultiplier

if crop.growthProgress >= crop.growthDuration:
    crop.isMature = true
```

Decide whether watering lasts for a crop-specific interval or until the
next care cycle. Balance this so the game is engaging without forcing
the player to water every few seconds.

### Harvesting

When mature, the player can harvest the crop: - Add harvested products
to inventory or farm storage. - Remove the crop from the plot. - Return
the plot to an empty or ready-to-prepare state. - Allow the player to
plant again.

## 6. Well & Watering Can

**The well must be outside the farm fence**, near the entrance but not
inside the enclosed farm.

The player must physically leave the farm to collect water.

### Water collection flow

1.  Walk to the farm gate.
2.  Open the gate and exit.
3.  Walk to the well.
4.  Interact with the well.
5.  Fill the watering can.
6.  Return through the gate.
7.  Water individual plots.

### Watering can

-   Has limited capacity.
-   Each watering action consumes a configurable amount.
-   Cannot water when empty.
-   Can be refilled at the well.
-   Capacity can be upgraded later.

Prototype example: 10 water units, with one unit consumed per plot
watering. Show current capacity in the HUD.

## 7. Fence, Gate & Animal Enclosures

### Farm fence

-   Surround the farm boundary.
-   Fence pieces connect visually, including corners and different
    orientations.
-   Fence collision prevents passage through closed sections.
-   Support future fence materials and upgrades.

### Functional gate

The farm fence must have at least one door or gate.

-   Gate has open and closed states.
-   Player can interact to open or close it.
-   Include a simple opening/closing animation.
-   Player can pass through only when open.
-   Animals must not escape through a closed gate.
-   Ensure the gate visually connects to the fence.

### Animal pens

Animals live in designated fenced enclosures. The player can build or
place fence pieces to create pens. Validate that an enclosure is
sufficiently closed before assigning animals to it.

For the initial version, prioritize functional fencing, a working gate,
and basic animal containment over complex construction tools.

## 8. Animal System & Passive Abilities

Animals must be useful gameplay systems, not just decoration. Each
animal has its own data, movement, animations, enclosure assignment, and
passive ability.

Animal data should include: - Animal ID and type. - Name. - Position and
movement state. - Assigned enclosure. - Passive ability and effect
parameters. - Effective radius, if applicable. - Condition or happiness,
if included.

### Initial animals

**Carabao --- Soil improvement** - Improves soil quality in its
effective area. - Better soil can increase crop quality and selling
value. - Example: up to 20% higher crop value on affected plots.

**Cow --- Growth support** - Increases crop growth speed for nearby
plots. - Example: 15% faster growth.

**Dog --- Farm guardian** - Guards assigned areas. - Helps prevent crop
theft or damage from intruders. - Provides a defensive radius.

**Cat --- Pest control** - Hunts pests. - Reduces pest activity and the
chance of crop damage. - Can occasionally play a pest-catching
animation.

These values are initial examples and must be configurable. Do not
hardcode animal bonuses into crop logic. Use a reusable passive-effect
system so new animals and abilities can be added later.

Animals should have appropriate idle and movement animations, and simple
behaviors such as grazing, wandering, sleeping, sitting, or patrolling.

## 9. Farm Shop --- Outside the Fence

The farm shop is a separate building **outside the farm fence**,
preferably near the entrance. It is not the marketplace.

The player must physically walk to the shop and interact with its
counter, shopkeeper, or entrance to open the shop UI.

### Shop categories

-   Seeds.
-   Animals.
-   Farming tools and equipment.
-   Fence pieces and gates.
-   Farm materials and decorations.
-   Future upgrades.

### Shop behavior

-   Display item icon, name, description, and price.
-   Show the player's available currency.
-   Allow purchases only when the player can afford them.
-   Add purchased items to inventory or the appropriate ownership
    system.
-   Use data-driven item definitions so new stock can be added without
    rewriting shop logic.

## 10. Inventory & Farm Storage

The player needs an inventory for seeds, harvested crops, tools, fence
materials, and other items.

Support: - Item icons, names, descriptions, and quantities. - Stackable
items where appropriate. - Hotbar or quick-select slots. - Item
selection and use. - Configurable inventory capacity if desired.

Provide farm storage or a shipping/loading area so harvested products
can be organized before vehicle transport. Keep personal inventory and
vehicle cargo distinct.

## 11. Marketplace & Product Selling

The marketplace is a **separate location** from the farm shop. It is
where the player sells harvested crops and other eligible farm products.

### Marketplace features

-   Dedicated marketplace area or building.
-   Buyer or merchant NPC.
-   Product selling interface.
-   Product name, quantity, and current price.
-   Transaction confirmation.
-   Currency reward.
-   Sold items removed from vehicle cargo or the appropriate carried
    storage.

### Selling flow

1.  Harvest crops.
2.  Store or organize products.
3.  Load products into a vehicle.
4.  Travel from the farm to the marketplace.
5.  Interact with the marketplace buyer.
6.  Select products and quantities to sell.
7.  Confirm the transaction.
8.  Receive money.
9.  Remove sold products from cargo.

Each product should have a configurable base price and current market
price. Future features may include fluctuating market prices, daily
demand, special orders, and seasonal bonuses.

**Important:** Do not allow remote selling directly from the farm.
Products must be transported to the marketplace using an owned vehicle.
A future delivery-service upgrade may change this rule, but it should
not exist in the initial version.

## 12. Vehicle & Transportation System

A vehicle is required to transport products to the marketplace. The
player must acquire a vehicle before using the normal product-delivery
selling loop.

### Initial vehicle

Start with one basic vehicle, such as a small farm pickup truck.

Possible future vehicles: - Motorcycle with cargo sidecar. - Small
delivery truck. - Tractor with trailer. - Farm utility vehicle.

### Vehicle behavior

-   Vehicle has a pixel-art sprite and directional appearances.
-   Player can enter and exit.
-   Vehicle can move along roads and suitable terrain.
-   Vehicle has collision and interaction behavior.
-   Vehicle has limited cargo capacity.
-   Vehicle can transport harvested products between farm and
    marketplace.

Provide directional vehicle sprites for North, South, East, and West. Do
not rotate one flat sprite to fake directional views.

### Vehicle data

-   Vehicle ID and name.
-   Ownership status.
-   Cargo capacity.
-   Current cargo.
-   Movement speed.
-   Optional upgrade level.

Example prototype balance:

  Vehicle                Cargo Capacity Speed
  -------------------- ---------------- --------
  Pickup Truck                 30 items Medium
  Motorcycle Sidecar           10 items Fast
  Delivery Truck               80 items Slow
  Tractor Trailer             100 items Slow

These values are configurable examples.

### Vehicle progression

A possible progression: 1. Begin without a vehicle. 2. Use introductory
objectives or starter rewards to earn enough money for the first
vehicle. 3. Purchase or unlock a basic vehicle. 4. Load harvested
products. 5. Travel to the marketplace and sell. 6. Reinvest earnings in
better vehicles, capacity, and farm upgrades.

Ensure the early game does not become a dead end: provide a clear,
achievable way to obtain the first vehicle, such as a starter quest,
loan, rental, or introductory reward. The normal marketplace delivery
loop still requires a vehicle.

## 13. Player Controls & Interaction

The player should move in four directions with responsive controls.

Suggested keyboard controls: - WASD or arrow keys: movement. - E:
interact. - Number keys or mouse wheel: select hotbar item. - Mouse: UI
interaction, where supported.

Use a reusable interaction system for: - Crop plots. - Crops. - Well. -
Shop. - Animals. - Gates. - Storage. - Vehicle. - Marketplace.

Show a contextual prompt when the player is close enough, such as
`[E] Interact`. Handle invalid interactions with clear feedback.

## 14. Time & Day/Night System

Crop growth uses short real-time durations in seconds or minutes. The
day/night cycle is a separate configurable system.

Requirements: - In-game clock and day counter. - Configurable day/night
cycle speed. - Crop growth measured using elapsed gameplay time. -
Animal behavior can vary by time of day. - Saving and loading must
preserve crop progress. - Do not require crops to take multiple in-game
days to grow.

Store enough crop state to restore growth accurately, including crop
type, planting time or accumulated progress, growth duration, watering
state, and maturity state.

## 15. Currency & Economy

The player earns money by selling farm products at the marketplace.
Money is used to purchase seeds, animals, tools, fences, vehicles, and
upgrades.

The initial economy should support a clear loop: 1. Buy seeds. 2. Plant
and care for crops. 3. Harvest. 4. Load products into a vehicle. 5.
Deliver to the marketplace. 6. Sell products. 7. Reinvest earnings.

Keep prices, rewards, and upgrade costs configurable. Balance the first
vehicle so it is an achievable early progression goal.

## 16. User Interface

Use a readable pixel-art UI consistent with the world.

### Main HUD

-   Current money.
-   In-game time and day.
-   Selected hotbar item.
-   Watering can capacity.
-   Contextual interaction prompts.

### Plot UI

-   Crop name.
-   Growth stage.
-   Watering status.
-   Remaining growth time.
-   Available actions.

### Animal UI

-   Animal name and type.
-   Passive ability.
-   Current condition, if applicable.
-   Assigned enclosure.

### Shop UI

-   Item icon and name.
-   Description.
-   Price.
-   Purchase control.
-   Current money.

### Inventory and cargo UI

-   Item quantities.
-   Inventory contents.
-   Vehicle cargo contents and capacity.
-   Load and unload actions.

### Marketplace UI

-   Product name and quantity.
-   Current selling price.
-   Total sale value.
-   Confirmation before completing a sale.

## 17. Technical Architecture

Use modular, maintainable systems. Do not place all gameplay logic in
one player controller or global manager.

Suggested structure (adapt to the selected engine):

``` text
Game
├── Player
│   ├── PlayerController
│   ├── DirectionalSpriteAnimator
│   ├── PlayerInteraction
│   └── PlayerInventory
├── Farming
│   ├── FarmPlot
│   ├── CropData
│   ├── CropGrowthSystem
│   └── FarmingManager
├── Animals
│   ├── AnimalBase
│   ├── AnimalData
│   ├── AnimalManager
│   └── AnimalPassiveSystem
├── Buildings
│   ├── Well
│   ├── Shop
│   ├── Fence
│   ├── Gate
│   └── FarmStorage
├── Economy
│   ├── CurrencyManager
│   ├── ShopManager
│   └── MarketplaceManager
├── Vehicles
│   ├── VehicleController
│   ├── VehicleData
│   └── VehicleCargo
├── World
│   ├── WorldManager
│   ├── TimeManager
│   └── DayNightCycle
├── UI
│   ├── HUD
│   ├── InventoryUI
│   ├── ShopUI
│   ├── MarketplaceUI
│   └── InteractionUI
└── Data
    ├── Crops
    ├── Animals
    ├── Items
    └── Vehicles
```

### Engineering rules

1.  Inspect the existing project before changing files.
2.  Keep gameplay logic separate from visual presentation.
3.  Use reusable components and data-driven definitions.
4.  Avoid duplicated logic and unnecessary dependencies.
5.  Use events or suitable communication patterns between systems.
6.  Make balance values configurable.
7.  Save and restore timed systems correctly.
8.  Keep systems extensible for future crops, animals, vehicles, and
    upgrades.
9.  Test each mechanic before building dependent features.
10. Preserve existing functionality when adding new features.

## 18. Development Phases

Build incrementally. Do not attempt to implement every system at once.

### Phase 1 --- 2D Foundation

-   Set up 2D top-down world.
-   Establish pixel-art scale and visual rules.
-   Implement four-directional player sprites.
-   Add idle and walking animations.
-   Implement movement, collision, and interaction prompts.

**Goal:** The player can explore a small 2D environment.

### Phase 2 --- Farm Environment

-   Build the farm area and boundary.
-   Implement fences and functional gate.
-   Place the shop outside the fence.
-   Place the well outside the fence.
-   Add basic animal pens and farm storage.

**Goal:** The player can move between the farm and external service
area.

### Phase 3 --- Core Farming

-   Implement individual plot grid.
-   Add soil preparation and planting.
-   Add configurable crop stages and fast growth.
-   Implement watering and well refills.
-   Implement harvesting and inventory.

**Goal:** The player can complete the plant-water-grow-harvest loop.

### Phase 4 --- Shop & Animals

-   Implement seed and supply purchases.
-   Add animal purchases and placement.
-   Implement carabao, cow, dog, and cat.
-   Add reusable passive effects and basic animal behavior.

**Goal:** Shop purchases and animal abilities affect the farm.

### Phase 5 --- Economy & Marketplace

-   Add farm storage.
-   Implement product pricing.
-   Build the separate marketplace.
-   Add product selling UI and transactions.

**Goal:** The marketplace can accept and pay for delivered products.

### Phase 6 --- Vehicles

-   Implement vehicle ownership and purchasing.
-   Add directional vehicle sprites and movement.
-   Add entering and exiting.
-   Implement cargo loading and unloading.
-   Connect farm roads to the marketplace.
-   Require vehicle cargo for normal marketplace sales.

**Goal:** The player can transport products and sell them.

### Phase 7 --- Polish & Progression

-   Add day/night cycle.
-   Improve animations and feedback.
-   Add sound effects and music.
-   Add farm and vehicle upgrades.
-   Add save/load.
-   Improve environment decoration and performance.

## 19. Minimum Viable Product (MVP)

The first playable prototype should include:

-   [ ] 2D top-down pixel-art environment.
-   [ ] Four-directional player sprites.
-   [ ] Idle and walking animations.
-   [ ] Individual crop plot grid.
-   [ ] At least three crop types.
-   [ ] Fast crop growth measured in seconds.
-   [ ] Individual watering.
-   [ ] Well outside the farm fence.
-   [ ] Watering can with limited capacity.
-   [ ] Farm fence and functional gate.
-   [ ] Farm shop outside the fence.
-   [ ] Basic inventory.
-   [ ] Seed purchasing.
-   [ ] Crop harvesting.
-   [ ] Basic currency.
-   [ ] At least one animal with a working passive.
-   [ ] Farm storage or product loading area.
-   [ ] Separate marketplace.
-   [ ] One functional vehicle with directional sprites.
-   [ ] Vehicle cargo and product delivery.
-   [ ] Marketplace sale transaction.
-   [ ] Basic save/load.

Prioritize a working gameplay loop over advanced decoration or complex
progression.

## 20. Gameplay Philosophy

### Physical interaction

The player should move through the world to perform important
activities. Water must be collected from the external well, supplies
purchased at the external shop, and products delivered to the
marketplace.

### Individual farming

Every plot is an independent responsibility. Players choose what to
plant and care for each crop.

### Useful animals

Animals contribute meaningful passive benefits and are worth housing and
maintaining.

### Meaningful transportation

The vehicle is a progression milestone and a practical tool. Cargo
capacity creates choices about what products to deliver.

### Cozy progression

Start with a modest farm and gradually develop it into a productive
property. Keep the game relaxing rather than punishing or overly
repetitive.

## 21. Instructions for the AI Development Agent

When working on this project:

1.  Read this document before implementing features.
2.  Confirm the game engine and inspect the existing project structure.
3.  Preserve the 2D top-down design. Do not convert the game into true
    3D.
4.  Follow the development phases and prioritize the MVP.
5.  Use temporary pixel-art assets when final assets are unavailable.
6.  Keep important gameplay values configurable.
7.  Test mechanics in the running game.
8.  Do not implement unrelated features without a clear reason.
9.  Do not claim a feature is complete until it has been tested.
10. Update this document when major design decisions change.

### Definition of done

A feature is complete when: - Its intended behavior works in-game. - It
integrates with existing systems. - It provides appropriate player
feedback. - Invalid interactions are handled. - It has been tested. - It
does not break existing mechanics.

## Final Objective

Create a cozy 2D top-down pixel-art farming simulation with
four-directional, pseudo-3D-looking character sprites. Players manage
individual crop plots, collect water from a well outside the farm fence,
buy supplies from a separate shop, raise animals with useful passive
abilities, and use a vehicle to transport harvested products to a
separate marketplace.

The game should emphasize physical movement, hands-on farming,
meaningful animal abilities, transportation, and gradual farm
progression.

**Non-negotiable design requirements:** 2D top-down world; directional
character sprites; fenced farm with a functional gate; shop and well
outside the fence; individual crop plots; fast real-time crop growth;
functional animal passives; separate marketplace; and vehicle-required
product transportation.

## 22. Implementation Notes (as built)

This section records the concrete decisions made while implementing the MVP.
It supersedes the open choices in the sections above where they differ.

### Engine and dependencies

- **Engine:** macroquad `0.4.16` (OpenGL). Chosen over a Vulkan-based engine
  because the target machine has an OpenGL 3.3 capable GPU but no reliable
  Vulkan support.
- **Dependencies:** `macroquad`, `serde` (derive) and `serde_json` only. No
  `rand`; a small deterministic `Rng` in `src/rng.rs` drives pests and animal
  wandering.
- The crate is split into a thin binary (`src/main.rs`) and a testable library
  (`src/lib.rs`). Gameplay is decoupled from macroquad input so it can be
  exercised headlessly with `cargo test`.

### Art

- All sprites (player, crops, animals, vehicles, pests) are generated
  procedurally at startup via macroquad `Image`/`Texture2D`. There are no
  external asset files. Final art can replace `Assets` without touching
  gameplay code.
- Characters and vehicles are four-directional. Vehicles use distinct
  north/south and east/west sprites rather than rotated flat sprites.

### World and interaction

- Tile size 32 px, map 64x48 tiles.
- Fence ring with a **3-tile-wide gate** (`GATE_MIN_X=20`, `GATE_MAX_X=22`,
  `GATE_Y=35`) sized so vehicles can pass through.
- Shop and well sit outside the fence; the marketplace is further out and
  only reachable/usable while driving the truck there.
- Interaction points are tile coordinates; the renderer adds the half-tile
  offset via `tile_center`.

### Farming balance

- Six crops, each with its own seed cost, sell price, watered-growth time,
  moisture duration and base yield. Growth is measured in real seconds of
  **watered** time; a plot pauses exactly when its moisture reaches zero, even
  within a partially watered frame.
- Base yield is 3 units per mature harvest.
- Harvest leaves the plot tilled but empty, ready to replant.

### Animal passives

- **Carabao — +20% harvest yield** (soil improvement). Applied at harvest and
  rounded up into extra units.
- **Cow — +15% growth speed.**
- **Dog — blocks scheduled pest raids** (guardian aura).
- **Cat — reduces pest frequency** (pest-control aura).
- Duplicate growth bonuses stack up to a cap. Passive radii were widened so
  penned animals reach the nearest crop columns.
- A lightweight pest system exists specifically so the dog and cat passives
  have observable effects: raids periodically damage a growing crop unless a
  guardian is nearby.

### Economy, storage and transport

- Starter state: 6 wheat seeds, 150 money, a full 10-unit watering can, and an
  owned pickup truck parked on the road outside the gate.
- The backpack cannot sell at the market. Produce must be deposited in barn
  storage, loaded into the truck (while the truck is near the barn), and driven
  to the marketplace. Cargo capacity is separate from inventory.
- The pickup can be upgraded to a delivery truck with larger capacity; the
  watering can can be upgraded for more water.

### Persistence and dev tooling

- Saves are JSON at `parmbel_save.json` (`Game` derives `Serialize`/
  `Deserialize`, with UI state and toasts skipped). `F5` saves, `F9` loads.
- Developer environment hooks support screenshots and demos:
  `PARMBEL_DEMO`, `PARMBEL_OVERLAY`, `PARMBEL_ZOOM`, and `PARMBEL_SHOT`.
- The prototype is validated by a headless test suite (`cargo test`) covering
  growth/watering, passives, pest raids, economy transactions,
  storage/truck/market flow, gate collision, the day/night clock, vehicle
  movement, and save round-tripping.
