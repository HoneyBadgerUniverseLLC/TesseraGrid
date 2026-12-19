//! Independent finite multistate one-step transitions, separate from Golly evidence.
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Deserialize;
use std::collections::HashSet;
use tessera_grid::{
    core::BoundaryMode,
    sim::{RuleSpec, Simulation},
};

#[derive(Deserialize)]
struct Vectors {
    schema: u8,
    oracle: String,
    exhaustive: Vec<Group>,
}

#[derive(Deserialize)]
struct Group {
    width: usize,
    height: usize,
    rule: String,
    mode: String,
    states: u8,
    boundary: String,
    initial_states: usize,
    outputs: String,
}

#[test]
fn exhaustive_multistate_phase2() {
    let vectors: Vectors = serde_json::from_str(include_str!(
        "fixtures/finite-multistate-phase2-vectors.json"
    ))
    .expect("valid independent finite vectors");
    assert_eq!(vectors.schema, 1);
    assert_eq!(
        vectors.oracle,
        "literal finite multistate Moore reference v1"
    );
    let mut matrix = HashSet::new();
    let mut transitions = 0;
    let mut compared = 0;
    for g in &vectors.exhaustive {
        assert!((1..=2).contains(&g.width) && (1..=2).contains(&g.height));
        let (mode, states, engine_rule) = match g.rule.as_str() {
            "B2/S/C3" => ("Brian's Brain", 3, "Brian'sBrain"),
            "B3/S23/C8" => ("Generations", 8, "B3/S23/C8"),
            _ => panic!("unexpected rule {}", g.rule),
        };
        assert_eq!(g.mode, mode);
        assert_eq!(g.states, states);
        let edge = match g.boundary.as_str() {
            "wrap" => BoundaryMode::Wrap,
            "fixed" => BoundaryMode::Fixed,
            "reflect" => BoundaryMode::Reflect,
            _ => panic!("unexpected boundary {}", g.boundary),
        };
        assert!(matrix.insert((g.width, g.height, g.rule.as_str(), g.boundary.as_str())));
        let len = g.width * g.height;
        let radix = usize::from(states);
        assert_eq!(g.initial_states, radix.pow(len as u32));
        let outputs = STANDARD.decode(&g.outputs).expect("base64 output");
        assert_eq!(outputs.len(), g.initial_states * len);
        assert!(outputs.iter().all(|&v| v < states));

        for (index, expected) in outputs.chunks_exact(len).enumerate() {
            let input: Vec<u8> = (0..len)
                .map(|i| ((index / radix.pow(i as u32)) % radix) as u8)
                .collect();
            let mut sim = Simulation::new(
                mode,
                g.width,
                g.height,
                RuleSpec::new(edge, &[3], &[2, 3]),
                "Empty",
            );
            assert_eq!(sim.mode(), mode);
            assert_eq!(sim.rule_string(), engine_rule);
            assert_eq!(sim.max_state(), states - 1);
            assert_eq!((sim.width(), sim.height()), (g.width, g.height));
            assert_eq!(sim.boundary(), edge);
            sim.set_cells(&input);
            assert_eq!(sim.grid().cells(), input);
            assert_eq!(sim.generation, 0);
            sim.step();
            assert_eq!(sim.generation, 1);
            let actual = sim.grid().cells();
            assert_eq!(actual.len(), expected.len());
            if let Some(i) = actual.iter().zip(expected).position(|(a, b)| a != b) {
                panic!(
                    "{} {}x{} {} input {index} {:?}, g1 cell ({}, {}): engine={}, oracle={}",
                    g.rule,
                    g.width,
                    g.height,
                    g.boundary,
                    input,
                    i % g.width,
                    i / g.width,
                    actual[i],
                    expected[i]
                );
            }
            assert_eq!(
                sim.population(),
                expected.iter().filter(|&&v| v != 0).count() as u64
            );
            transitions += 1;
            compared += len;
        }
    }
    assert_eq!(matrix.len(), 24);
    assert_eq!(transitions, 13_002);
    assert_eq!(compared, 51_033);
    println!("Exhaustive multistate: {transitions} transitions; {compared} next-cell states");
}
