use std::collections::HashMap;
use std::collections::BinaryHeap;
use std::cmp::Reverse;

// Three most common things in list
pub fn solve_part_1(input: &str) {
    // string is seperated by new lines we can collect them into a vector
    let lines: Vec<&str> = input.lines().collect();
    let occurances = lines.iter().fold(HashMap::new(), |mut acc, &value| {
        *acc.entry(value).or_insert(0) += 1;
        acc
    });

    let mut heap = occurances.iter().fold(BinaryHeap::new(), |mut acc, (&key, &value) | {
        acc.push((value, key));
        acc
    });

    let mut result = 1;
    for _ in 0..3 {
        if let Some((count, key)) = heap.pop() {
            result *= key.parse::<i32>().unwrap_or(0);
        } else {
            break;
        }
    }

    println!("Result: {result}");
}

// Three least common things in list
pub fn solve_part_2(input: &str) {
    let lines: Vec<&str> = input.lines().collect();
    let occurances = lines.iter().fold(HashMap::new(), |mut acc, &value| {
        *acc.entry(value).or_insert(0) += 1;
        acc
    });

        let mut heap = occurances.iter().fold(BinaryHeap::new(), |mut acc, (&key, &value) | {
        acc.push((Reverse(value), key));
        acc
    });

    let mut result = 1;
    for _ in 0..3 {
        if let Some((Reverse(_), key)) = heap.pop() {
            result *= key.parse::<i32>().unwrap_or(0);
        } else {
            break;
        }
    }

    println!("Result: {result}");
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve_part_1() {

    }
}