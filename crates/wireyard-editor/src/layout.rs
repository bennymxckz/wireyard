use std::collections::BTreeMap;

use wireyard_core::{Catalog, layout::Size};

use crate::CircuitData;

/// Lays out parts so power reads left to right, spacing them by their size as
/// drawn. With `all`, every part moves; otherwise only parts missing from
/// `positions` are placed.
pub fn arrange(
    circuit: CircuitData,
    mut positions: BTreeMap<String, [i32; 2]>,
    sizes: &BTreeMap<String, Size>,
    all: bool,
) -> Result<BTreeMap<String, [i32; 2]>, String> {
    let circuit = circuit.build().map_err(|e| e.to_string())?;
    wireyard_core::layout::arrange(&circuit, Catalog::vanilla(), &mut positions, sizes, all);
    Ok(positions)
}

/// Moves parts laid out at the sizes in `before` so they fit at the sizes in
/// `after`, keeping the layout they're in.
pub fn make_room(
    circuit: CircuitData,
    mut positions: BTreeMap<String, [i32; 2]>,
    before: &BTreeMap<String, Size>,
    after: &BTreeMap<String, Size>,
) -> Result<BTreeMap<String, [i32; 2]>, String> {
    let circuit = circuit.build().map_err(|e| e.to_string())?;
    wireyard_core::layout::make_room(&circuit, Catalog::vanilla(), &mut positions, before, after);
    Ok(positions)
}
