# How power works

Power in Rust is a whole number of rW. Every output takes one wire and so does every input.

## Timing

A change crosses a whole chain at once: flip a switch and the light at the end of a long chain
comes on in the same moment. What slows things down is that each part updates at most once every
0.1 s. A part that updated less than 0.1 s ago holds a new change until its 0.1 s is up, then
passes it on.

Wireyard steps through time in 0.1 s ticks. On each tick a change spreads through every part that
hasn't updated yet that tick, and a part that already has takes it on the next tick. So a switch
flicked off and on again 0.1 s apart is seen at the far end both times, and a loop goes round at
most once per tick.

## Sources

Generators, solar panels, wind turbines and batteries push a fixed amount of power whatever is
connected to them. A solar panel gives up to 20 rW depending on the sun; a test generator gives
whatever it's set to on each of its three outputs.

## Consumers

A consumer turns on when its input is at least what it uses, and passes the rest on through its
output. When it doesn't have enough power it's off and passes nothing, so the parts after it get
nothing either. In a chain, the first parts get served first.

## Splitting power

- **Splitter:** divides its input evenly between the outputs that are wired. The remainder goes
  to the first ones, so 100 rW becomes 34, 33 and 33.
- **Branch:** sends its set amount out of `branch` and the rest out of `out`. With nothing wired
  to `branch`, all of it goes out of `out`.
- **Root combiner:** adds its two inputs. An input stops counting if the combiner feeds itself,
  or if the path upstream of it is more than 15 parts long, counting the source.

Distribution and logic parts use no power themselves.

## Loops

A loop of 8 parts or fewer short-circuits: the input that closes the loop gets nothing. Longer
loops aren't caught, but they can't make power out of nothing. Batteries and sources break loops,
since what they put out doesn't depend on what they're given.

## Logic

- **Switch:** passes its input while on. Power arriving at `on` turns it on, and at `off` turns
  it off.
- **Blocker:** passes its input unless `block` has power. Rust has no NOT gate, and a blocker with
  constant power into `in` does that job.
- **AND, OR, XOR:** output the larger of their two inputs, not the sum. AND needs power on both,
  XOR on exactly one.
- **Memory cell:** starts reset. Power arriving at `set`, `reset` or `toggle` changes it. While
  set it sends `in` to `out`, and while reset to `inv`.

Inputs that only switch a part, like `set` or `block`, react when power arrives, not while it
stays on.

## Machines and audio

Boom boxes, conveyors and crafters only work, and only drain a battery, while they are turned on.
A boom box or crafter that loses power stays off until it is turned on again. A conveyor carries
on by itself.

Audio wires carry power. A boom box that is playing gives what is left of its input on its audio
output, and each speaker or light takes 1 rW and passes on the rest.

## Batteries

| Battery | Output | Capacity |
|---|---|---|
| Small | 15 rW | 400 rW·min |
| Medium | 50 rW | 9,000 rW·min |
| Large | 100 rW | 24,000 rW·min |

A battery gives its full output for as long as it has charge, but it only drains by what the
powered parts after it actually use (its *active usage*, capped at its output). Once a second it
keeps 80% of what comes in, up to four times its output, and takes away its active usage. To hold
its charge steady it needs 1.25 times what it supplies.

Power going into a battery never passes straight through. When one runs empty, its output stops
for 2 s before it tries again.

## An example

A solar panel in full sun runs a furnace off a branch, and a light and a heater in a chain off
what's left:

```toml
format = 1
rules = "vanilla-2026-12"
wires = [
    "sun.out -> br.in",
    "br.branch -> furnace.in",
    "br.out -> light.in",
    "light.out -> heater.in",
]

[parts]
br = { type = "branch", amount = 3 }
furnace = { type = "electric_furnace" }
heater = { type = "electric_heater" }
light = { type = "ceiling_light" }
sun = { type = "solar_panel" }
```

The furnace gets 3 rW and turns on. The light gets the other 17, uses 2 and passes 15 to the
heater, which uses 3.
