fn is_hashtag(grid: &Vec<Vec<char>>, i: usize, j: usize) -> bool {
    grid.get(i).map(|r| r.get(j))
        .flatten()
        .unwrap_or(&'.') == &'#'
}
fn count_squares(grid: &Vec<Vec<char>>, max_rot: Option<usize>) -> i32 {
    let mut total = 0;
    for i in 0..grid.len() - 1 {
        for j in 0..grid[i].len() - 1 {
            if grid[i][j] != '#' { continue; }

            for side in 1..((grid.len() - i).max(grid[0].len() - j )) {
                for rot in 0..=max_rot.unwrap_or(side - 1) {
                    if rot > j { continue; } 
                    let plus = ( 
                        is_hashtag(grid, i + rot, j + side - rot) &&
                        is_hashtag(grid, i + side, j + side - rot * 2) &&
                        is_hashtag(grid, i + side - rot, j - rot)
                        ) as i32;
                    total += plus;
                }
            }
        }
    }
    total
}
fn main() {
    let grid = include_str!("../input.txt")
        .lines()
        .map(|line| {
            line.chars().collect()
        })
        .collect();

    let part_1 = count_squares(&grid, Some(0));
    let part_2 = count_squares(&grid, None);

    dbg!((part_1, part_2));
}
