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

fn find_shortest_distance(a: Id, b: Id, lights: &HashMap<Id, Light>) -> i64 {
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

    let mut steps: i64 = 0;
    let mut current = b;

    while current != a {
        steps += 1;
        current = parents[&current];
    }

    return steps;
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

    let corners = lights
        .values()
        .filter(|light| light.connections.len() == 2)
        .collect::<Vec<_>>();

    let non_corners = lights
        .values()
        .filter(|light| light.connections.len() > 2)
        .collect::<Vec<_>>();

    let mut center: Option<Id> = None;

    for light in non_corners {
        let a = find_shortest_distance(light.id, corners[0].id, &lights);
        let b = find_shortest_distance(light.id, corners[1].id, &lights);
        let c = find_shortest_distance(light.id, corners[2].id, &lights);
        let d = find_shortest_distance(light.id, corners[3].id, &lights);

        if a == b && b == c && c == d {
            center = Some(light.id);
        }
    }

    println!("{:?}", center.unwrap());
}
