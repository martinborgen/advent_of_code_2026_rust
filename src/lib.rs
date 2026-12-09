pub fn input_to_2d_vec(input: &str) -> Vec<Vec<char>> {
    let mut grid: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();

    if grid[grid.len() - 1].is_empty() {
        grid.pop();
    }

    grid
}

#[cfg(test)]
mod test {
    use crate::input_to_2d_vec;

    #[test]
    fn basic_test() {
        // simulate file with empty newline
        let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";
        let ans = input_to_2d_vec(input);
        let correct_ans = vec![
            vec!['#', '.', '.', '.', '#', '.', '.'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['.', '.', '#', '.', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '.', '#', '.', '.'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['.', '.', '#', '.', '.', '.', '#'],
        ];
        assert_eq!(ans, correct_ans);
    }
}
