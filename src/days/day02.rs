const PATTERN: &str = "roygbv";

// Jump matrix gives jump = matrix[where you are][where you want to go]
//   r o y g b v
// r 6 5 4 3 2 1
// o 1 6 5 4 3 2
// y 2 1 6 5 4 3
// g 3 2 1 6 5 4
// b 4 3 2 1 6 5
// v 5 4 3 2 1 6
fn make_jump_matrix() -> Vec<Vec<usize>> {
    // vec![
    //     vec![6, 5, 4, 3, 2, 1],
    //     vec![1, 6, 5, 4, 3, 2],
    //     vec![2, 1, 6, 5, 4, 3],
    //     vec![3, 2, 1, 6, 5, 4],
    //     vec![4, 3, 2, 1, 6, 5],
    //     vec![5, 4, 3, 2, 1, 6],
    // ]
    //
    vec![
        vec![6, 1, 2, 3, 4, 5],
        vec![5, 6, 1, 2, 3, 4],
        vec![4, 5, 6, 1, 2, 3],
        vec![3, 4, 5, 6, 1, 2],
        vec![2, 3, 4, 5, 6, 1],
        vec![1, 2, 3, 4, 5, 6],
    ]
}

fn translate_char_to_idx(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("char {} wrong", c),
    }
}

pub fn part1(input: &str) -> usize {
    let jump_matrix = make_jump_matrix();
    let mut dist = 0;
    let mut current = 0;
    for c in input.chars() {
        if c == '\n' {
            continue;
        }
        let jmp = translate_char_to_idx(c);
        let jmp_dist = jump_matrix[current][jmp];

        // println!(
        //     "char: {} Pos: {}, jump dist: {}, new pos: {}",
        //     c,
        //     current,
        //     jmp_dist,
        //     (current + jmp_dist) % 6
        // );

        dist += jmp_dist;
        current = (current + jmp_dist) % 6;
    }
    dist
}

pub fn part2(input: &str) -> usize {
    let jump_matrix = make_jump_matrix();
    let mut dist = 0;
    let mut current = 0;

    todo!()
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn part_1_sample() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }
}
