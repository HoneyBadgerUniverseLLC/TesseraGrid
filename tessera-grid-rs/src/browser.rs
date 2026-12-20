//! Experimental bounded browser engine bridge, not the native GUI.
//!
//! This is a deliberately small, serial, single-threaded wrapper around the
//! same [`Simulation`] the native GUI and CLI drive. It never touches the
//! filesystem, processes, the clipboard or native dialogs, and it only exposes
//! modes and patterns the parity tests have validated.

use crate::core::BoundaryMode;
use crate::sim::{RuleSpec, Simulation};
use std::collections::VecDeque;
use wasm_bindgen::prelude::*;

/// Grid side allowed in the browser preview. Small enough for a serial step on
/// the main thread, large enough to show the built-in patterns.
pub const BROWSER_MIN_SIDE: usize = 16;
pub const BROWSER_MAX_SIDE: usize = 128;

/// Steps a single `step` call may perform, bounding work per animation frame.
const MAX_STEPS_PER_CALL: u32 = 32;
// A bounded compact browser profile: 16 prior complete canonical boards.
const REPEAT_DEPTH: usize = 16;
const REPEAT_MAX_STEPS: u32 = 4;
struct RepeatFrame {
    generation: u64,
    cells: Vec<u8>,
    aux: Vec<u8>,
    population: usize,
}
impl RepeatFrame {
    fn capture(sim: &Simulation) -> Self {
        let cells = sim.state_cells();
        let population = cells.iter().filter(|&&c| c != 0).count();
        Self {
            generation: sim.generation,
            cells,
            aux: sim.aux_state(),
            population,
        }
    }
    fn shift_from(&self, prior: &Self, w: usize, h: usize, motion: bool) -> Option<(i32, i32)> {
        if self.population != prior.population || self.aux != prior.aux {
            return None;
        }
        if self.cells == prior.cells {
            return Some((0, 0));
        }
        if !motion {
            return None;
        }
        // Prefer shortest squared displacement, then signed x and y.
        const SHIFTS: [(i32, i32); 8] = [
            (-1, 0),
            (0, -1),
            (0, 1),
            (1, 0),
            (-1, -1),
            (-1, 1),
            (1, -1),
            (1, 1),
        ];
        for (dx, dy) in SHIFTS {
            if (0..h).all(|y| {
                (0..w).all(|x| {
                    let sx = (x as i32 - dx).rem_euclid(w as i32) as usize;
                    let sy = (y as i32 - dy).rem_euclid(h as i32) as usize;
                    self.cells[y * w + x] == prior.cells[sy * w + sx]
                })
            }) {
                return Some((dx, dy));
            }
        }
        None
    }
}

/// Modes exposed to the browser. Each one is covered by the parity tests.
pub const BROWSER_MODES: &[&str] = &["Conway's Game of Life", "Langton's Ant", "Wireworld"];

#[wasm_bindgen]
pub struct BrowserSimulation {
    sim: Simulation,
    repeat: Option<VecDeque<RepeatFrame>>,
    repeat_result: String,
}

#[wasm_bindgen]
impl BrowserSimulation {
    /// Build a bounded simulation for an allowed mode and pattern.
    #[wasm_bindgen(constructor)]
    pub fn new(
        mode: &str,
        width: usize,
        height: usize,
        pattern: &str,
    ) -> Result<BrowserSimulation, JsValue> {
        if !(BROWSER_MIN_SIDE..=BROWSER_MAX_SIDE).contains(&width)
            || !(BROWSER_MIN_SIDE..=BROWSER_MAX_SIDE).contains(&height)
        {
            return Err(JsValue::from_str(
                "Browser grids must be 16–128 cells per side",
            ));
        }
        if !BROWSER_MODES.contains(&mode) {
            return Err(JsValue::from_str("Mode unavailable in browser preview"));
        }
        let mut sim = Simulation::new(
            mode,
            width,
            height,
            RuleSpec::new(BoundaryMode::Wrap, &[3], &[2, 3]),
            "Empty",
        );
        sim.record_timeline = false;
        if !sim.available_patterns().contains(&pattern) {
            return Err(JsValue::from_str("Unknown pattern"));
        }
        sim.load_pattern(pattern);
        Ok(Self {
            sim,
            repeat: None,
            repeat_result: String::new(),
        })
    }

    /// The validated modes the browser can construct.
    pub fn available_modes() -> Vec<String> {
        BROWSER_MODES
            .iter()
            .map(|mode| (*mode).to_owned())
            .collect()
    }

    /// The validated patterns for the active mode.
    #[wasm_bindgen(getter)]
    pub fn available_patterns(&self) -> Vec<String> {
        self.sim
            .available_patterns()
            .iter()
            .map(|pattern| (*pattern).to_owned())
            .collect()
    }

    /// Advance up to `count` generations, bounded to `MAX_STEPS_PER_CALL`.
    pub fn step(&mut self, count: u32) {
        if count == 0 {
            return;
        }
        self.repeat_result.clear();
        let cap = if self.repeat.is_some() {
            REPEAT_MAX_STEPS
        } else {
            MAX_STEPS_PER_CALL
        };
        for _ in 0..count.min(cap) {
            self.sim.step();
            if let Some(history) = &mut self.repeat {
                let next = RepeatFrame::capture(&self.sim);
                let motion = self.sim.mode() != "Langton's Ant";
                if let Some((old, dx, dy)) = history.iter().rev().find_map(|old| {
                    next.shift_from(old, self.sim.width(), self.sim.height(), motion)
                        .map(|(dx, dy)| (old.generation, dx, dy))
                }) {
                    let period = next.generation - old;
                    self.repeat_result = format!(
                        "Period {period} · shift ({dx:+},{dy:+}) · matches generation {old}"
                    );
                }
                history.push_back(next);
                if history.len() > REPEAT_DEPTH {
                    history.pop_front();
                }
                if !self.repeat_result.is_empty() {
                    break;
                }
            }
        }
    }

    /// Clear the grid back to generation 0, keeping mode and pattern list.
    pub fn reset(&mut self) {
        self.sim.reset();
        self.set_repeat_enabled(self.repeat.is_some());
    }

    /// Replace the grid with a validated pattern for the active mode.
    pub fn load_pattern(&mut self, pattern: &str) -> Result<(), JsValue> {
        if !self.sim.available_patterns().contains(&pattern) {
            return Err(JsValue::from_str("Unknown pattern"));
        }
        self.sim.load_pattern(pattern);
        self.set_repeat_enabled(self.repeat.is_some());
        Ok(())
    }

    /// Reset the detection window on every explicit enable/disable.
    pub fn set_repeat_enabled(&mut self, enabled: bool) {
        self.repeat = enabled.then(|| VecDeque::from([RepeatFrame::capture(&self.sim)]));
        self.repeat_result.clear();
    }
    #[wasm_bindgen(getter)]
    pub fn repeat_result(&self) -> String {
        self.repeat_result.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn width(&self) -> usize {
        self.sim.width()
    }

    #[wasm_bindgen(getter)]
    pub fn height(&self) -> usize {
        self.sim.height()
    }

    #[wasm_bindgen(getter)]
    pub fn generation(&self) -> u64 {
        self.sim.generation
    }

    #[wasm_bindgen(getter)]
    pub fn mode(&self) -> String {
        self.sim.mode().to_owned()
    }

    /// Highest cell state the mode can draw (1 for Life and Ant, 3 for
    /// Wireworld), so the front end can map states to colours.
    #[wasm_bindgen(getter)]
    pub fn max_state(&self) -> u8 {
        self.sim.max_state()
    }

    /// Canonical display cells: the state the canvas draws, including the
    /// render-only Langton's Ant marker.
    pub fn cells(&self) -> Vec<u8> {
        self.sim.display_cells()
    }

    /// FNV-1a fingerprint of the canonical engine state.
    ///
    /// Mirrors [`crate::parity::fingerprint`] so a browser test can assert the
    /// exact value the native build produced, proving deterministic parity
    /// without reimplementing any automaton in JavaScript.
    pub fn fingerprint(&self) -> u64 {
        crate::parity::fingerprint(&self.sim)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::wasm_bindgen_test;

    #[wasm_bindgen_test]
    fn the_browser_repeat_detector_uses_exact_canonical_state() {
        let mut sim = BrowserSimulation::new("Conway's Game of Life", 32, 24, "Glider").unwrap();
        sim.set_repeat_enabled(true);
        sim.step(32);
        assert_eq!(sim.generation(), 4);
        assert_eq!(
            sim.repeat_result(),
            "Period 4 · shift (+1,+1) · matches generation 0"
        );
        sim.load_pattern("Blinker").unwrap();
        assert!(sim.repeat_result().is_empty());
        sim.step(4);
        assert_eq!(sim.generation(), 6);
        assert_eq!(
            sim.repeat_result(),
            "Period 2 · shift (+0,+0) · matches generation 4"
        );
        sim.reset();
        assert!(sim.repeat_result().is_empty());
        sim.step(4);
        assert_eq!(sim.generation(), 1);
        assert_eq!(
            sim.repeat_result(),
            "Period 1 · shift (+0,+0) · matches generation 0"
        );
        sim.set_repeat_enabled(false);
        sim.step(32);
        assert_eq!(sim.generation(), 33);
        let mut ant = BrowserSimulation::new("Langton's Ant", 16, 16, "Empty").unwrap();
        ant.set_repeat_enabled(true);
        ant.step(4);
        assert_eq!(ant.generation(), 4);
        assert!(ant.repeat_result().is_empty());
    }

    #[wasm_bindgen_test]
    fn the_browser_bridge_bounds_grids_and_steps() {
        assert!(
            BrowserSimulation::new("Conway's Game of Life", 15, 16, "Glider").is_err(),
            "below the 16-cell minimum"
        );
        assert!(
            BrowserSimulation::new("Conway's Game of Life", 129, 16, "Glider").is_err(),
            "above the 128-cell maximum"
        );
        assert!(BrowserSimulation::new("Conway's Game of Life", 16, 16, "Glider").is_ok());

        let mut sim =
            BrowserSimulation::new("Conway's Game of Life", 16, 16, "Glider").expect("valid");
        assert_eq!(sim.generation(), 0);
        sim.step(1000);
        assert_eq!(
            sim.generation(),
            MAX_STEPS_PER_CALL as u64,
            "a single step call is bounded"
        );
    }

    #[wasm_bindgen_test]
    fn the_browser_bridge_rejects_unknown_modes_and_patterns() {
        assert!(BrowserSimulation::new("High Life", 16, 16, "Empty").is_err());
        assert!(BrowserSimulation::new("Conway's Game of Life", 16, 16, "Nope").is_err());

        let mut sim =
            BrowserSimulation::new("Conway's Game of Life", 16, 16, "Glider").expect("valid");
        assert!(sim.load_pattern("Nope").is_err());
        assert!(sim.load_pattern("Blinker").is_ok());
        assert_eq!(sim.generation(), 0);
    }

    #[wasm_bindgen_test]
    fn the_browser_bridge_resets_and_reinstantiates_independently() {
        let mut a = BrowserSimulation::new("Wireworld", 32, 32, "Clock").expect("valid");
        a.step(8);
        let stepped = a.cells();
        a.reset();
        assert_eq!(a.generation(), 0);

        // A fresh instance is independent of the first and starts at generation 0.
        let mut b = BrowserSimulation::new("Wireworld", 32, 32, "Clock").expect("valid");
        assert_eq!(b.generation(), 0);
        b.step(8);
        assert_eq!(
            b.cells(),
            stepped,
            "identical construction steps identically"
        );
    }

    #[wasm_bindgen_test]
    fn the_browser_bridge_exposes_only_validated_modes_and_patterns() {
        let modes = BrowserSimulation::available_modes();
        assert_eq!(
            modes,
            vec![
                "Conway's Game of Life".to_owned(),
                "Langton's Ant".to_owned(),
                "Wireworld".to_owned()
            ]
        );

        let conway = BrowserSimulation::new("Conway's Game of Life", 16, 16, "Glider").expect("ok");
        assert!(conway.available_patterns().contains(&"Glider".to_owned()));
        assert!(!conway.available_patterns().contains(&"Clock".to_owned()));
    }
}
