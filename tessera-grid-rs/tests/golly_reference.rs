//! Exact Golly 3.3 and independently generated finite Moore reference vectors.
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Deserialize;
use std::collections::HashSet;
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

fn compare(
    case: &Case,
    engine: &str,
    oracle: &str,
    generation: usize,
    actual: &[u8],
    expected: &[u8],
) {
    assert_eq!(
        actual.len(),
        expected.len(),
        "{} {engine} g{generation}: grid length",
        case.name
    );
    if let Some(i) = actual.iter().zip(expected).position(|(a, b)| a != b) {
        panic!(
            "{} {engine} generation {generation}, cell ({}, {}): TesseraGrid={}, {oracle}={}",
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

fn boundary(name: &str) -> BoundaryMode {
    match name {
        "wrap" => BoundaryMode::Wrap,
        "fixed" => BoundaryMode::Fixed,
        "reflect" => BoundaryMode::Reflect,
        _ => panic!("unexpected boundary {name}"),
    }
}

fn validate_cases(cases: &[Case]) {
    let mut names = HashSet::new();
    assert!(!cases.is_empty());
    for case in cases {
        assert!(names.insert(&case.name), "duplicate case {}", case.name);
        assert!(case.width > 0 && case.height > 0);
        assert!(!case.modes.is_empty());
        assert_eq!(case.frames.len(), case.steps + 1);
        let max_state = case
            .rule
            .split("/C")
            .nth(1)
            .map_or(1, |n| n.parse::<u8>().unwrap() - 1);
        for frame in &case.frames {
            let raw = decode(frame);
            assert_eq!(
                raw.len(),
                case.width * case.height,
                "{}: frame length",
                case.name
            );
            assert!(
                raw.iter().all(|&v| v <= max_state),
                "{}: invalid state",
                case.name
            );
        }
    }
}

fn simulation_matches(cases: &[Case], oracle: &str) -> usize {
    validate_cases(cases);
    let mut compared = 0usize;
    for case in cases {
        let boundary = boundary(&case.boundary);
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
            assert_eq!((sim.width(), sim.height()), (case.width, case.height));
            assert_eq!(sim.boundary(), boundary);
            if mode == "Custom Rules" {
                assert_eq!(sim.rule_string(), case.rule);
            }
            sim.set_cells(&initial);
            for (generation, frame) in case.frames.iter().enumerate() {
                assert_eq!(sim.generation, generation as u64);
                let expected = decode(frame);
                compare(
                    case,
                    mode,
                    oracle,
                    generation,
                    sim.grid().cells(),
                    &expected,
                );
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
    println!("Simulation ({oracle}): {compared} independently checked cell states");
    compared
}

fn explorer_matches(cases: &[Case], oracle: &str) -> usize {
    validate_cases(cases);
    let mut compared = 0usize;
    for case in cases.iter().filter(|c| {
        c.boundary == "wrap"
            && c.width == tessera_grid::explorer::N
            && c.height == tessera_grid::explorer::N
    }) {
        let mut lab = Lab::default();
        lab.import(&case.initial_rle)
            .unwrap_or_else(|e| panic!("{} import: {e}", case.name));
        assert_eq!(lab.rule.notation, case.rule);
        assert_eq!(lab.rule.mode, 0);
        for (generation, frame) in case.frames.iter().enumerate() {
            assert_eq!(lab.generation(), generation as u64);
            let expected = decode(frame);
            compare(
                case,
                "Rule Explorer",
                oracle,
                generation,
                lab.cells(),
                &expected,
            );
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
    println!("Rule Explorer ({oracle}): {compared} independently checked cell states");
    compared
}

#[test]
fn simulation_matches_golly_every_cell_every_generation() {
    assert_eq!(
        simulation_matches(&vectors().cases, "Golly Phase 1"),
        562_176
    );
}

#[test]
fn rule_explorer_matches_golly_every_cell_every_generation() {
    assert_eq!(explorer_matches(&vectors().cases, "Golly Phase 1"), 274_176);
}

#[test]
fn phase2_rectangular_golly() {
    let fixtures: Vectors =
        serde_json::from_str(include_str!("fixtures/golly-phase2-vectors.json")).unwrap();
    assert_eq!(fixtures.schema, 1);
    assert!(fixtures.oracle.contains("bgolly 3.3"));
    assert_eq!(fixtures.cases.len(), 10);
    assert!(fixtures.cases.iter().all(|c| c.width != c.height));
    assert!(fixtures.cases.iter().any(|c| c.width * c.height >= 50_000));
    assert_eq!(
        simulation_matches(&fixtures.cases, "Golly Phase 2"),
        456_688
    );
}

#[derive(Deserialize)]
struct FiniteVectors {
    schema: u8,
    oracle: String,
    cases: Vec<Case>,
    exhaustive: Vec<Exhaustive>,
}

#[derive(Deserialize)]
struct Exhaustive {
    width: usize,
    height: usize,
    rule: String,
    boundary: String,
    initial_states: usize,
    outputs: String,
}

fn finite_vectors() -> FiniteVectors {
    let fixture: FiniteVectors =
        serde_json::from_str(include_str!("fixtures/finite-phase2-vectors.json")).unwrap();
    assert_eq!(fixture.schema, 1);
    assert_eq!(fixture.oracle, "literal finite Moore reference v1");
    assert_eq!(fixture.cases.len(), 42);
    fixture
}

#[test]
fn phase2_b0_literal_trajectories() {
    let fixtures = finite_vectors();
    assert_eq!(
        simulation_matches(&fixtures.cases, &fixtures.oracle),
        139_644
    );
    assert_eq!(explorer_matches(&fixtures.cases, &fixtures.oracle), 124_416);
}

#[test]
fn phase2_exhaustive_small_grid_transitions() {
    let fixtures = finite_vectors();
    let rules = [
        "B3/S23", "B36/S23", "B2/S", "B0/S", "B0/S8", "B03/S23", "B/S0",
    ];
    let boundaries = ["wrap", "fixed", "reflect"];
    let mut matrix = HashSet::new();
    let mut transitions = 0;
    let mut compared = 0;
    for group in &fixtures.exhaustive {
        assert!((1..=3).contains(&group.width) && (1..=3).contains(&group.height));
        assert!(rules.contains(&group.rule.as_str()));
        assert!(boundaries.contains(&group.boundary.as_str()));
        assert!(matrix.insert((
            group.width,
            group.height,
            group.rule.as_str(),
            group.boundary.as_str()
        )));
        let len = group.width * group.height;
        assert_eq!(group.initial_states, 1 << len);
        let outputs = decode(&group.outputs);
        assert_eq!(outputs.len(), group.initial_states * len);
        assert!(outputs.iter().all(|&v| v <= 1));
        let (birth, survival) = LifeLike::try_parse_bs(&group.rule).unwrap();
        let edge = boundary(&group.boundary);
        let modes: &[&str] = match group.rule.as_str() {
            "B3/S23" => &["Custom Rules", "Conway's Game of Life"],
            "B36/S23" => &["Custom Rules", "High Life"],
            _ => &["Custom Rules"],
        };
        for mode in modes {
            for (mask, expected) in outputs.chunks_exact(len).enumerate() {
                let input: Vec<u8> = (0..len).map(|i| ((mask >> i) & 1) as u8).collect();
                let mut sim = Simulation::new(
                    mode,
                    group.width,
                    group.height,
                    RuleSpec::new(edge, &birth, &survival),
                    "Empty",
                );
                assert_eq!(sim.mode(), *mode);
                assert_eq!((sim.width(), sim.height()), (group.width, group.height));
                assert_eq!(sim.boundary(), edge);
                if *mode == "Custom Rules" {
                    assert_eq!(sim.rule_string(), group.rule);
                }
                sim.set_cells(&input);
                assert_eq!(sim.generation, 0);
                assert_eq!(sim.grid().cells(), input);
                sim.step();
                assert_eq!(sim.generation, 1);
                if let Some(i) = sim
                    .grid()
                    .cells()
                    .iter()
                    .zip(expected)
                    .position(|(a, b)| a != b)
                {
                    panic!("{} {}x{} {} {mode} mask={mask:#x} g1 cell ({}, {}): TesseraGrid={}, literal={}",
                        group.rule, group.width, group.height, group.boundary,
                        i % group.width, i / group.width, sim.grid().cells()[i], expected[i]);
                }
                assert_eq!(
                    sim.population(),
                    expected.iter().filter(|&&v| v != 0).count() as u64
                );
                transitions += 1;
                compared += len;
            }
        }
    }
    assert_eq!(matrix.len(), 9 * rules.len() * boundaries.len());
    // All groups present exactly once; counts do not include initial-state checks.
    assert_eq!(transitions, 18_414);
    assert_eq!(compared, 148_662);
    println!("Exhaustive finite reference: {transitions} engine transitions; {compared} next-cell states");
}
