use std::collections::HashMap;

pub fn solve_part_1(instructions: &str) {
    // waypoints show in a repeating pattern of red, orange, yellow, geen, blue, violet
    // Given a set of instructions of red, orange, yellow, green, blue, violet keep track of how far we have traveled starting from red
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut position = 0;
    let mut distance = 0;
    // Loop the instructions
    for instruction in instructions.chars() {
        // Position 0 corresponds to "r"
        if let Some(index) = waypoints.iter().position(| &waypoint | {waypoint == instruction} ) {
            // Is Valid instruction now we calculate based on where we want to go i.e. instruction index + current position which is our last index
            // For example we are at o and going to the next o that would be a distance of 6 so curr position 2 target index 2 (len - 2) + index
            // This is actually wrong because what if we are already in the next cycle of waypoints, we need to account for that
            if index <= position {
                distance += (waypoints.len() - position) + index;
            } else {
                distance += index - position;
            }

            position = index;
        }
    }

    println!("Total distance traveled: {}", distance);
}

// So now we need to re-arrange the instructions so that each color causes the robot to move as far as possible
pub fn solve_part_2(instructions: &str) {
    // Thinking we should use a greedy approach where we always pick the next instruction that maximizes the distance traveled
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut position = 0;
    let mut distance = 0;

    let mut instruction_counts = HashMap::new();
    for instruction in instructions.chars() {
        *instruction_counts.entry(instruction).or_insert(0) += 1;
    }

    // Descending way point cycle order 
    let mut sorted_instructions: Vec<char> = Vec::new();
    // Start at red first
    for &waypoint in ['r', 'v', 'b', 'g', 'y', 'o'].iter() {
        if let Some(&count) = instruction_counts.get(&waypoint) {
            for _ in 0..count {
                sorted_instructions.push(waypoint);
            }
        }
    }

    for instruction in sorted_instructions {
        // Position 0 corresponds to "r"
        if let Some(index) = waypoints.iter().position(| &waypoint | {waypoint == instruction} ) {
            // Is Valid instruction now we calculate based on where we want to go i.e. instruction index + current position which is our last index
            // For example we are at o and going to the next o that would be a distance of 6 so curr position 2 target index 2 (len - 2) + index
            // This is actually wrong because what if we are already in the next cycle of waypoints, we need to account for that
            if index <= position {
                distance += (waypoints.len() - position) + index;
            } else {
                distance += index - position;
            }

            position = index;
        }
    }

    println!("Total distance traveled: {}", distance);
}