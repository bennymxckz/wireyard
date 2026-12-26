# Introduction

Wireyard simulates the electricity system of the game [Rust](https://rust.facepunch.com/). You
place parts, wire them together and watch where the power goes, tick by tick, the way the game
works it out.

**Examples** in the toolbar has circuits to start from, such as an airlock and a raid alarm. Opening
one gives you a copy to change.

Wireyard is in early development. So far there is:

- the engine, which follows the game's rules for sources, batteries, splitters, branches, root
  combiners, switches, logic gates, memory cells and about 40 consumers,
- a desktop editor that runs the engine live as you build,
- a plain-text circuit file format that is easy to read in a diff or write by hand.

The rules come from Facepunch's patch notes and well-maintained community references. Each part
in the rules file says where its numbers come from and how sure we are of them. If the game does
something different, please [report it](https://github.com/bennymxckz/wireyard/issues/new/choose)
with the *Rule mismatch* form.
