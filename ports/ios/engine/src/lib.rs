pub mod core {
    #[path = "../../../../../tessera-grid-rs/src/core/boundary.rs"]
    pub mod boundary;
    #[path = "../../../../../tessera-grid-rs/src/core/grid.rs"]
    pub mod grid;
    pub use boundary::BoundaryMode;
    pub use grid::{Grid, NeighborBuffers, PARALLEL_CELL_THRESHOLD};
}
#[path = "../../../../tessera-grid-rs/src/patterns.rs"]
mod patterns;
#[path = "../../../../tessera-grid-rs/src/automata/mod.rs"]
mod automata;
use automata::{Automaton, ConwayLife};
#[no_mangle]
pub unsafe extern "C" fn tg_step(cells: *mut u8, width: usize, height: usize) {
    if cells.is_null() || !(1..=512).contains(&width) || !(1..=512).contains(&height) { return; }
    let cells = std::slice::from_raw_parts_mut(cells, width * height);
    let mut engine = ConwayLife::new(width, height);
    engine.set_cells(cells);
    engine.step();
    cells.copy_from_slice(engine.get_grid().cells());
}
