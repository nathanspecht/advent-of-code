use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};

type Id = usize;

#[derive(Debug)]
struct Light {
    id: Id,
    connections: HashSet<Id>,
}

fn find_shortest_distance(a: Id, b: Id, lights: &HashMap<Id, Light>) -> i32 {
    let mut visited = HashSet::from([a]);
    let mut queue = VecDeque::from([a]);
    let mut parents: HashMap<Id, Id> = HashMap::new();

    while !visited.contains(&b) {
        let current = queue.pop_front().unwrap();

        for id in &lights.get(&current).expect("cant find").connections {
            if visited.insert(*id) {
                parents.insert(*id, current);
                queue.push_back(*id);
            }
        }
    }

    let mut steps: i32 = 0;
    let mut current = b;

    while current != a {
        steps += 1;
        current = parents[&current];
    }

    return steps;
}

fn find_possible_coordinates((x, y): (i32, i32), distance: i32) -> Vec<(i32, i32)> {
    let mut result = Vec::new();

    for i in 0..distance {
        let j = distance - i;

        result.extend([
            (x + i, y + j),
            (x + j, y - i),
            (x - i, y - j),
            (x - j, y + i),
        ]);
    }

    return result;
}

fn distance((x1, y1): (i32, i32), (x2, y2): (i32, i32)) -> i32 {
    let diff = x1.abs_diff(x2) + y1.abs_diff(y2);
    return diff.try_into().unwrap();
}

fn find_overlapping_coordinates(target: &Light, lights: &HashMap<Id, Light>) -> Vec<(i32, i32)> {
    let anchors = [&lights[&1], &lights[&2], &lights[&3]];
    let anchor_coords = [(47, 30), (29, 59), (56, 35)];

    let distances = anchors.map(|anchor| find_shortest_distance(anchor.id, target.id, lights));

    let possible_coordinates: Vec<_> = distances
        .iter()
        .zip(anchor_coords)
        .map(|(distance, coords)| find_possible_coordinates(coords, *distance))
        .collect();

    let a = &possible_coordinates[0];
    let b = &possible_coordinates[1];
    let c = &possible_coordinates[2];

    let overlap: Vec<_> = a
        .iter()
        .copied()
        .filter(|point| b.contains(point) && c.contains(point))
        .collect();

    return overlap;
}

pub fn run() {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/inputs/day06.txt"))
        .expect("Missing or unreadable input. Run cargo add-day 6 to download it.");

    let mut lights: HashMap<Id, Light> = HashMap::new();

    for line in input.lines() {
        let mut line = line.split('-');
        let id = line.next().unwrap().parse::<usize>().unwrap();
        let connections: HashSet<_> = line
            .next()
            .unwrap()
            .split(',')
            .map(|x| x.parse::<usize>().unwrap())
            .collect();

        for connection in &connections {
            if !lights.contains_key(&connection) {
                let new_connections: HashSet<Id> = HashSet::from([id]);
                lights.insert(
                    *connection,
                    Light {
                        id: *connection,
                        connections: new_connections,
                    },
                );
            }
        }

        lights.insert(id, Light { id, connections });
    }

    let edges: Vec<_> = lights
        .iter()
        .flat_map(|(&id, light)| {
            light
                .connections
                .iter()
                .map(move |&other_id| (other_id, id))
        })
        .collect();

    for (id, other_id) in edges {
        lights
            .get_mut(&id)
            .expect("unknown light")
            .connections
            .insert(other_id);
    }

    let corner = lights
        .values()
        .find(|light| light.connections.len() == 2)
        .unwrap();

    let target = &lights[&2026];

    let target_overlap = find_overlapping_coordinates(target, &lights);
    let corner_overlap = find_overlapping_coordinates(corner, &lights);
    let distance_target_corner = find_shortest_distance(target.id, corner.id, &lights);

    let coords: Vec<_> = target_overlap
        .iter()
        .filter(|target_candidate| {
            corner_overlap.iter().any(|corner_candidate| {
                distance(**target_candidate, *corner_candidate) == distance_target_corner
            })
        })
        .collect();

    println!("{:?}", coords);
}
