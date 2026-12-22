# Parts

Every part Wireyard knows, from the `vanilla-2026-12` rules. This page is generated from
[`rules/vanilla.toml`](https://github.com/bennymxckz/wireyard/blob/main/crates/wireyard-core/rules/vanilla.toml); edit that and run
`UPDATE_BOOK=1 cargo test --test book` to update it.

*Confidence* says how sure we are of a part's numbers: **verified** means checked in game,
**sourced** means taken from patch notes, the official wiki or a well-maintained
community reference, and **unverified** means sources disagree or there's only one.

## Sources

| Part | Type | Inputs | Outputs | Power | Settings | Confidence | Notes |
|---|---|---|---|---|---|---|---|
| Large Rechargeable Battery | `large_battery` | `in` | `out`, `full` | gives 100 rW, holds 24000 rW·min | `charge` (default 0, 0–24000) | [verified](https://rustrician.io/handbook/) | Charge is in rW·min. Gives its full output while it holds charge and drains by what's in use downstream; charging keeps 80% of up to 400 rW in. |
| Medium Rechargeable Battery | `medium_battery` | `in` | `out`, `full` | gives 50 rW, holds 9000 rW·min | `charge` (default 0, 0–9000) | [verified](https://rustrician.io/handbook/) | Charge is in rW·min. Gives its full output while it holds charge and drains by what's in use downstream; charging keeps 80% of up to 200 rW in. |
| Small Rechargeable Battery | `small_battery` | `in` | `out`, `full` | gives 15 rW, holds 400 rW·min | `charge` (default 0, 0–400) | [verified](https://rustrician.io/handbook/) | Charge is in rW·min. Gives its full output while it holds charge and drains by what's in use downstream; charging keeps 80% of up to 60 rW in. |
| Small Generator | `small_generator` | `start`, `stop` | `out` |  | `fuel` (default 100, 0–500)<br>`on` (default 1, 0–1)<br>`output` (default 40, 40–40) | [verified](https://github.com/MillionthOdin16/RustChangelog) | Gives 40 rW while running and burns one low grade fuel every 14.4 s, checked every 3 s; it stops at the first check after the last unit is used. Power changing to a value above 0 at `start` starts it if it has fuel, and at `stop` stops it. `fuel` is how much low grade it starts with. |
| Large Solar Panel | `solar_panel` |  | `out` |  | `output` (default 20, 0–20) | [sourced](https://rustrician.io/handbook/) | Output depends on the angle to the sun; 0 at night. |
| Test Generator | `test_generator` |  | `out1`, `out2`, `out3` |  | `output` (default 100, at least 0) | [verified](https://rustrician.io/handbook/) | Creative and admin only. Each output gives the full amount. |
| Water Wheel | `water_wheel` |  | `out` |  | `output` (default 30, 0–60) | [unverified](https://wiki.rustclash.com/item/water-wheel) | Gives up to 30 rW in flowing water, more in the ocean or with fast flow, and up to 60 rW while a player turns it. The game caps water power at 30 and manual power at 60; Wireyard takes the output as set. |
| Wind Turbine | `wind_turbine` |  | `out` |  | `output` (0–150) | [sourced](https://rustrician.io/handbook/) | Output follows the wind and rises with height, so it has no sensible default. |

## Distribution

| Part | Type | Inputs | Outputs | Power | Settings | Confidence | Notes |
|---|---|---|---|---|---|---|---|
| Electrical Branch | `branch` | `in` | `out`, `branch` |  | `amount` (default 2, 1–10000000) | [verified](https://www.rustafied.com/updates/2024/4/11/fixes-and-forward-progress) | Takes off `amount` even when nothing is wired to `branch`, and that power is lost. Measured on a local server. |
| Cable Tunnel | `cable_tunnel` | `in1`, `in2`, `in3`, `in4` | `out1`, `out2`, `out3`, `out4` | uses 1 rW |  | [verified](https://github.com/MillionthOdin16/RustChangelog) | Takes four wires through a wall: each output carries what its input gets, with nothing taken off, though a battery sees it use 1 rW. |
| Root Combiner | `root_combiner` | `in1`, `in2` | `out` |  |  | [verified](https://rust.facepunch.com/news/waves-of-change) |  |
| Splitter | `splitter` | `in` | `out1`, `out2`, `out3` |  |  | [verified](https://rust.facepunch.com/news/waves-of-change) | Splits evenly across connected outputs; the remainder goes to the earliest ones. |

## Logic

| Part | Type | Inputs | Outputs | Power | Settings | Confidence | Notes |
|---|---|---|---|---|---|---|---|
| AND Switch | `and_switch` | `a`, `b` | `out` |  |  | [verified](https://rustrician.io/handbook/) | Outputs the larger input, not the sum, while both inputs have power. |
| Blocker | `blocker` | `in`, `block` | `out` |  |  | [verified](https://rustrician.io/handbook/) | Rust has no NOT gate; a blocker with constant power into `in` does the same job. |
| Button | `button` | `in` | `out` |  | `duration` (default 500, 100–10000) | [verified](https://github.com/MillionthOdin16/RustChangelog) | A press sends `in`, or 2 rW if `in` has less, for `duration` ms, rounded up to whole 0.1 s ticks. The button then stays pressed for 1 s and ignores presses. Both times were measured on a local server, and the 2 rW with nothing on `in` was checked in game. Rustrician's 0.25 s pulse is out of date. |
| Counter | `counter` | `in`, `increment`, `decrement`, `reset` | `out` |  | `passthrough` (default 0, 0–1)<br>`target` (default 10, 0–999) | [verified](https://github.com/MillionthOdin16/RustChangelog) | Counts up when power changes to a value above 0 at `increment`, down at `decrement`, and back to 0 at `reset`, between 0 and 999. Sends `in` to `out` once the count reaches `target`. With `passthrough` set, it always sends `in` on and stops counting. |
| Memory Cell | `memory_cell` | `in`, `set`, `reset`, `toggle` | `out`, `inv` |  |  | [verified](https://rustrician.io/handbook/) | Starts reset. Sends `in` to `out` while set and to `inv` while reset. `reset` does nothing while `set` has power. |
| OR Switch | `or_switch` | `a`, `b` | `out` |  |  | [verified](https://rustrician.io/handbook/) | Outputs the larger input, not the sum. |
| Pressure Pad | `pressure_pad` | `in` | `out` |  |  | [verified](https://github.com/MillionthOdin16/RustChangelog) | While stood on, sends `in` to `out`, and at least 1 rW for the first 0.5 s even with nothing on `in`. Costs nothing. Checked on a local server. |
| RAND Switch | `rand_switch` | `in`, `roll`, `reset` | `out` |  |  | [verified](https://github.com/MillionthOdin16/RustChangelog) | Power changing to a value above 0 at `roll` turns it on or off at even odds; at `reset` it turns it off. While on it passes `in` to `out`. Wireyard seeds the rolls from the part id, so a circuit rolls the same way every run. |
| Smart Switch | `smart_switch` | `in`, `on`, `off` | `out` |  | `on` (default 0, 0–1) | [verified](https://wiki.facepunch.com/rust/item/smart.switch) | Works like the switch, and can also be flipped from the Rust+ app. The 0.5 s it stays busy after a change is not modeled. |
| Switch | `switch` | `in`, `on`, `off` | `out` |  | `on` (default 0, 0–1) | [verified](https://rustrician.io/handbook/) | Toggled by hand in game; `on` is the position it starts in. Power arriving at the on or off input flips it. |
| Timer | `timer` | `in`, `trigger` | `out` |  | `length` (default 10, 1–3600) | [verified](https://github.com/MillionthOdin16/RustChangelog) | While `in` has power, power changing to a value above 0 at `trigger` sends `in` to `out` for `length` seconds. Triggering it again while it runs does nothing, and losing power stops it. |
| XOR Switch | `xor_switch` | `a`, `b` | `out` |  |  | [verified](https://rustrician.io/handbook/) | Passes whichever input has power while exactly one does. |

## Consumers

| Part | Type | Inputs | Outputs | Power | Settings | Confidence | Notes |
|---|---|---|---|---|---|---|---|
| Audio Alarm | `audio_alarm` | `in` |  | uses 1 rW |  | [verified](https://rustrician.io/handbook/) | It has no passthrough. |
| Auto Turret | `auto_turret` | `in` | `target`, `low_ammo`, `no_ammo` | uses 10 rW | `ammo` (default 100, 0–10000)<br>`target` (default 0, 0–1) | [verified](https://github.com/MillionthOdin16/RustChangelog) | Comes online 2 s after it gets 10 rW and goes offline at once without it. Each output gives 1 rW, but only when `in` is above 10: `target` while online with a target, `low_ammo` at 50 rounds or fewer, including none, and `no_ammo` with none. `target` and `ammo` stand in for what happens in game. The startup and the empty-turret outputs were measured on a local server. |
| Biofuel Generator | `biofuel_generator` | `in` | `stir` | uses 5 rW | `food` (default 0, 0–2)<br>0: None<br>1: Unstirred<br>2: Stirred | verified | Turns food into low grade fuel, and uses power instead of making it. It only drains a battery while it works, which takes food that has been stirred. `stir` gives 1 rW while it has power and its food needs stirring. |
| Boom Box | `boom_box` | `in`, `toggle` | `out` | uses 10 rW | `running` (default 1, 0–1) | [verified](https://wiki.rustclash.com/item/boom-box) | Plays while `toggle` has power, or once a player starts it, and `running` is whether it starts out playing. While it plays it uses 10 rW and gives the rest on its audio output. Losing power stops it until it is started again. |
| Bulb String Lights | `bulb_string_lights` | `in` | `out` | uses 5 rW |  | [verified](https://wiki.rustclash.com/item/bulb-string-lights) | Draw and slots read from a local server. |
| CCTV Camera | `cctv_camera` | `in` |  | uses 3 rW |  | [verified](https://wiki.facepunch.com/rust/item/cctv.camera) |  |
| Ceiling Fluorescent Light | `ceiling_fluorescent` | `in` | `out` | uses 2 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Ceiling Light | `ceiling_light` | `in` | `out` | uses 2 rW |  | [verified](https://rust.facepunch.com/news/waves-of-change) |  |
| Chandelier | `chandelier` | `in` | `out` | uses 4 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Computer Station | `computer_station` | `in` |  | uses 5 rW | `running` (default 1, 0–1) | [verified](https://rustrician.io/handbook/) | Only drains a battery while someone sits at it, which `running` stands in for. |
| Connected Speaker | `connected_speaker` | `in` | `out` | uses 1 rW |  | [verified](https://wiki.rustclash.com/item/connected-speaker) | The audio wire carries power: the output gives what is left after the 1 rW it uses. |
| Deluxe Christmas Lights | `deluxe_christmas_lights` | `in` | `out` | uses 5 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Digital Clock | `digital_clock` | `in` | `out` | uses 1 rW |  | [verified](https://wiki.rustclash.com/item/digital-clock) | When one of its alarms goes off, rings for 5 s and passes on what is left of `in` after its 1 rW while it does. Set an alarm off by hand; game time isn't modeled. The ring was checked on a local server. |
| Disco Ball | `disco_ball` | `in` | `out` | uses 1 rW |  | verified |  |
| Disco Floor | `disco_floor` | `in` | `out` | uses 1 rW |  | verified | The audio wire carries power: the output gives what is left after the 1 rW it uses. |
| Door Controller | `door_controller` | `in`, `open`, `close` | `out` | uses 1 rW |  | [verified](https://wiki.facepunch.com/rust/item/electric.doorcontroller) | Opens or closes when `open` or `close` changes to a value above 0, while powered. Power arriving opens the door unless `close` has power; losing power closes it unless `open` has power. Door travel time is not modeled. |
| Electric Furnace | `electric_furnace` | `in` |  | uses 3 rW |  | [verified](https://wiki.facepunch.com/rust/item/electric.furnace) | Drains a battery whether or not it is smelting. |
| Electric Heater | `electric_heater` | `in` | `out` | uses 3 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Elevator | `elevator` | `in`, `call1`, `call2` |  | uses 5 rW |  | [verified](https://rustrician.io/handbook/) | One powered floor runs the whole shaft. The call inputs bring the lift to this floor and use no power. |
| Fairy Lights | `fairy_lights` | `in` | `out` | uses 5 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Flasher Light | `flasher_light` | `in` | `out` | uses 1 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Fluid Switch & Pump | `fluid_switch` | `in`, `toggle` |  |  | `on` (default 0, 0–1) | [verified](https://rustrician.io/handbook/) | Uses no power. It lets fluid through while it is on: `toggle` turns it on when it gets power and off when it loses it, and `on` is how it starts. Its pump runs while Pump Power has any power. |
| Fluorescent Light | `fluorescent_light` | `in` | `out` | uses 1 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Fogger-3000 | `fogger` | `in`, `on`, `off` |  |  |  | [verified](https://github.com/MillionthOdin16/RustChangelog) | Uses no power. Switches like the strobe light, but only starts with fuel in it, which Wireyard doesn't check. |
| Fridge | `fridge` | `in` |  | uses 5 rW |  | [verified](https://rustrician.io/handbook/) |  |
| HBHF Sensor | `hbhf_sensor` | `in` | `out` | uses 1 rW | `players` (default 1, 1–100) | [verified](https://github.com/MillionthOdin16/RustChangelog) | While it detects players, sends 1 rW per player to `out`, up to what is left of `in` after its 1 rW. `players` sets how many it sees. Which players count depends on its settings in game. Checked on a local server. |
| Hopper | `hopper` | `in` |  | uses 8 rW |  | [verified](https://wiki.rustclash.com/item/hopper) | Draw and slots read from a local server. Its industrial slots are not modeled. |
| Ice Sculpture | `ice_sculpture` | `in` | `out` | uses 2 rW |  | verified |  |
| Igniter | `igniter` | `in` |  | uses 2 rW |  | [verified](https://rustrician.io/handbook/) | It has no passthrough. |
| Industrial Conveyor | `industrial_conveyor` | `in`, `on`, `off` | `out`, `fail`, `pass` | uses 1 rW | `moving` (default 0, 0–1)<br>`running` (default 1, 0–1) | [verified](https://rustrician.io/handbook/) | Only drains a battery while it is turned on, and `running` is whether it starts out on. It carries on where it left off after losing power. The filter outputs give 1 rW, starting 5 s after it is turned on or gets power back: `pass` while it finds items to move and `fail` while it finds none, which `moving` stands in for. |
| Industrial Crafter | `industrial_crafter` | `in`, `toggle`, `on`, `off` |  | uses 1 rW | `running` (default 1, 0–1) | [verified](https://rust.facepunch.com/news/waves-of-change) | Only drains a battery while it is turned on, and `running` is whether it starts out on. Losing power turns it off until it is turned on again. It has no passthrough. |
| Industrial Wall Light | `industrial_light` | `in` | `out` | uses 1 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Jukebox | `jukebox` | `in`, `toggle` | `out` | uses 10 rW | `running` (default 1, 0–1) | verified | Works like the boom box. |
| Laser Detector | `laser_detector` | `in` | `out` | uses 1 rW |  | [verified](https://github.com/MillionthOdin16/RustChangelog) | While it detects something in its beam and has at least 1 rW, sends all of `in` to `out`. Turn detection on and off by hand. Checked on a local server. |
| Laser Light | `laser_light` | `in` | `out` | uses 1 rW |  | [verified](https://wiki.rustclash.com/item/laser-light) | The audio wire carries power: the output gives what is left after the 1 rW it uses. |
| Light-Up Frame | `light_up_frame` | `in` | `out` | uses 1 rW |  | verified | Every size uses the same power. |
| Microphone Stand | `microphone_stand` | `in` | `out` | uses 5 rW |  | [verified](https://wiki.rustclash.com/item/microphone-stand) | The audio wire carries power: the output gives what is left after the 5 rW it uses, whether or not anyone is speaking. |
| Mini Fridge | `mini_fridge` | `in` |  | uses 2 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Modular Car Lift | `modular_car_lift` | `in` |  | uses 5 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Large Neon Sign | `neon_sign_large` | `in` | `out` | uses 6 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Large Animated Neon Sign | `neon_sign_large_animated` | `in`, `frame1`, `frame2`, `frame3`, `frame4`, `frame5` | `out` | uses 7 rW |  | [verified](https://rustrician.io/handbook/) | Power at a frame input picks the frame it shows. The passthrough gives what is left of the input that changed last, so a frame input losing power cuts it until another input changes. |
| Medium Neon Sign | `neon_sign_medium` | `in` | `out` | uses 4 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Medium Animated Neon Sign | `neon_sign_medium_animated` | `in`, `frame1`, `frame2`, `frame3` | `out` | uses 5 rW |  | [verified](https://rustrician.io/handbook/) | Power at a frame input picks the frame it shows. The passthrough gives what is left of the input that changed last, so a frame input losing power cuts it until another input changes. |
| Small Neon Sign | `neon_sign_small` | `in` | `out` | uses 2 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Paintable Reactive Target | `paintable_reactive_target` | `in`, `reset`, `lower` | `out` | uses 1 rW |  | verified | Works like the reactive target. |
| Powered Water Purifier | `powered_water_purifier` | `in` |  | uses 5 rW |  | [verified](https://rustrician.io/handbook/) |  |
| PTZ CCTV Camera | `ptz_cctv_camera` | `in` |  | uses 3 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Reactive Target | `reactive_target` | `in`, `reset`, `lower` | `out` | uses 1 rW |  | [verified](https://github.com/MillionthOdin16/RustChangelog) | While lowered, sends what is left of `in` after its 1 rW to `out`. Knocked down, it gives 1 rW for 0.5 s even without power and stands back up after 6 s. Power arriving at `reset` stands it up and at `lower` lowers it, but not within 1 s of its last move, or 0.25 s while `reset` has power. Knocking down and standing up were checked on a local server. |
| RF Broadcaster | `rf_broadcaster` | `in` |  | uses 1 rW | `frequency` (default 1, 1–9999) | [verified](https://github.com/MillionthOdin16/RustChangelog) | Broadcasts on `frequency` while `in` has any power. Every receiver on that frequency hears it, whatever the distance. Checked on a local server; the 1 s minimum broadcast in older game code no longer applies. |
| RF Receiver | `rf_receiver` | `in` | `out` | uses 1 rW | `frequency` (default 1, 1–9999) | [verified](https://github.com/MillionthOdin16/RustChangelog) | While something broadcasts on its `frequency`, passes on what is left of `in` after its 1 rW. Checked on a local server. |
| SAM Site | `sam_site` | `in`, `mode` | `target`, `low_ammo`, `no_ammo`, `out` | uses 25 rW | `ammo` (default 100, 0–10000)<br>`target` (default 0, 0–1) | [verified](https://github.com/MillionthOdin16/RustChangelog) | Like the auto turret, but uses 25 rW and needs no startup, `low_ammo` gives its signal only below 5 rounds and not when empty, and `out` passes on what is left of `in` after the 25 rW. Power at `mode` switches between targeting all aircraft and only hostile ones, which Wireyard doesn't model. |
| Search Light | `search_light` | `in` | `out` | uses 10 rW |  | [verified](https://rustrician.io/handbook/) | Pulsing it faster than once a second damages it. |
| Seismic Sensor | `seismic_sensor` | `in` | `out` | uses 1 rW | `level` (default 3, 1–3)<br>1: Light (Landmines, F1 grenades, beancans, HV and incendiary rockets, flame turrets)<br>2: Medium (Satchel charges, explosive ammo, 40 mm HE grenades, mortar shells)<br>3: Heavy (C4, rockets, MLRS rockets) | [verified](https://github.com/MillionthOdin16/RustChangelog) | While powered, a vibration sends its level to `out`, not the input power, until 3 s after the last one; a stronger vibration raises the level. Losing power clears it. Shake it with a press; `level` sets what caused it. Levels were read from the prefabs on a local server; the 3 s hold was measured there. |
| Shutter Frame | `shutter_frame` | `in` | `out` |  |  | verified | Uses no power, but needs some to switch. Every size is the same. |
| Simple Light | `simple_light` | `in` | `out` | uses 1 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Siren Light | `siren_light` | `in` | `out` | uses 1 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Smart Alarm | `smart_alarm` | `in` | `out` | uses 1 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Snow Machine | `snow_machine` | `in`, `on`, `off` |  |  |  | [verified](https://github.com/MillionthOdin16/RustChangelog) | Uses no power. Switches like the strobe light, but only starts with fuel in it, which Wireyard doesn't check. |
| Sound Light | `sound_light` | `in` | `out` | uses 1 rW |  | [verified](https://wiki.rustclash.com/item/sound-light) | The audio wire carries power: the output gives what is left after the 1 rW it uses. |
| Spooky Speaker | `spooky_speaker` | `on`, `off` |  |  |  | verified | Uses no power. It keeps playing after power arrives at `on`, until power arrives at `off`. |
| Spot Light | `spot_light` | `in` | `out` | uses 5 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Storage Adaptor | `storage_adaptor` | `in` | `out` | uses 1 rW |  | [verified](https://rustrician.io/handbook/) | Takes 1 rW off what it passes on, but adds nothing to what a battery sees it use. |
| Storage Monitor | `storage_monitor` | `in` | `out`, `passthrough` | uses 1 rW |  | [verified](https://github.com/MillionthOdin16/RustChangelog) | Uses 1 rW and passes the rest to `passthrough`. When what is in the container it sits on changes, `out` gives 1 rW of that for 0.5 s. Checked on a local server. |
| Strobe Light | `strobe_light` | `in`, `on`, `off` |  |  |  | [verified](https://github.com/MillionthOdin16/RustChangelog) | Uses no power. On while `in` has power, and when power arrives at `on`; off when `in` loses power, and when power arrives at `off`. It wears out while on. |
| Electric Table Lamp | `table_lamp` | `in` | `out` | uses 1 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Telephone | `telephone` | `in` | `out` | uses 1 rW | `ringing` (default 0, 0–1) | [verified](https://wiki.rustclash.com/item/telephone) | Passes on what is left of its power only while it rings or is in a call, which `ringing` stands in for. |
| Tesla Coil | `tesla_coil` | `in` |  | uses 25 rW |  | [verified](https://github.com/MillionthOdin16/RustChangelog) | Draws up to 25 rW, and does more damage the more it gets, up to 35 per second. In game it works with less than 25; Wireyard only turns it on at 25. |
| Tripod Spot Light | `tripod_spot_light` | `in` | `out` | uses 5 rW |  | [verified](https://wiki.rustclash.com/item/tripod-spot-light) | Draw and slots read from a local server. |
| Twitch Rivals Neon Sign | `twitch_neon_sign` | `in` | `out` | uses 1 rW |  | [verified](https://wiki.rustclash.com/item/twitch-rivals-neon-sign) | Draw and slots read from a local server. |
| Vending Machine | `vending_machine` | `in` |  | uses 5 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Wall Cabinet | `wall_cabinet` | `in` | `out` | uses 1 rW |  | [verified](https://rustrician.io/handbook/) |  |
| Water Pump | `water_pump` | `in` |  | uses 5 rW |  | [verified](https://rustrician.io/handbook/) | Its only output carries water, so it has no electrical passthrough. |
| Weapon Rack | `weapon_rack` | `in` | `out` | uses 1 rW |  | [verified](https://rustrician.io/handbook/) |  |
