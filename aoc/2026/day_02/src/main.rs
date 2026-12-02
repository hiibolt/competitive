use std::{char, collections::HashMap};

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

    let part_1 = calculate_distance(&values, input);
    let part_2 = {
        let chs: HashMap<char, i32> = input.chars()
            .fold(HashMap::new(), |mut hm, ch| {
                *(hm.entry(ch).or_insert(0)) += 1;
                hm
            });

        "rvbgyo".chars()
            .flat_map(|ch| chs.get(&ch).map(|count| (ch, *count)))
            .fold((0, 'r'), |(total, current), (to, count)| {
                (total + distance_to(&values, &current, &to) + count.saturating_sub(1) * 6, to)
            })
            .0
    };

    dbg!(part_1, part_2);
}
