use std::collections::{HashMap, HashSet};

// Input is a grid tree '#' ground '.'
// Our job is to count the number of times that four trees occur exactly at the four corners of a grid aligned square
pub fn solve_part_1(input: &str) {
    let tree_rc_pairs: HashMap<usize, Vec<usize>> = input.lines().enumerate().map(|(row, line)| {
        let cols = line.chars().enumerate().filter_map(|(col, ch)| (ch == '#').then_some(col)).collect();
        (row, cols)
    }).collect();


    let mut trees: HashSet<(usize, usize)> = HashSet::new();

    for (row, line) in input.lines().enumerate() {
        for (col, char) in line.chars().enumerate() {
            if char == '#' {
                trees.insert((row, col));
            }
        }
    }


    let mut count = 0;

    for (&row, cols) in &tree_rc_pairs {
        for i in 0..cols.len() {
            for j in (i + 1)..cols.len() {
                let left = cols[i];
                let right = cols[j];
                let distance = right - left;
                let bottom = row + distance;

                if trees.contains(&(bottom, left))
                    && trees.contains(&(bottom, right))
                {
                    count += 1;
                }
            }
        }
    }

    println!("Square count: {count}");

}

pub fn solve_part_2(input: &str) {
    let mut trees: HashSet<(isize, isize)> = HashSet::new();

    for (row, line) in input.lines().enumerate() {
        for (col, char) in line.chars().enumerate() {
            if char == '#' {
                trees.insert((row as isize, col as isize));
            }
        }
    }

    let points: Vec<_> = trees.iter().copied().collect();
    let mut count = 0;

    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            // We will compare i and j point looking for their dx, dy
            let (x1, y1) = points[i];
            let (x2, y2) = points[j];

            let dx = x2 - x1;
            let dy = y2 - y1;

            for (offset_x, offset_y) in [(-dy, dx), (dy, -dx)] {
                let corner_c = (x1 + offset_x, y1 + offset_y);
                let corner_d = (x2 + offset_x, y2 + offset_y);

                if trees.contains(&corner_c) && trees.contains(&corner_d) {
                    count += 1;
                }
            }
        }
    }

    println!("Tree Count {}", count / 4)
}