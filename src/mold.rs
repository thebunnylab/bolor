//! The mold: a network that designs itself.
//!
//! This is the model of Tero et al., "Rules for Biologically Inspired
//! Adaptive Network Design", Science 327 (2010) — the mathematics they
//! took from the slime mold *Physarum polycephalum* after it grew, on a
//! map with oat flakes for cities, a network like the Tokyo rail system.
//!
//! The field is a fine mesh of tubes. Each tube has a conductivity `D`
//! and a length `L`. A city pumps fluid in and another takes it out. The
//! pressures follow from the conservation of the fluid at every node
//! (Kirchhoff), which gives the flux in each tube:
//!
//! ```text
//! Q = D · (p_a − p_b) / L
//! ```
//!
//! Then each tube adapts — a tube that carries flux grows, a tube that
//! carries none decays:
//!
//! ```text
//! dD/dt = f(|Q|) − D,    f(Q) = Q^γ / (1 + Q^γ)
//! ```
//!
//! The paper drives one pair of cities chosen by chance on each step.
//! Here every city trades with one partner chosen by chance on each
//! step, and a tube grows by the sum of what the pairs carried through
//! it. The law of each pair is the paper's; the sum makes a road that
//! many pairs share one wide tube — a trunk — and keeps the width of a
//! city's own road the same in a field of five cities and of fifty.
//!
//! That is all. No tube knows where the cities are and nothing plans the
//! network. The appetite — how much fluid a city takes — sets the
//! character: a hungry mold keeps second routes open (a robust network),
//! a starved one keeps only a tree (a cheap network).
//!
//! Lengths are in mesh spacings, so the numbers of the model are of
//! order one whatever the size of the field.

/// The exponent of the growth law. Above one, a wide tube takes flux
/// from a narrow one beside it: the mold chooses. Tero et al. use 1.8.
pub const GAMMA: f64 = 1.8;

/// A tube thinner than this is dead: it leaves the equations.
pub const DEAD: f64 = 1e-3;

/// A tube at least this wide is part of the network the page shows and
/// measures.
pub const SHOWN: f64 = 0.03;

#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub x: f64,
    pub y: f64,
    /// A barrier: a mountain, a lake. No tube passes here.
    pub blocked: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Tube {
    pub a: usize,
    pub b: usize,
    /// In mesh spacings.
    pub length: f64,
    pub d: f64,
}

/// What the network costs and what it gives, against the two plain
/// answers: the shortest tree that joins the cities, and straight lines.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Measure {
    /// The length of the network over the length of the minimum spanning
    /// tree of the cities.
    pub cost: f64,
    /// The mean, over the pairs of cities, of the way through the
    /// network over the straight line. `None` while a city is cut off.
    pub detour: Option<f64>,
    /// The share of the network's length that has another way around:
    /// the tubes that can be cut and leave the network in one piece.
    pub spare: f64,
    /// The network's length, in mesh spacings.
    pub length: f64,
}

pub struct Mold {
    pub nodes: Vec<Node>,
    pub tubes: Vec<Tube>,
    /// For each node, its tubes and the node at the other end.
    links: Vec<Vec<(usize, usize)>>,
    /// The nodes that are cities.
    pub cities: Vec<usize>,
    /// The fluid a city sends to its partner on a step.
    pub appetite: f64,
    /// The distance between neighbours of the mesh, in the field's own
    /// units.
    pub spacing: f64,
    /// The largest change of a tube on the last step: zero at rest.
    pub motion: f64,
    seed: u64,
    pressure: Vec<f64>,
}

impl Mold {
    /// A mesh of triangles over a field `width × height`, its nodes a
    /// little out of place so that no direction is favoured.
    pub fn new(width: f64, height: f64, spacing: f64, seed: u64) -> Mold {
        let row_height = spacing * 0.866;
        let columns = (width / spacing).floor() as usize;
        let rows = (height / row_height).floor() as usize;
        let mut mold = Mold {
            nodes: Vec::with_capacity(columns * rows),
            tubes: Vec::new(),
            links: Vec::new(),
            cities: Vec::new(),
            appetite: 1.0,
            spacing,
            motion: 1.0,
            seed: seed.max(1),
            pressure: Vec::new(),
        };
        let margin_x = (width - (columns as f64 - 0.5) * spacing) * 0.5;
        let margin_y = (height - (rows as f64 - 1.0) * row_height) * 0.5;
        for row in 0..rows {
            for column in 0..columns {
                let shift = if row % 2 == 1 { 0.5 } else { 0.0 };
                let x = margin_x + (column as f64 + shift) * spacing + (mold.random() - 0.5) * spacing * 0.4;
                let y = margin_y + row as f64 * row_height + (mold.random() - 0.5) * spacing * 0.4;
                mold.nodes.push(Node { x, y, blocked: false });
            }
        }
        let at = |row: usize, column: usize| row * columns + column;
        for row in 0..rows {
            for column in 0..columns {
                if column + 1 < columns {
                    mold.join(at(row, column), at(row, column + 1));
                }
                if row + 1 < rows {
                    mold.join(at(row, column), at(row + 1, column));
                    let other = if row % 2 == 1 { column + 1 } else { column.wrapping_sub(1) };
                    if other < columns {
                        mold.join(at(row, column), at(row + 1, other));
                    }
                }
            }
        }
        mold.links = vec![Vec::new(); mold.nodes.len()];
        for (index, tube) in mold.tubes.iter().enumerate() {
            mold.links[tube.a].push((index, tube.b));
            mold.links[tube.b].push((index, tube.a));
        }
        mold.pressure = vec![0.0; mold.nodes.len()];
        mold
    }

    fn join(&mut self, a: usize, b: usize) {
        let (dx, dy) = (self.nodes[a].x - self.nodes[b].x, self.nodes[a].y - self.nodes[b].y);
        self.tubes.push(Tube { a, b, length: (dx * dx + dy * dy).sqrt() / self.spacing, d: 0.5 });
    }

    /// A number in `[0, 1)`: xorshift, so a seed gives the same mold on
    /// every machine.
    fn random(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 11) as f64 / (1u64 << 53) as f64
    }

    fn open(&self, tube: &Tube) -> bool {
        tube.d > 0.0 && !self.nodes[tube.a].blocked && !self.nodes[tube.b].blocked
    }

    /// The node nearest to a point that is not a barrier.
    pub fn nearest(&self, x: f64, y: f64) -> Option<usize> {
        let distance = |node: &Node| (node.x - x).powi(2) + (node.y - y).powi(2);
        (0..self.nodes.len())
            .filter(|index| !self.nodes[*index].blocked)
            .min_by(|a, b| distance(&self.nodes[*a]).total_cmp(&distance(&self.nodes[*b])))
    }

    /// The mold spreads over the field again: every tube that is not
    /// under a barrier is at least `level` wide. This is what follows a
    /// new city or a new barrier — the network that was there stays,
    /// and the mold explores around it.
    pub fn spread(&mut self, level: f64) {
        for index in 0..self.tubes.len() {
            let tube = self.tubes[index];
            let free = !self.nodes[tube.a].blocked && !self.nodes[tube.b].blocked;
            self.tubes[index].d = if free { tube.d.max(level) } else { 0.0 };
        }
        self.motion = 1.0;
    }

    /// The mold starts again: it forgets its network and covers the
    /// field evenly, as on the first day. This is what follows a new set
    /// of cities or a new appetite — the same field, grown from nothing.
    pub fn regrow(&mut self) {
        for index in 0..self.tubes.len() {
            let tube = self.tubes[index];
            let free = !self.nodes[tube.a].blocked && !self.nodes[tube.b].blocked;
            self.tubes[index].d = if free { 0.5 } else { 0.0 };
        }
        self.motion = 1.0;
    }

    /// Makes the nodes within `radius` of a point barriers, or frees
    /// them. A city under a new barrier is gone.
    pub fn paint(&mut self, x: f64, y: f64, radius: f64, blocked: bool) -> bool {
        let mut changed = false;
        for node in &mut self.nodes {
            if (node.x - x).powi(2) + (node.y - y).powi(2) <= radius * radius && node.blocked != blocked {
                node.blocked = blocked;
                changed = true;
            }
        }
        if changed {
            let nodes = &self.nodes;
            self.cities.retain(|city| !nodes[*city].blocked);
        }
        changed
    }

    /// The nodes a walk from `start` reaches through open tubes.
    fn reach(&self, start: usize) -> Vec<bool> {
        let mut seen = vec![false; self.nodes.len()];
        let mut stack = vec![start];
        seen[start] = true;
        while let Some(node) = stack.pop() {
            for &(tube, other) in &self.links[node] {
                if !seen[other] && self.open(&self.tubes[tube]) {
                    seen[other] = true;
                    stack.push(other);
                }
            }
        }
        seen
    }

    /// Solves the pressures for one city pumping in and, of `takers`,
    /// the ones it reaches taking out — each its appetite — by conjugate
    /// gradients on the network's Laplacian with one node held at zero.
    /// `false` when the source reaches none of them.
    fn solve(&mut self, source: usize, takers: &[usize]) -> bool {
        let count = self.nodes.len();
        let reached = self.reach(source);
        let sinks: Vec<usize> = takers.iter().copied().filter(|city| *city != source && reached[*city]).collect();
        let Some(&ground) = sinks.first() else { return false };

        let mut weight = vec![0.0; self.tubes.len()];
        let mut diagonal = vec![0.0; count];
        for (index, tube) in self.tubes.iter().enumerate() {
            if self.open(tube) && reached[tube.a] {
                weight[index] = tube.d / tube.length;
                diagonal[tube.a] += weight[index];
                diagonal[tube.b] += weight[index];
            }
        }
        let mut rhs = vec![0.0; count];
        rhs[source] = self.appetite * sinks.len() as f64;
        for sink in &sinks {
            rhs[*sink] = -self.appetite;
        }
        rhs[ground] = 0.0;

        let tubes = &self.tubes;
        let apply = |x: &[f64], out: &mut [f64]| {
            for (value, (own, diagonal)) in out.iter_mut().zip(x.iter().zip(&diagonal)) {
                *value = own * diagonal;
            }
            for (tube, weight) in tubes.iter().zip(&weight) {
                if *weight > 0.0 {
                    out[tube.a] -= weight * x[tube.b];
                    out[tube.b] -= weight * x[tube.a];
                }
            }
            out[ground] = 0.0;
        };

        let x = &mut self.pressure;
        x.iter_mut().for_each(|value| *value = 0.0);
        let mut residual = rhs.clone();
        let precondition = |r: &[f64], z: &mut [f64]| {
            for (index, value) in z.iter_mut().enumerate() {
                *value = if diagonal[index] > 0.0 && index != ground { r[index] / diagonal[index] } else { 0.0 };
            }
        };
        let mut z = vec![0.0; count];
        precondition(&residual, &mut z);
        let mut direction = z.clone();
        let mut applied = vec![0.0; count];
        let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
        let mut rz = dot(&residual, &z);
        let target = dot(&rhs, &rhs) * 1e-10;
        for _ in 0..400 {
            if dot(&residual, &residual) <= target || rz.abs() < 1e-300 {
                break;
            }
            apply(&direction, &mut applied);
            let along = dot(&direction, &applied);
            if along.abs() < 1e-300 {
                break;
            }
            let step = rz / along;
            for index in 0..count {
                x[index] += step * direction[index];
                residual[index] -= step * applied[index];
            }
            residual[ground] = 0.0;
            precondition(&residual, &mut z);
            let next = dot(&residual, &z);
            let turn = next / rz;
            rz = next;
            for index in 0..count {
                direction[index] = z[index] + turn * direction[index];
            }
        }
        true
    }

    /// The flux in a tube for the pressures of the last solve.
    fn flux(&self, tube: &Tube) -> f64 {
        if self.open(tube) { tube.d * (self.pressure[tube.a] - self.pressure[tube.b]) / tube.length } else { 0.0 }
    }

    /// One step of the mold's life: every city trades with a partner,
    /// and every tube grows or decays by what it carried.
    pub fn step(&mut self, dt: f64) {
        if self.cities.len() < 2 {
            // with nothing to carry, the mold only withers
            let mut motion: f64 = 0.0;
            for tube in &mut self.tubes {
                let before = tube.d;
                tube.d -= dt * tube.d;
                if tube.d < DEAD {
                    tube.d = 0.0;
                }
                motion = motion.max((tube.d - before).abs());
            }
            self.motion = motion;
            return;
        }
        // every city trades with one partner: the cities in a chance
        // order, two by two, and the odd one with any other
        let mut order = self.cities.clone();
        for last in (1..order.len()).rev() {
            let other = (self.random() * (last + 1) as f64) as usize % (last + 1);
            order.swap(last, other);
        }
        if order.len() % 2 == 1 {
            let other = (self.random() * (order.len() - 1) as f64) as usize % (order.len() - 1);
            order.push(order[other]);
        }
        let mut gain = vec![0.0; self.tubes.len()];
        for pair in order.chunks(2) {
            if !self.solve(pair[0], &pair[1..]) {
                continue;
            }
            for (index, tube) in self.tubes.iter().enumerate() {
                if tube.d > 0.0 {
                    let carried = self.flux(tube).abs().powf(GAMMA);
                    gain[index] += carried / (1.0 + carried);
                }
            }
        }
        let mut motion: f64 = 0.0;
        for (tube, gain) in self.tubes.iter_mut().zip(&gain) {
            if tube.d <= 0.0 {
                continue;
            }
            let mut d = tube.d + dt * (gain - tube.d);
            if d < DEAD {
                d = 0.0;
            }
            motion = motion.max((d - tube.d).abs());
            tube.d = d;
        }
        self.motion = motion;
    }

    /// The length of the shortest tree that joins the cities with
    /// straight lines, in mesh spacings (Prim).
    pub fn spanning_tree(&self) -> f64 {
        let cities = &self.cities;
        if cities.len() < 2 {
            return 0.0;
        }
        let apart = |a: usize, b: usize| {
            let (a, b) = (self.nodes[cities[a]], self.nodes[cities[b]]);
            ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt() / self.spacing
        };
        let mut joined = vec![false; cities.len()];
        let mut near: Vec<f64> = (0..cities.len()).map(|city| apart(0, city)).collect();
        joined[0] = true;
        let mut total = 0.0;
        for _ in 1..cities.len() {
            let Some(next) = (0..cities.len()).filter(|city| !joined[*city]).min_by(|a, b| near[*a].total_cmp(&near[*b])) else { break };
            total += near[next];
            joined[next] = true;
            for city in 0..cities.len() {
                if !joined[city] {
                    near[city] = near[city].min(apart(next, city));
                }
            }
        }
        total
    }

    fn shown(&self, tube: &Tube) -> bool {
        tube.d >= SHOWN && self.open(tube)
    }

    /// The way from one node to every other through the shown network,
    /// in mesh spacings (Dijkstra).
    fn ways(&self, start: usize) -> Vec<f64> {
        let mut way = vec![f64::INFINITY; self.nodes.len()];
        let mut heap = std::collections::BinaryHeap::new();
        way[start] = 0.0;
        heap.push((std::cmp::Reverse(0u64), start));
        while let Some((std::cmp::Reverse(key), node)) = heap.pop() {
            if key as f64 / 1e6 > way[node] + 1e-6 {
                continue;
            }
            for &(tube, other) in &self.links[node] {
                let tube = &self.tubes[tube];
                if self.shown(tube) && way[node] + tube.length < way[other] {
                    way[other] = way[node] + tube.length;
                    heap.push((std::cmp::Reverse((way[other] * 1e6) as u64), other));
                }
            }
        }
        way
    }

    /// The tubes of the shown network whose cut splits it (Tarjan).
    fn bridges(&self) -> Vec<bool> {
        let count = self.nodes.len();
        let mut bridge = vec![false; self.tubes.len()];
        let mut order = vec![usize::MAX; count];
        let mut low = vec![0usize; count];
        let mut clock = 0;
        for root in 0..count {
            if order[root] != usize::MAX {
                continue;
            }
            // (node, the tube it was entered by, the next link to try)
            let mut stack = vec![(root, usize::MAX, 0usize)];
            order[root] = clock;
            low[root] = clock;
            clock += 1;
            while let Some(&mut (node, entered, ref mut next)) = stack.last_mut() {
                if let Some(&(tube, other)) = self.links[node].get(*next) {
                    *next += 1;
                    if tube == entered || !self.shown(&self.tubes[tube]) {
                        continue;
                    }
                    if order[other] == usize::MAX {
                        order[other] = clock;
                        low[other] = clock;
                        clock += 1;
                        stack.push((other, tube, 0));
                    } else {
                        low[node] = low[node].min(order[other]);
                    }
                } else {
                    stack.pop();
                    if let Some(&(parent, _, _)) = stack.last() {
                        low[parent] = low[parent].min(low[node]);
                        if low[node] > order[parent] {
                            bridge[entered] = true;
                        }
                    }
                }
            }
        }
        bridge
    }

    /// Measures the network as it is now.
    pub fn measure(&self) -> Measure {
        let length: f64 = self.tubes.iter().filter(|tube| self.shown(tube)).map(|tube| tube.length).sum();
        let tree = self.spanning_tree();
        let bridge = self.bridges();
        let spare: f64 = self.tubes.iter().enumerate().filter(|(index, tube)| self.shown(tube) && !bridge[*index]).map(|(_, tube)| tube.length).sum();

        let mut ratios = 0.0;
        let mut pairs = 0usize;
        let mut whole = self.cities.len() >= 2;
        for (index, &from) in self.cities.iter().enumerate() {
            let way = self.ways(from);
            for &to in &self.cities[index + 1..] {
                let (a, b) = (self.nodes[from], self.nodes[to]);
                let straight = ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt() / self.spacing;
                if way[to].is_finite() && straight > 0.0 {
                    ratios += way[to] / straight;
                    pairs += 1;
                } else {
                    whole = false;
                }
            }
        }
        Measure {
            cost: if tree > 0.0 { length / tree } else { 0.0 },
            detour: (whole && pairs > 0).then(|| ratios / pairs as f64),
            spare: if length > 0.0 { spare / length } else { 0.0 },
            length,
        }
    }
}

#[cfg(test)]
mod tests {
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
                    if tube.a == node { mold.flux(&tube) } else { -mold.flux(&tube) }
                })
                .sum();
            let expected = if node == source {
                2.0
            } else if mold.cities.contains(&node) {
                -1.0
            } else {
                0.0
            };
            assert!((out - expected).abs() < 1e-3, "node {node}: {out} for {expected}");
        }
    }

    #[test]
    fn two_cities_end_with_one_road_between_them() {
        let mold = grown(&[(40.0, 150.0), (360.0, 150.0)], 1.0, 600);
        let measure = mold.measure();
        let detour = measure.detour.expect("the cities are joined");
        assert!(detour < 1.2, "the road is close to the straight line: {detour}");
        assert!(measure.cost < 1.25, "and nothing else is left: {}", measure.cost);
        assert!(measure.spare < 0.2, "one road has no second way: {}", measure.spare);
    }

    #[test]
    fn a_hungry_mold_keeps_second_routes() {
        let cities = [(60.0, 240.0), (340.0, 240.0), (200.0, 50.0), (200.0, 180.0)];
        let lean = grown(&cities, 0.3, 900).measure();
        let hungry = grown(&cities, 4.0, 900).measure();
        assert!(lean.detour.is_some() && hungry.detour.is_some(), "both join the cities");
        assert!(hungry.spare > lean.spare, "more appetite, more ways around: {} against {}", hungry.spare, lean.spare);
        assert!(hungry.length > lean.length, "and more network: {} against {}", hungry.length, lean.length);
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
        assert!(mold.tubes.iter().filter(|tube| tube.d >= SHOWN).all(|tube| !mold.nodes[tube.a].blocked && !mold.nodes[tube.b].blocked));
    }

    #[test]
    fn alone_the_mold_withers() {
        let mold = grown(&[(200.0, 150.0)], 1.0, 400);
        assert!(mold.tubes.iter().all(|tube| tube.d == 0.0));
        assert_eq!(mold.measure().length, 0.0);
    }
}
