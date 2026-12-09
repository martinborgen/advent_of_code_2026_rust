use advent_of_code_2026_rust::input_to_2d_vec;
use std::cmp::min;
fn get_max_diagonal(r: usize, c: usize, rows: usize, columns: usize) -> usize {
    min(rows - 1 - r, columns - 1 - c)
}

pub fn part1(input: &str) -> i32 {
    let mut ans = 0;
    let board = input_to_2d_vec(input);

    let rows = board.len();
    let columns = board[0].len();

    for (r, row) in board.iter().enumerate() {
        for (c, col) in row.iter().enumerate() {
            if *col == '.' {
                continue;
            }

            let max_diag = get_max_diagonal(r, c, rows, columns);
            for d in 1..=max_diag {
                if board[r + d][c + d] == '#' && board[r][c + d] == '#' && board[r + d][c] == '#' {
                    ans += 1;
                }
            }
        }
    }

    ans
}

pub fn part2(input: &str) -> i32 {
    0
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_max_diag() {
        assert_eq!(get_max_diagonal(0, 0, 5, 5), 4);
        assert_eq!(get_max_diagonal(2, 2, 5, 5), 2);
        assert_eq!(get_max_diagonal(2, 3, 5, 5), 1);
    }

    #[test]
    fn test_sample_part_1() {
        let sample_1 = "#...#
.....
.....
.....
#...#";
        let sample_2 = "#.###
.##.#
##.##
.#.#.
.##.#";
        let sample_3 = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        let sample_4 = "#.#.#
.....
#.#.#
.....
#.#.#";

        assert_eq!(part1(sample_1), 1);
        assert_eq!(part1(sample_2), 1);
        assert_eq!(part1(sample_3), 2);
        assert_eq!(part1(sample_4), 5);
    }

    #[test]
    fn test_sample_part_2() {
        let sample_1 = "#...#
.....
.....
.....
#...#";
        let sample_2 = ".#...
....#
.....
#....
...#.";
        let sample_3 = "..#..
.....
#...#
.....
..#..";
        let sample_4 = "....#..
.......
#......
.......
......#
.......
..#....";
        let sample_5 = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        let sample_6 = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        let sample_7 = "#.###
.##.#
##.##
.#.#.
.##.#";
        let sample_8 = "#######
#######
#######
#######
#######
#######
#######";

        // assert_eq!(part2(sample_1), 1);
        // assert_eq!(part2(sample_2), 1);
        // assert_eq!(part2(sample_3), 1);
        // assert_eq!(part2(sample_4), 1);
        // assert_eq!(part2(sample_5), 6);
        // assert_eq!(part2(sample_6), 6);
        // assert_eq!(part2(sample_7), 5);
        assert_eq!(part2(sample_8), 196);
    }
}
