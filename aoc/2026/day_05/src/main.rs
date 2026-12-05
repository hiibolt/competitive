use regex::Regex;
use itertools::Itertools;
use std::collections::HashSet;

fn process_command(
    a_regex: &Regex,
    mul_a_regex: &Regex,
    div_a_regex: &Regex,
    arr_regex: &Regex,
    mut display: String,
    command: &String
) -> Option<String> {
    // [A]
    if let Some(cap) = a_regex.captures(&command) {
        if display == "0" {
            display = cap[1].to_string();
        } else {
            display.push_str(&cap[1]);
        }
        return Some(display);
    }
    // [*A]
    if let Some(cap) = mul_a_regex.captures(&command) {
        display = format!("{}", display.parse::<i32>().ok()? * cap[1].parse::<i32>().ok()?);
        return Some(display);
    }
    // [/A]
    if let Some(cap) = div_a_regex.captures(&command) {
        display = format!("{}", display.parse::<i32>().ok()? / cap[1].parse::<i32>().ok()?);
        return Some(display);
    }
    // [A->B]
    if let Some(cap) = arr_regex.captures(&command) {
        let re = Regex::new(&cap[1]).unwrap();
        display = re.replace_all(&display, &cap[2]).to_string();
        return Some(display);
    }
    // [oct]
    if command == "oct" {
        display = format!("{:o}", display.parse::<i32>().ok()?);
    }
    // [bksp]
    if command == "bksp" {
        display.pop();
    }
    return Some(display);
}
fn process_commands(
    a_regex: &Regex,
    mul_a_regex: &Regex,
    div_a_regex: &Regex,
    arr_regex: &Regex,
    commands: Vec<String>
) -> Option<i32> {
    let mut display = String::from("0");
    for command in commands {
        display = process_command(a_regex, mul_a_regex, div_a_regex, arr_regex, display, &command)?;
    }
    display.parse::<i32>().ok()
}
fn main() {
    let input = include_str!("../input.txt");

    let a_regex = Regex::new(r"^(\d+)$").unwrap();
    let mul_a_regex = Regex::new(r"^\*(\d+)$").unwrap();
    let div_a_regex = Regex::new(r"^\/(\d+)$").unwrap();
    let arr_regex = Regex::new(r"^(\d+)->(\d+)$").unwrap();

    let commands: Vec<String> = input.split("] [")
        .map(|s| s.trim_start_matches("[").trim_end_matches("]").to_string())
        .map(|s| vec!(s; 3))
        .flatten()
        .collect();

    let mut unique_numbers = HashSet::new();
    for combo in  commands.clone().into_iter().permutations(3) {
        if let Some(num) = process_commands(&a_regex, &mul_a_regex, &div_a_regex, &arr_regex, combo) {
            unique_numbers.insert(num);
        }
    }
    let part_1: i32 = unique_numbers.into_iter().sum();

    let mut dp: HashSet<String> = HashSet::from(["0".to_string()]);
    let mut to_process = vec!("0".to_string());
    while let Some(display_st) = to_process.pop() {
        for command in &commands {
            if let Some(output_st) = process_command(&a_regex, &mul_a_regex, &div_a_regex, &arr_regex, display_st.clone(), command) {
                if output_st.len() > 4 {
                    continue;
                }
                if dp.insert(output_st.clone()) {
                    to_process.push(output_st);
                }
            }
        }
    }
    let part_2: i32 = dp.into_iter().flat_map(|st| st.parse::<i32>().ok()).sum();

    dbg!((part_1, part_2));
}
