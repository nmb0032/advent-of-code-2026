use advent_of_code_2026::days::day01;

fn read_input(path: &str) -> String {
    std::fs::read_to_string(path).unwrap()
}

fn main() {

    let input = read_input("./inputs/day01.txt");
    day01::solve_part_1(&input);
    day01::solve_part_2(&input);
}
