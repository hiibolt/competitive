fn equals(a: &Option<char>, b: Option<char> ) -> bool {
    match (a, b) {
        (&Some(a), Some(b)) => a == b,
        _ => true
    }
}
fn to_color(ch: char) -> Option<char> {
    (ch != '?').then(|| ch)
}
fn to_barcode(st: &str) -> Vec<Option<char>> {
    st.chars().filter(|&c| c != '\n').map(to_color).collect::<Vec<Option<char>>>()
}
fn minimum_barcode_len(barcode: Vec<Option<char>>) -> usize {
    'pattern: for pattern_len in 1..=barcode.len() {
        let mut pattern: Vec<Option<char>> = barcode.iter().take(pattern_len).cloned().collect();

        for (ind, color) in barcode.iter().enumerate() {
            let relative_ind = ind % pattern_len;
            let relative_color = pattern[relative_ind];
            if !equals(color, relative_color) {
                continue 'pattern;
            }
            if relative_color == None {
                pattern[relative_ind] = color.clone();
            }
        }
        println!("Final pattern: {:?} (pattern_len)", pattern.iter().map(|c| c.unwrap_or('?')).collect::<String>());
        return pattern_len;
    }
    panic!("no idea how we'd get here");
}
fn main() {
    let input = include_str!("../input.txt");

    let part_1 = {
        let mut total = 0;
        for barcode in input.lines().map(|st| to_barcode(st)) {
            total += minimum_barcode_len(barcode)
        }
        total
    };
    let part_2 = minimum_barcode_len(to_barcode(input));

    dbg!((part_1, part_2));
}
