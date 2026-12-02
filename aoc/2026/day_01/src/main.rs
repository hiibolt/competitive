use std::collections::HashMap;
fn main() {
    let input = std::fs::read_to_string("input.txt")
        .unwrap();

    let mut counted: Vec<(i32, usize)> = input.lines()
        .map(|line| line.parse::<i32>().unwrap())
        .fold(HashMap::new(), |mut hm, num| {
            *(hm.entry(num).or_insert(0)) += 1;
            hm
        })
        .into_iter()
        .collect();
    counted.sort_by(|a, b| b.1.cmp(&a.1));

    println!("Most common: {}", counted[0].0 * counted[1].0 * counted[2].0);
    println!("Least common: {}", 
        counted[counted.len() - 1].0 * 
        counted[counted.len() - 2].0 * 
        counted[counted.len() - 3].0);
}
