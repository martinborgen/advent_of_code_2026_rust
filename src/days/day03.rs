use advent_of_code_2026_rust::input_to_2d_vec;
use std::cmp::min;
fn get_max_diagonal(r: usize, c: usize, rows: usize, columns: usize) -> usize {
    min(rows - 1 - r, columns - 1 - c)
}

// Allowing dead code because this function is used for debugging.
#[allow(dead_code)]
fn print_board(
    board: &[Vec<char>],
    c1: (usize, usize),
    c2: (usize, usize),
    c3: (usize, usize),
    c4: (usize, usize),
) {
    for (r, row) in board.iter().enumerate() {
        for (c, ch) in row.iter().enumerate() {
            match (r, c) {
                x if x == c1 => print!("1"),
                x if x == c2 => print!("2"),
                x if x == c3 => print!("3"),
                x if x == c4 => print!("4"),
                _ => print!("{}", ch),
            }
        }
        println!();
    }

    println!()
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
    let mut ans = 0;
    let board = input_to_2d_vec(input);

    let rows = board.len();
    let columns = board[0].len();

    for (r, row) in board.iter().enumerate() {
        for (c, col) in row.iter().enumerate() {
            if *col == '.' {
                continue;
            }

            // Algorith idea: find an '#'.
            // Iterate through board, to find a corner. The distance between these becomes the
            // vector from corner to corner. Rotate vector by 90 degrees for each corner, if four
            // corners are found, we have a square. (if we go from top left, perhaps not allowing
            // first coner to be more left than first corner will prevent double detections? just a
            // hunch...). I.e. only check one quadrant I guess?

            // println!("visiting: {},{}", r, c);
            // we know top_left is a #
            for r1 in 0..rows - r {
                for c1 in 1..columns - c {
                    // println!("checking top left corner: {},{}", r1, c1);
                    if board[r + r1][c + c1] == '#' && !(r1 == 0 && c1 == 0) {
                        // println!("found potential corner: {},{}", r + r1, c + c1);
                        // we now also know top_left is a '#'
                        // I hate that I have to cast types around like this just to do the damn math
                        let top_right: (i32, i32) = ((r + r1) as i32, (c + c1) as i32);
                        let bottom_right: (i32, i32) =
                            (top_right.0 + c1 as i32, top_right.1 - r1 as i32);
                        let bottom_left: (i32, i32) =
                            (bottom_right.0 - r1 as i32, bottom_right.1 - c1 as i32);
                        // dbg!((r, c), top_right, bottom_right, bottom_left);
                        if bottom_right.0 < rows as i32
                            && bottom_right.1 >= 0
                            && bottom_left.0 >= 0
                            && bottom_left.1 >= 0
                            && board[bottom_right.0 as usize][bottom_right.1 as usize] == '#'
                            && board[bottom_left.0 as usize][bottom_left.1 as usize] == '#'
                        {
                            ans += 1;
                            // print_board(
                            //     &board,
                            //     (r, c),
                            //     (top_right.0 as usize, top_right.1 as usize),
                            //     (bottom_right.0 as usize, bottom_right.1 as usize),
                            //     (bottom_left.0 as usize, bottom_left.1 as usize),
                            // );
                        }
                    } else {
                        // println!("no corner at: {},{}", r + r1, c + c1);
                    }
                }
            }
        }
    }

    ans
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

        assert_eq!(part2(sample_1), 1);
        assert_eq!(part2(sample_2), 1);
        assert_eq!(part2(sample_3), 1);
        assert_eq!(part2(sample_4), 1);
        assert_eq!(part2(sample_5), 6);
        assert_eq!(part2(sample_6), 6);
        assert_eq!(part2(sample_7), 5);
        assert_eq!(part2(sample_8), 196);
    }
}
