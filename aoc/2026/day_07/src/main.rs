use regex::Regex;
use std::{collections::HashSet, io::Write};
#[derive(Debug, Clone)]
enum Clue {
    At { x: String, coordinates: (i32, i32) },
    Offset { x: String, y: String, offset: (i32, i32) },
    Between { x: String, y: String, z: String }
}
fn main() {
    let at_re = Regex::new(r"(?<location>.+) is at (?<x>\d+),(?<y>\d+)").unwrap();
    let offset_re = Regex::new(r"(?<location>.+) is (?<x>[\+\-]\d+),(?<y>[\+\-]\d+) from (?<reference_location>.+)").unwrap();
    let between_re = Regex::new(r"(?<location>.+) is between (?<reference_location_1>.+) and (?<reference_location_2>.+)").unwrap();

    let mut locations: HashSet<String> = HashSet::new();
    let mut clues = Vec::new();
    for clue in include_str!("../input.txt").lines() {
        if let Some(cap) = at_re.captures(clue) {
            let (x, j, i) = (
                cap["location"].to_string(),
                cap["x"].parse::<i32>().unwrap(),
                cap["y"].parse::<i32>().unwrap()
            );
            locations.insert(x.clone());
            clues.push(Clue::At { x, coordinates: (j, i)});
        } else if let Some (cap) = offset_re.captures(&clue) {
            let (x, j, i, y) = (
                cap["location"].to_string(), 
                cap["x"].parse::<i32>().unwrap(),
                cap["y"].parse::<i32>().unwrap(),
                cap["reference_location"].to_string()
            );
            locations.insert(x.clone());
            locations.insert(y.clone());
            clues.push(Clue::Offset { 
                x: x.clone(),
                y: y.clone(),
                offset: (j, i) });
            clues.push(Clue::Offset { 
                x: y,
                y: x,
                offset: (-j, -i) });
        } else if let Some (cap) = between_re.captures(&clue) {
            let (x, y, z) = (
                cap["location"].to_string(), 
                cap["reference_location_1"].to_string(),
                cap["reference_location_2"].to_string()
            );
            locations.insert(x.clone());
            locations.insert(y.clone());
            locations.insert(z.clone());
            clues.push(Clue::Between { x, y, z });
        }
    }

    print!("Building coefficient matrix..."); std::io::stdout().flush().unwrap();
    let mut coefficients = vec!(vec!(0f64; locations.len()); clues.len());
    let mut results = vec!((0f64, 0f64); clues.len());
    let mut columns: Vec<String> = locations.clone().into_iter().collect();
    columns.sort();
    for clue_i in 0..clues.len() {
        match &clues[clue_i] {
            Clue::At { x, coordinates } => {
                for column_i in 0..columns.len() {
                    if x == &columns[column_i] {
                        coefficients[clue_i][column_i] = 1.;
                    }
                }
                results[clue_i] = (coordinates.0 as f64, coordinates.1 as f64);
            },
            Clue::Offset { x, y, offset } => {
                for column_i in 0..columns.len() {
                    if x == &columns[column_i] {
                        coefficients[clue_i][column_i] = 1.;
                    }
                    if y == &columns[column_i] {
                        coefficients[clue_i][column_i] = -1.;
                    }
                }
                results[clue_i] = (offset.0 as f64, offset.1 as f64);
            },
            Clue::Between { x, y, z } => {
                for column_i in 0..columns.len() {
                    if x == &columns[column_i] {
                        coefficients[clue_i][column_i] = 2.;
                    }
                    if y == &columns[column_i] {
                        coefficients[clue_i][column_i] = -1.;
                    }
                    if z == &columns[column_i] {
                        coefficients[clue_i][column_i] = -1.;
                    }
                }
                results[clue_i] = (0f64, 0f64);
            },
        }
    }
    println!("done!");
    debug_to(&mut coefficients, &mut results, &columns, "coeffs.txt");

    print!("Beginning RREF..."); std::io::stdout().flush().unwrap();
    rref(&mut coefficients, &mut results, &mut columns);
    debug_to(&mut coefficients, &mut results, &columns, "results.txt");
    println!("done!");

    println!("\nResults:");
    let solutions = ["SHOVEL", "X"];
    for solution in solutions {
        let solution_ind = columns.iter().position(|x| x == solution).unwrap();
        for i in 0..coefficients.len() {
            if coefficients[i][solution_ind] == 1. {
                println!("{solution}: {},{}", results[i].0 as i32, results[i].1 as i32)
            }
        }
    }
}
fn rref(coeffs: &mut Vec<Vec<f64>>, results: &mut Vec<(f64, f64)>, columns: &mut Vec<String>) {
    let mut i = 0;
    while i < coeffs.len() - 1 {
        // Flat rectangles need to end early
        if i > coeffs[i].len() - 1 { break; }

        // Swap something from below if our current coeff is zero
        if coeffs[i][i] == 0. {
            for ii in i..coeffs.len() {
                if coeffs[ii][i] != 0. {
                    coeffs.swap(i, ii);
                    results.swap(i, ii);
                    break;
                }
            }
            // If we can't find something to swap, delete this (VERY!!!!!) irrelevant column
            if 0. == coeffs[i][i] {
                for row in &mut *coeffs {
                    row.remove(i);
                }
                columns.remove(i);
                continue;
            } 
        }

        // Make our row's leading coeff 1
        if coeffs[i][i] != 1. {
            mul(coeffs, results, i, 1f64 / coeffs[i][i]);
        }

        // Obliterate all other rows
        for ii in 0..coeffs.len() {
            if i == ii || coeffs[ii][i] == 0. { continue; }
            mul_add(coeffs, results, ii, i, -coeffs[ii][i]);
        }
        i += 1;
    }
}
fn mul(coeffs: &mut Vec<Vec<f64>>, results: &mut Vec<(f64, f64)>, i: usize, mul: f64) {
    for i in &mut coeffs[i] {
        *i *= mul;
    }
    results[i] = (results[i].0 * mul, results[i].1 * mul);
}
fn mul_add(coeffs: &mut Vec<Vec<f64>>, results: &mut Vec<(f64, f64)>, target_i: usize, to_add_i: usize, mul: f64) {
    for i in 0..coeffs[target_i].len() {
        coeffs[target_i][i] = coeffs[target_i][i] + coeffs[to_add_i][i] * mul;
    }
    results[target_i] = (results[target_i].0 + results[to_add_i].0 * mul, results[target_i].1 + results[to_add_i].1 * mul);
}
fn debug_to(coeffs: &mut Vec<Vec<f64>>, results: &mut Vec<(f64, f64)>, columns: &Vec<String>, file: &str) {
    let mut file = std::fs::File::create(file).unwrap();
    let mut buffer = columns.iter().map(|st| format!("{st:2}")).collect::<Vec<String>>().join(" ") + "\n";
    for i in 0..coeffs.len() {
        for j in 0..coeffs[i].len() {
            buffer.push_str(&format!("{:width$} ", if coeffs[i][j] == 0. { "".to_string() } else { coeffs[i][j].to_string() }, width=columns[j].len().max(2)));
        }
        buffer.push_str(&format!("{:?}\n", results[i]));
    }
    file.write(&buffer.into_bytes()).unwrap();
}