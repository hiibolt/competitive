// This solution is horrible, but I had places to be.
// It's fun to watch it fill in, which is why there's delay :3

use std::collections::{HashMap, BTreeSet};
const STEP_DELAY: u64 = 80;

fn find_center(mut connections: HashMap<String, BTreeSet<String>>) -> String {
    while connections.len() != 1 {
        let to_remove: Vec<(String, BTreeSet<String>)> = connections.iter()
            .filter(|(_, conns)| conns.len() != 4)
            .map(|(node, conns)| (node.clone(), conns.clone()))
            .collect();
        for (node, conns) in to_remove {
            for conn in conns {
                if let Some(remove) = connections.get_mut(&conn) {
                    remove.remove(&node);
                }
            }
            connections.remove(&node);
        }
    }
    connections.into_iter().next().unwrap().0
}
fn find(conns: &HashMap<String, BTreeSet<String>>, has: Vec<String>, conns_verify: &HashMap<String, BTreeSet<String>>) -> String {
    'outer: for (node, conn) in conns {
        for has in &has {
            if !conn.contains(has) {
                continue 'outer;
            }
        }
        return node.clone();
    }
    let mut closest_calc: HashMap<&String, usize> = HashMap::new();
    for (node, conn) in conns {
        for has in &has {
            if conn.contains(has) {
                *closest_calc.entry(node).or_insert(0) += 1;
            }
        }
    }
    let mut closest_real: HashMap<&String, usize> = HashMap::new();
    for (node, conn) in conns_verify {
        for has in &has {
            if conn.contains(has) {
                *closest_real.entry(node).or_insert(0) += 1;
            }
        }
    }
    for (closest, count) in closest_calc {
        println!("(calc) Had {count}: {closest}, which has {:?}", conns[closest]);
    }
    for (closest, count) in closest_real {
        println!("(real) Had {count}: {closest}, which has {:?}", conns_verify[closest]);
    }
    panic!("couldn't find!");
}
fn get(grid: &Vec<Vec<Option<String>>>, i: i32, j: i32) -> Option<String> {
    grid.get(i as usize)?.get(j as usize)?.clone()
}
fn print_grid(grid: &Vec<Vec<Option<String>>>) {
    clearscreen::clear().unwrap();
    for row in grid {
        for cell in row {
            print!("{:4} ", cell.clone().unwrap_or(String::new()));
        }
        println!();
    }
}
fn main() {
    let mut connections: HashMap<String, BTreeSet<String>> = HashMap::new();
    let mut all_seen = BTreeSet::new();
    
    for line in include_str!("../input.txt").lines() {
        let split: Vec<&str> = line.split("-").map(|line| line.split(",")).flatten().collect();

        all_seen.insert(split[0]);
        for connection in &split[1..] {
            all_seen.insert(connection);
            connections
                .entry(split[0].to_string())
                .or_insert(BTreeSet::new())
                .insert(connection.to_string());
            connections
                .entry(connection.to_string())
                .or_insert(BTreeSet::new())
                .insert(split[0].to_string());
        }
    }
    let connections_verify = connections.clone();

    let center = find_center(connections.clone());
    let center_cons: Vec<String> = connections[&center].clone().into_iter().collect();
    let width = connections.len().isqrt();
    println!("{}, {}", width / 2, width / 2);
    let mut grid: Vec<Vec<Option<String>>> = vec!(vec!(None; width); width);
    grid[width / 2][width / 2] = Some(center.clone());
    grid[width / 2 - 1][width / 2] = Some(center_cons[1].clone());
    grid[width / 2 + 1][width / 2] = Some(center_cons[3].clone());
    grid[width / 2][width / 2 - 1] = Some(center_cons[2].clone());
    grid[width / 2][width / 2 + 1] = Some(center_cons[0].clone());
    connections.remove(&center);
    connections.remove(&center_cons[0]);
    connections.remove(&center_cons[1]);
    connections.remove(&center_cons[2]);
    connections.remove(&center_cons[3]);
    print_grid(&grid);

    for w in 1..=(width / 2)  {
        let mut made_change = true;
        while made_change {
            made_change = false;
            for i in (width / 2 - w)..=(width / 2 + w) {
                for j in (width / 2 - w)..=(width / 2 + w) {
                    if grid[i][j].is_some() { continue; }
                    let nearby: Vec<String> = vec!(
                        get(&grid, i as i32 - 1, j as i32),
                        get(&grid, i as i32 + 1, j as i32),
                        get(&grid, i as i32, j as i32 - 1),
                        get(&grid, i as i32, j as i32 + 1)
                    ).into_iter().flatten().collect();
                    if nearby.len() != 2 { continue; }

                    let find = find(&connections, nearby, &connections_verify);
                    grid[i][j] = Some(find.clone());
                    connections.remove(&find);
                    made_change = true;
                    print_grid(&grid);
                    std::thread::sleep(std::time::Duration::from_millis(STEP_DELAY / ((w as f64).powf(1.25) as u64)));
                }
            }
        }

        if w == width / 2 { break; }

        let mut found;
        found = find(&connections, vec!(grid[width / 2 - w][width / 2].clone().unwrap()), &connections_verify);
        grid[width / 2 - w - 1][width / 2] = Some(found.clone());
        connections.remove(&found);
        found = find(&connections, vec!(grid[width / 2 + w][width / 2].clone().unwrap()), &connections_verify);
        grid[width / 2 + w + 1][width / 2] = Some(found.clone());
        connections.remove(&found);
        found = find(&connections, vec!(grid[width / 2][width / 2 - w].clone().unwrap()), &connections_verify);
        grid[width / 2][width / 2 - w - 1] = Some(found.clone());
        connections.remove(&found);
        found = find(&connections, vec!(grid[width / 2][width / 2 + w].clone().unwrap()), &connections_verify);
        grid[width / 2][width / 2 + w + 1] = Some(found.clone());
        connections.remove(&found);
        
        print_grid(&grid);
    }
    
    println!("\nPositions of important nodes:");
    let big_i_offset = 26;
    let big_j_offset = 20;
    let mut node_2026 = None;
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            let Some(ref node) = grid[i][j] else { continue; };
            if node == "1" || node == "2" || node == "3" || node == "2026" {
                if node == "2026" { node_2026 = Some((j + big_j_offset, big_i_offset)); }
                println!("{}: {}, {}", node, j + big_j_offset, i + big_i_offset);
            }
        }
    }

    println!("\nSolutions:\nPart 1: {center}\nPart 2: {:?}", node_2026.unwrap());
}
