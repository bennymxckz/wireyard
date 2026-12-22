# In-game harness

Runs circuits on a real Rust dedicated server, records what every port does frame by frame,
and compares that with what `wireyard-core` predicts.

The recordings are kept in `recordings/`, so `cargo test` compares the simulator with the game
without a server. Every part marked `verified` in `rules/vanilla.toml` has to appear in a case.

It has two halves:

- `plugin/WireyardHarness.cs`, a server plugin. It works with Carbon or Oxide, since it only
  uses the Oxide plugin API.
- `src/`, the `wireyard-harness` runner. It turns a case into a script, sends it over WebRCON,
  and compares the trace that comes back.

## Server setup

Install the server with [SteamCMD](https://developer.valvesoftware.com/wiki/SteamCMD) (app
258550). Then unpack Carbon's `Carbon.Windows.Release.zip` from its
[releases](https://github.com/CarbonCommunity/Carbon/releases) into the server folder, and copy
the plugin into `carbon/plugins`.

```sh
steamcmd +force_install_dir C:\rust-server +login anonymous +app_update 258550 validate +quit
```

Start it with a small map, and with RCON open only on localhost:

```sh
RustDedicated.exe -batchmode -nographics +server.identity wireyard +server.ip 127.0.0.1 ^
  +server.level "Procedural Map" +server.worldsize 1000 +server.seed 1 +server.maxplayers 1 ^
  +server.encryption 0 +aimanager.nav_disable true +aimanager.nav_wait false ^
  +rcon.web 1 +rcon.ip 127.0.0.1 +rcon.port 28016 +rcon.password <password>
```

Nothing on the server needs AI, decay or saving, so turn them off in
`server/wireyard/cfg/server.cfg`:

```
server.saveinterval 86400
decay.scale 0
decay.upkeep false
fps.limit 100
ai.npc_enable false
ai.scientist_spawners_enabled false
ai.think false
ai.move false
spawn.min_density 0
spawn.max_density 0
spawn.respawn_populations false
cargoship.event_enabled false
bradley.enabled false
```

Set each animal's `<animal>.population` to 0 as well. With these settings the server starts in
about 80 s and uses about 3 GB of memory. The server frame rate sets how finely the trace can
time a change, so keep `fps.limit` the same between runs you compare.

## Running cases

```sh
cargo run -p wireyard-harness -- harness/cases/*.toml
WIREYARD_RCON_PASSWORD=<password> cargo run -p wireyard-harness -- \
    harness/cases/*.toml --server 127.0.0.1:28016 --save
cargo run -p wireyard-harness -- harness/cases/door-controller.toml --predict
```

The first command compares the simulator with the recordings. The second runs the cases on the
server, all at the same time, and keeps what happened as the new recordings. Do that after each
game update: a test that then fails is a rule that changed. The third prints what the simulator
does.

`--save` also writes `recordings/parts.json`, with the ports and power use the game gives each
part.

A case names a `.wyc` circuit and a list of actions:

```toml
name = "Door controller opens on power and closes on power loss"
circuit = "door-controller.wyc"
duration = 6.0
actions = [
    { at = 0.5, part = "sw", action = "switch", value = 1 },
    { at = 3.5, part = "sw", action = "switch", value = 0 },
]
```

Actions are `press` (a button), `switch` (a switch, `value` 0 or 1) and `output` (a test
generator's power). Times are seconds after recording starts. The server builds the circuit
and gives it 2 s to settle before recording.

## What's compared

The runner compares every output port, and the state of each consumer (powered), switch (on)
and door controller (door open). A signal matches when it takes the same values in the same
order, and each change is within the case's `tolerance` of the simulator's (0.15 s if not set).

Each battery in game counts its seconds from when it was placed, and not quite evenly. Cases
with batteries need a longer tolerance, and compare how much the charge changes at each step.

A few signals can't be compared, because they are random in game or the plugin can't read them
in time. The case lists them under `ignore` with the reason.

The simulator stamps each tick with the time it starts. A part whose input changes at `t`
shows its new output at `t`, and the next part sees it at `t + 0.1`.

## Adding part types

`prefab()` in `src/case.rs` maps part types to prefabs. Slots are assumed to follow the order
of the ports in `rules/vanilla.toml`, and `slots()` lists the parts where they don't. Check a
new entry on the server with `wireyard.slots <prefab>`, which lists the prefab's slot names in
order.
