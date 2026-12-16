//! Exact, independent reference vectors from Debian bgolly 3.3.
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Deserialize;
use tessera_grid::{
    automata::LifeLike,
    core::BoundaryMode,
    explorer::Lab,
    sim::{RuleSpec, Simulation},
};

#[derive(Deserialize)]
struct Vectors {
    schema: u8,
    oracle: String,
    cases: Vec<Case>,
}
#[derive(Deserialize)]
struct Case {
    name: String,
    rule: String,
    boundary: String,
    width: usize,
    height: usize,
    modes: Vec<String>,
    steps: usize,
    initial_rle: String,
    frames: Vec<String>,
}

fn decode(frame: &str) -> Vec<u8> {
    STANDARD.decode(frame).expect("valid oracle frame")
}

fn compare(case: &Case, engine: &str, generation: usize, actual: &[u8], expected: &[u8]) {
    assert_eq!(
        actual.len(),
        expected.len(),
        "{} {engine} g{generation}: grid length",
        case.name
    );
    if let Some(i) = actual.iter().zip(expected).position(|(a, b)| a != b) {
        panic!(
            "{} {engine} generation {generation}, cell ({}, {}): TesseraGrid={}, Golly={}",
            case.name,
            i % case.width,
            i / case.width,
            actual[i],
            expected[i]
        );
    }
}

fn vectors() -> Vectors {
    let fixtures: Vectors = serde_json::from_str(include_str!("fixtures/golly-vectors.json"))
        .expect("valid Golly vectors");
    assert_eq!(fixtures.schema, 1);
    assert!(fixtures.oracle.contains("bgolly 3.3"));
    assert_eq!(fixtures.cases.len(), 10);
    fixtures
}

#[test]
fn simulation_matches_golly_every_cell_every_generation() {
    let fixtures = vectors();
    let mut compared = 0usize;
    for case in fixtures.cases {
        let boundary = match case.boundary.as_str() {
            "wrap" => BoundaryMode::Wrap,
            "fixed" => BoundaryMode::Fixed,
            _ => panic!("unexpected boundary"),
        };
        assert_eq!(case.frames.len(), case.steps + 1);
        let (birth, survival) = if case.rule.contains("/C") {
            (vec![3], vec![2, 3])
        } else {
            LifeLike::try_parse_bs(&case.rule).unwrap()
        };
        let initial = decode(&case.frames[0]);
        for mode in &case.modes {
            let mut sim = Simulation::new(
                mode,
                case.width,
                case.height,
                RuleSpec::new(boundary, &birth, &survival),
                "Empty",
            );
            assert_eq!(
                sim.mode(),
                mode,
                "{}: requested engine did not resolve",
                case.name
            );
            sim.set_cells(&initial);
            for (generation, frame) in case.frames.iter().enumerate() {
                assert_eq!(sim.generation, generation as u64);
                let expected = decode(frame);
                compare(&case, mode, generation, sim.grid().cells(), &expected);
                assert_eq!(
                    sim.population(),
                    expected.iter().filter(|&&v| v != 0).count() as u64
                );
                compared += expected.len();
                if generation < case.steps {
                    sim.step();
                }
            }
        }
    }
    println!("Simulation: {compared} independently checked cell states");
}

#[test]
fn rule_explorer_matches_golly_every_cell_every_generation() {
    let fixtures = vectors();
    let mut compared = 0usize;
    for case in fixtures.cases.iter().filter(|c| c.boundary == "wrap") {
        let mut lab = Lab::default();
        lab.import(&case.initial_rle)
            .unwrap_or_else(|e| panic!("{} import: {e}", case.name));
        for (generation, frame) in case.frames.iter().enumerate() {
            assert_eq!(lab.generation(), generation as u64);
            let expected = decode(frame);
            compare(case, "Rule Explorer", generation, lab.cells(), &expected);
            assert_eq!(
                lab.population(),
                expected.iter().filter(|&&v| v != 0).count()
            );
            compared += expected.len();
            if generation < case.steps {
                lab.advance(0);
            }
        }
    }
    println!("Rule Explorer: {compared} independently checked cell states");
}
