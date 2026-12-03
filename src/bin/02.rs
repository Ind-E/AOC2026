fn main() {
    let input: &str = include_str!("../../input/02");

    let color_index = |c| match c {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    };

    let lookup_table = [6, 1, 2, 3, 4, 5];

    let mut cursor = 0;
    let mut part1 = 0;

    for char in input.bytes() {
        if char == b'\n' {
            break;
        }
        let char = color_index(char);

        part1 += lookup_table[(6 + char - cursor) % 6];
        cursor = char;
    }

    let part2 = 6 * (input.len() - 1) - 5;

    println!("--- Day 2  ---");
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
