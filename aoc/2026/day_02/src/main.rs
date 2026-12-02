use std::{char, collections::{HashMap, VecDeque}};

fn distance_to(
    values: &HashMap<char, i32>,
    from: &char,
    to: &char
) -> i32 {
    if values[to] - values[from] <= 0 { 
        6 + values[to] - values[from]
    } else { 
        values[to] - values[from]
    }
}
fn calculate_distance (
    values: &HashMap<char, i32>,
    input: &str
) -> i32 {
    let mut at = 'r';
    let mut total = 0;
    for next in input.chars() {
        total += distance_to(values, &at, &next);
        at = next;
    }

    total
}
fn main() {
    let input = include_str!("../input.txt");

    let values: HashMap<char, i32> = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5)
    ]);

    println!("Part 1: {}", calculate_distance(&values, input));
    
    let mut current = 'r';
    let mut vals: VecDeque<(char, i32)> = {
        let chs: HashMap<char, i32> = input.chars()
            .fold(HashMap::new(), |mut hm, ch| {
                *(hm.entry(ch).or_insert(0)) += 1;
                hm
            });

        "rvbgyo".chars()
            .flat_map(|ch| chs.get(&ch).map(|count| (ch, *count)))
            .collect::<VecDeque<(char, i32)>>()
    };
    let mut total = 0;
    while let Some((to, count)) = vals.pop_front() {
        total += distance_to(&values, &current, &to);
        total += count.saturating_sub(1) * 6;
        current = to;
    }
    println!("Part 2: {total}");
}
