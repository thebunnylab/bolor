//! The model held to five facts.

use super::*;

fn grown(cities: &[(f64, f64)], appetite: f64, steps: usize) -> Mold {
    let mut mold = Mold::new(400.0, 300.0, 20.0, 7);
    mold.appetite = appetite;
    for &(x, y) in cities {
        let node = mold.nearest(x, y).unwrap();
        mold.cities.push(node);
    }
    for _ in 0..steps {
        mold.step(0.1);
    }
    mold
}

#[test]
fn the_fluid_is_conserved() {
    let mut mold = grown(&[(40.0, 150.0), (360.0, 150.0), (200.0, 40.0)], 1.0, 0);
    let source = mold.cities[0];
    let takers = mold.cities.clone();
    assert!(mold.solve(source, &takers));
    for node in 0..mold.nodes.len() {
        let out: f64 = mold.links[node]
            .iter()
            .map(|&(tube, _)| {
                let tube = mold.tubes[tube];
                if tube.a == node {
                    mold.flux(&tube)
                } else {
                    -mold.flux(&tube)
                }
            })
            .sum();
        let expected = if node == source {
            2.0
        } else if mold.cities.contains(&node) {
            -1.0
        } else {
            0.0
        };
        assert!(
            (out - expected).abs() < 1e-3,
            "node {node}: {out} for {expected}"
        );
    }
}

#[test]
fn two_cities_end_with_one_road_between_them() {
    let mold = grown(&[(40.0, 150.0), (360.0, 150.0)], 1.0, 600);
    let measure = mold.measure();
    let detour = measure.detour.expect("the cities are joined");
    assert!(
        detour < 1.2,
        "the road is close to the straight line: {detour}"
    );
    assert!(
        measure.cost < 1.25,
        "and nothing else is left: {}",
        measure.cost
    );
    assert!(
        measure.spare < 0.2,
        "one road has no second way: {}",
        measure.spare
    );
}

#[test]
fn a_hungry_mold_keeps_second_routes() {
    let cities = [(60.0, 240.0), (340.0, 240.0), (200.0, 50.0), (200.0, 180.0)];
    let lean = grown(&cities, 0.3, 900).measure();
    let hungry = grown(&cities, 4.0, 900).measure();
    assert!(
        lean.detour.is_some() && hungry.detour.is_some(),
        "both join the cities"
    );
    assert!(
        hungry.spare > lean.spare,
        "more appetite, more ways around: {} against {}",
        hungry.spare,
        lean.spare
    );
    assert!(
        hungry.length > lean.length,
        "and more network: {} against {}",
        hungry.length,
        lean.length
    );
}

#[test]
fn a_barrier_sends_the_road_around() {
    let mut mold = grown(&[(40.0, 150.0), (360.0, 150.0)], 1.0, 0);
    for y in (60..=300).step_by(10) {
        mold.paint(200.0, y as f64, 14.0, true);
    }
    mold.spread(0.5);
    for _ in 0..800 {
        mold.step(0.1);
    }
    let measure = mold.measure();
    let detour = measure.detour.expect("the road goes around the wall");
    assert!(detour > 1.15, "around is longer than through: {detour}");
    assert!(
        mold.tubes
            .iter()
            .filter(|tube| tube.d >= SHOWN)
            .all(|tube| !mold.nodes[tube.a].blocked && !mold.nodes[tube.b].blocked)
    );
}

#[test]
fn alone_the_mold_withers() {
    let mold = grown(&[(200.0, 150.0)], 1.0, 400);
    assert!(mold.tubes.iter().all(|tube| tube.d == 0.0));
    assert_eq!(mold.measure().length, 0.0);
}
