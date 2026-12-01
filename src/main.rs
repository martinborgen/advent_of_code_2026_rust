mod days;

fn main() {
    let day = std::env::args()
        .nth(1)
        .expect("usage: advent_of_code2026_rust <day>");

    let path = format!("inputs/day{day:0>2}.txt");
    let input = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));

    match day.as_str() {
        "1" => println!(
            "part1: {}, part2: {}",
            days::day01::part1(&input),
            days::day01::part2(&input)
        ),
        _ => eprintln!("unknown day"),
    }
}
