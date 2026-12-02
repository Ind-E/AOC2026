use std::collections::HashMap;

fn main() {
    let input: &str = include_str!("../../input/01");
    let mut ids: HashMap<usize, usize> = HashMap::default();

    for id in input.lines() {
        let id = id.parse().unwrap();
        ids.entry(id).and_modify(|v| *v += 1).or_insert(1);
    }

    let mut top3 = vec![(0usize, 0usize); 3];

    for (id, freq) in ids.clone() {
        for i in 0..top3.len() {
            if freq > top3[i].1 {
                top3[i] = (id, freq);
                top3.sort_unstable_by_key(|(_, freq)| *freq);
                break;
            }
        }
    }

    let mut bot3 = vec![(0usize, usize::MAX); 3];

    for (id, freq) in ids {
        for i in 0..bot3.len() {
            if freq < bot3[i].1 {
                bot3[i] = (id, freq);
                bot3.sort_unstable_by_key(|(_, freq)| *freq);
                bot3.reverse();
                break;
            }
        }
    }

    let part1: usize = top3.into_iter().map(|(id, _)| id).product();
    let part2: usize = bot3.into_iter().map(|(id, _)| id).product();

    println!("--- Day 1  ---");
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
