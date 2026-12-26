use wireyard_core::circuit::CircuitError;
use wireyard_core::{Catalog, Check, Circuit, CircuitFile, Simulation};

/// The circuit open in the editor and its running simulation.
#[derive(Debug)]
pub struct Open {
    pub circuit: Circuit,
    pub checks: Vec<Check>,
    pub sim: Simulation,
    /// Counts the edits made by AI tools. The editor says which one it has
    /// caught up with, so it can't undo a newer one by accident.
    pub revision: u64,
}

impl Open {
    pub fn new(circuit: Circuit, checks: Vec<Check>) -> Result<Open, Vec<CircuitError>> {
        let sim = Simulation::new(&circuit, Catalog::vanilla())?;
        Ok(Open {
            circuit,
            checks,
            sim,
            revision: 0,
        })
    }

    /// Swaps in a changed circuit. Power carries over, so only the parts
    /// affected by the change notice.
    pub fn replace(
        &mut self,
        circuit: Circuit,
        checks: Vec<Check>,
    ) -> Result<(), Vec<CircuitError>> {
        let mut next = Open::new(circuit, checks)?;
        next.sim.carry_over(&self.sim);
        next.revision = self.revision;
        *self = next;
        Ok(())
    }

    /// Swaps in a different circuit, with nothing left over from this one.
    pub fn restart(
        &mut self,
        circuit: Circuit,
        checks: Vec<Check>,
    ) -> Result<(), Vec<CircuitError>> {
        let mut next = Open::new(circuit, checks)?;
        next.revision = self.revision;
        *self = next;
        Ok(())
    }

    /// The circuit as a file, without the editor's layout.
    pub fn file(&self) -> CircuitFile {
        CircuitFile {
            name: None,
            rules: Catalog::vanilla().ruleset().to_owned(),
            circuit: self.circuit.clone(),
            checks: self.checks.clone(),
            layout: Default::default(),
        }
    }
}
