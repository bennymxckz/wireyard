//! Makes room for parts that are drawn at a new size, without losing the
//! layout they're in.
//!
//! Every two parts are kept apart in one direction: the one they were already
//! apart in, or if that's both, the one that needs less moving. Columns and
//! rows stay in order, and so do parts within them. Each is then moved halfway
//! between where it ends up if parts only move forwards, and only backwards.

use std::collections::{BTreeMap, BTreeSet};

use super::{Graph, PORT_ROW, Ports, Size};
use crate::catalog::Catalog;
use crate::circuit::Circuit;

/// Space left between parts, across and down, unless they were closer before.
const LEAST_GAP: [i32; 2] = [64, 32];

/// Moves parts laid out at the sizes in `before` so they fit at the sizes in
/// `after`. Parts that share a column or a row still do, and wires that were
/// level stay level where there's room. Nothing moves if it already fits.
///
/// Does nothing unless every part has a position.
pub fn make_room(
    circuit: &Circuit,
    catalog: &Catalog,
    positions: &mut BTreeMap<String, [i32; 2]>,
    before: &BTreeMap<String, Size>,
    after: &BTreeMap<String, Size>,
) {
    let old = Graph::new(circuit, catalog, before, Ports::Rows);
    let new = Graph::new(circuit, catalog, after, Ports::Rows);
    let mut taken = BTreeSet::new();
    let mut places = Vec::new();
    for (old, new) in old.parts.iter().zip(&new.parts) {
        let Some(&[x, y]) = positions.get(&old.id) else {
            return;
        };
        let mut at = [x, y + old.size.port];
        // A part exactly on top of another goes below it.
        while !taken.insert(at) {
            at[1] += 1;
        }
        places.push(Place {
            at,
            before: old.size,
            after: new.size,
        });
    }

    let mut columns = Lines::new(&places, 0);
    let mut rows = Lines::new(&places, 1);
    for (i, a) in places.iter().enumerate() {
        for b in &places[..i] {
            let across = Gap::between(a, b, 0);
            let down = Gap::between(a, b, 1);
            if across.ease() >= down.ease() {
                columns.keep(across);
            } else {
                rows.keep(down);
            }
        }
    }
    let level = old.wires.iter().filter_map(|wire| {
        let row = |port: usize| i32::try_from(port).unwrap_or(0) * PORT_ROW;
        let [from, to] = [places[wire.from].at[1], places[wire.to].at[1]];
        (from + row(wire.output) == to + row(wire.input)).then_some([from, to])
    });

    let x = columns.spread([]);
    let y = rows.spread(level);
    for (part, place) in new.parts.iter().zip(&places) {
        let [left, port] = place.at;
        positions.insert(part.id.clone(), [x[&left], y[&port] - place.after.port]);
    }
}

struct Place {
    /// The part's left edge and the height of its first port.
    at: [i32; 2],
    before: Size,
    after: Size,
}

/// How far a part reaches before and after its place, across or down.
fn reach(size: Size, axis: usize) -> [i32; 2] {
    match axis {
        0 => [0, size.width],
        _ => [size.port, size.height - size.port],
    }
}

/// The space between two parts, across or down.
struct Gap {
    from: i32,
    to: i32,
    /// How far apart they were. Negative if they overlapped.
    was: i32,
    /// The least distance from one place to the other.
    least: i32,
}

impl Gap {
    fn between(a: &Place, b: &Place, axis: usize) -> Gap {
        let (a, b) = if a.at[axis] <= b.at[axis] {
            (a, b)
        } else {
            (b, a)
        };
        let [from, to] = [a.at[axis], b.at[axis]];
        let was = to - from - reach(a.before, axis)[1] - reach(b.before, axis)[0];
        let gap = if was < 0 {
            LEAST_GAP[axis]
        } else {
            was.min(LEAST_GAP[axis])
        };
        Gap {
            from,
            to,
            was,
            least: gap + reach(a.after, axis)[1] + reach(b.after, axis)[0],
        }
    }

    /// Orders gaps by how well they suit keeping the parts apart. Parts level
    /// with each other can't be moved apart in that direction.
    fn ease(&self) -> (bool, bool, i32) {
        let apart = self.was >= 0;
        let spare = if apart {
            self.to - self.from - self.least
        } else {
            self.was
        };
        (self.from != self.to, apart, spare)
    }
}

/// The columns or rows of a layout, by where they were.
struct Lines {
    places: Vec<i32>,
    /// The least distance from one line to another.
    gaps: BTreeMap<(usize, usize), i32>,
}

impl Lines {
    fn new(parts: &[Place], axis: usize) -> Lines {
        let places: BTreeSet<i32> = parts.iter().map(|p| p.at[axis]).collect();
        Lines {
            gaps: (1..places.len()).map(|i| ((i - 1, i), 0)).collect(),
            places: places.into_iter().collect(),
        }
    }

    fn index(&self, place: i32) -> usize {
        self.places.partition_point(|&p| p < place)
    }

    fn keep(&mut self, gap: Gap) {
        let lines = (self.index(gap.from), self.index(gap.to));
        let least = self.gaps.entry(lines).or_insert(gap.least);
        *least = gap.least.max(*least);
    }

    /// Where each line goes. Lines in `fixed` stay as far apart as they were
    /// if nothing is in the way.
    fn spread(&self, fixed: impl IntoIterator<Item = [i32; 2]>) -> BTreeMap<i32, i32> {
        let mut gaps: Vec<(usize, usize, i32)> =
            self.gaps.iter().map(|(&(a, b), &g)| (a, b, g)).collect();
        // Lines only have to stay in order so far, so there's always a way.
        let mut forwards = push(&self.places, &gaps).expect("lines are in order");
        for [a, b] in fixed {
            if a == b {
                continue;
            }
            let (from, to) = (self.index(a), self.index(b));
            gaps.extend([(from, to, b - a), (to, from, a - b)]);
            match push(&self.places, &gaps) {
                Some(places) => forwards = places,
                None => gaps.truncate(gaps.len() - 2),
            }
        }
        // Backwards is forwards with everything mirrored.
        let mirrored: Vec<i32> = self.places.iter().map(|p| -p).collect();
        for (from, to, _) in &mut gaps {
            std::mem::swap(from, to);
        }
        let backwards = push(&mirrored, &gaps).expect("the same gaps fit forwards");
        self.places
            .iter()
            .zip(forwards.iter().zip(backwards))
            .map(|(&place, (forwards, backwards))| (place, (forwards - backwards).div_euclid(2)))
            .collect()
    }
}

/// Moves places forwards until every gap is wide enough. There's no way to if
/// it takes more rounds than there are places.
fn push(places: &[i32], gaps: &[(usize, usize, i32)]) -> Option<Vec<i32>> {
    let mut places = places.to_vec();
    for _ in 0..=places.len() {
        let mut moved = false;
        for &(from, to, least) in gaps {
            if places[to] < places[from] + least {
                places[to] = places[from] + least;
                moved = true;
            }
        }
        if !moved {
            return Some(places);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CircuitFile;

    const BADGE: Size = Size {
        width: 172,
        height: 142,
        port: 125,
    };
    const CARD: Size = Size {
        width: 176,
        height: 233,
        port: 140,
    };
    const TILE: Size = Size {
        width: 240,
        height: 98,
        port: 55,
    };

    fn circuit(wires: &[&str], parts: usize) -> Circuit {
        let parts: String = (0..parts)
            .map(|i| format!("p{i} = {{ type = \"branch\", amount = 1 }}\n"))
            .collect();
        let source =
            format!("format = 1\nrules = \"vanilla-2026-12\"\nwires = {wires:?}\n[parts]\n{parts}");
        CircuitFile::from_toml(&source).unwrap().circuit
    }

    /// Where parts go when they were drawn at one size and are now at another.
    fn moved(wires: &[&str], at: &[[i32; 2]], before: Size, after: Size) -> Vec<[i32; 2]> {
        let named = |i: usize| format!("p{i}");
        let sizes = |size| (0..at.len()).map(|i| (named(i), size)).collect();
        let mut positions = at.iter().enumerate().map(|(i, &p)| (named(i), p)).collect();
        make_room(
            &circuit(wires, at.len()),
            Catalog::vanilla(),
            &mut positions,
            &sizes(before),
            &sizes(after),
        );
        (0..at.len()).map(|i| positions[&named(i)]).collect()
    }

    fn overlap(a: [i32; 2], b: [i32; 2], size: Size) -> bool {
        (a[0] - b[0]).abs() < size.width && (a[1] - b[1]).abs() < size.height
    }

    #[test]
    fn parts_that_fit_stay_put() {
        let at = [[0, 0], [175, 3], [900, -40], [0, 150]];
        assert_eq!(moved(&[], &at, BADGE, BADGE), at);
    }

    #[test]
    fn a_column_spreads_from_its_middle() {
        let at = [[0, 0], [0, 180], [0, 360]];
        let p = moved(&[], &at, BADGE, CARD);
        let ports: Vec<i32> = p.iter().map(|[_, y]| y + CARD.port).collect();
        assert_eq!(ports[1], 180 + BADGE.port);
        assert_eq!(ports[1] - ports[0], CARD.height + 32);
        assert_eq!(ports[2] - ports[1], CARD.height + 32);
        assert!(p.iter().all(|[x, _]| *x == 0));
    }

    #[test]
    fn columns_and_rows_stay_lined_up() {
        // The part on the right has room, but moves with its row.
        let at = [[0, 0], [0, 180], [268, 180], [268, 900]];
        let p = moved(&[], &at, BADGE, CARD);
        assert_eq!(p[1][1], p[2][1]);
        assert_eq!(p[3][1] + CARD.port, 900 + BADGE.port);

        let p = moved(&[], &at, BADGE, TILE);
        assert_eq!(p[2][0], p[3][0]);
        assert_eq!(p[2][0] - p[0][0], TILE.width + 64);
    }

    #[test]
    fn a_level_wire_between_rows_stays_level() {
        // A branch output is one row below the other output.
        let at = [[0, 0], [268, PORT_ROW], [268, 220]];
        let p = moved(&["p0.branch -> p1.in"], &at, BADGE, CARD);
        assert_eq!(p[1][1] - p[0][1], PORT_ROW);
        assert!(p[2][1] - p[1][1] >= CARD.height);
    }

    #[test]
    fn a_level_wire_gives_way_to_parts_that_need_the_room() {
        // Level wires step down past a part back into the first column.
        let wires = [
            "p0.branch -> p1.in",
            "p1.branch -> p2.in",
            "p2.branch -> p3.in",
            "p3.branch -> p4.in",
            "p4.branch -> p5.in",
            "p5.branch -> p6.in",
        ];
        let at = [0, 1, 2, 3, 2, 1, 0].map(|column| column * 268);
        let at: Vec<[i32; 2]> = (0..).zip(at).map(|(i, x)| [x, i * PORT_ROW]).collect();
        let p = moved(&wires, &at, BADGE, CARD);
        assert!(p[6][1] - p[0][1] >= CARD.height);
    }

    #[test]
    fn overlapping_parts_are_separated() {
        let at = [[0, 0], [0, 0], [100, 20], [0, 130]];
        let p = moved(&[], &at, CARD, CARD);
        for i in 0..p.len() {
            for j in 0..i {
                assert!(!overlap(p[i], p[j], CARD), "{p:?}");
            }
        }
    }

    #[test]
    fn scattered_parts_never_overlap_and_keep_their_order() {
        let mut seed = 1u32;
        let mut random = |below: u32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            i32::try_from((seed >> 16) % below).unwrap()
        };
        for round in 0..200 {
            let at: Vec<[i32; 2]> = (0..20).map(|_| [random(1500), random(1500)]).collect();
            let sizes = [BADGE, CARD, TILE];
            let (before, after) = (sizes[round % 3], sizes[round / 3 % 3]);
            let p = moved(&[], &at, before, after);
            for i in 0..p.len() {
                for j in 0..p.len() {
                    assert!(i == j || !overlap(p[i], p[j], after), "{at:?}");
                    assert!(at[i][0] > at[j][0] || p[i][0] <= p[j][0], "{at:?}");
                    assert!(at[i][1] > at[j][1] || p[i][1] <= p[j][1], "{at:?}");
                }
            }
        }
    }
}
