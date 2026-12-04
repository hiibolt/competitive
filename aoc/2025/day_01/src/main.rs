fn count_zeros(input: &str, count_passbys: bool) -> i32 {
    let mut lock = 50i32;
    let mut total = 0;
    for mut rot in input.lines().map(|l| l.chars().collect::<Vec<char>>()) {
        let dir = rot.remove(0);
        let mut num = rot.into_iter().collect::<String>().parse::<i32>().unwrap();
        total += num / 100;
        num = num % 100;
        
        lock += if dir == 'L' { -num } else { num };
        if (count_passbys && lock != lock.rem_euclid(100) && lock.abs() != num) || 
            lock.rem_euclid(100) == 0 { total += 1; }
        lock = lock.rem_euclid(100);
    }
    
    total
}
fn main() {
    let input = include_str!("../input.txt");
    let part_1 = count_zeros(&input, false);
    let part_2 = count_zeros(&input, true);
    
    dbg!((part_1, part_2));
}
