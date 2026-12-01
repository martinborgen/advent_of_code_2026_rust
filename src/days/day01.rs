use std::collections::HashMap;

fn count_and_sort_id(input: &str) -> Vec<(i32, i32)> {
    let mut id_hashtable: HashMap<i32, i32> = std::collections::hash_map::HashMap::new();

    for line in input.lines() {
        if line.is_empty() {
            continue;
        }
        let id: i32 = line
            .parse()
            .unwrap_or_else(|e| panic!("Error parsing {line}: {e}"));
        id_hashtable.entry(id).and_modify(|e| *e += 1).or_insert(1);
    }

    let mut id_vec: Vec<(i32, i32)> = id_hashtable.into_iter().collect();
    id_vec.sort_by_key(|x| x.1);
    id_vec.reverse();

    id_vec
}

pub fn part1(input: &str) -> i32 {
    let ids = count_and_sort_id(input);

    ids[0].0 * ids[1].0 * ids[2].0
}

pub fn part2(input: &str) -> i32 {
    let mut ids = count_and_sort_id(input);
    ids.reverse();

    ids[0].0 * ids[1].0 * ids[2].0
}

#[cfg(test)]
mod test {
    use super::*;
    const SAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part_1_sample() {
        let res = part1(SAMPLE);
        assert_eq!(res, 186276);
    }
}
