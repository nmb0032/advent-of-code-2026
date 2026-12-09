use advent_of_code_2026::days::day01;
use advent_of_code_2026::days::day02;
use advent_of_code_2026::days::day03;

fn read_input(path: &str) -> String {
    std::fs::read_to_string(path).unwrap()
}

fn main() {

    println!("--- Day 01 ---");
    let input = read_input("./inputs/day01.txt");
    day01::solve_part_1(&input);
    day01::solve_part_2(&input);

    println!("--- Day 02 ---");
    let input = read_input("./inputs/day02.txt");
    day02::solve_part_1(&input);
    day02::solve_part_2(&input);

    println!("--- Day 03 ---");
    let input = read_input("./inputs/day03.txt");
    day03::solve_part_1(&input);
    day03::solve_part_2(&input);
}