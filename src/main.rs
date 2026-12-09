mod days;

fn main() {
    let day = std::env::args()
        .nth(1)
        .expect("usage: advent_of_code2026_rust <day>");

    let path = format!("inputs/day{day:0>2}.txt");
    let input = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));

    match day.as_str() {
        "1" => println!(
            "Day 1: part1: {}, part2: {}",
            days::day01::part1(&input),
            days::day01::part2(&input)
        ),
        "2" => println!(
            "Day 2: part1: {}, part2: {}",
            days::day02::part1(&input),
            days::day02::part2(&input),
        ),
        "3" => println!(
            "Day 3: part1: {}, part2: {}",
            days::day03::part1(&input),
            days::day03::part2(&input),
        ),

        _ => eprintln!("unknown day"),
    }
}
