use std::ops::Index;
use std::{collections::HashMap, fs};

fn solve_day_3_part_1(inputs: String) -> usize {
    // Go line by line
    // When you find a tree in a line, note its coordinates
    // Then find next tree in line, note its coordinates
    // Then check if trees exist at the other two potential points
    let mut rows = 0;
    let chars_per_row = inputs.find("\n").unwrap() + 1;
    let mut total_squares = 0;
    let mut trees: Vec<(usize, usize)> = Vec::new();

    let bytes = inputs.as_bytes();

    for (index, &ch) in bytes.iter().enumerate() {
        let curr_tree = (index % chars_per_row, rows);
        if ch == b'#' {
            for prev_tree in &trees {
                let distance = curr_tree.0 - prev_tree.0;
                let bottom_row = rows + distance;
                if bottom_row * chars_per_row + curr_tree.0 >= bytes.len() {
                    continue;
                }
                if bytes[bottom_row * chars_per_row + curr_tree.0] == b'#'
                    && bytes[bottom_row * chars_per_row + prev_tree.0] == b'#'
                {
                    total_squares += 1;
                }
            }
            trees.push(curr_tree);
        } else if ch == b'\n' {
            rows += 1;
            trees = vec![];
        }
    }
    total_squares
}

fn extract_inputs_for_day_2() -> String {
    let file_path = "input/2.txt";
    fs::read_to_string(file_path).expect("Unable to read input")
}

const WAYPOINTS: &str = "roygbv";
fn distance_to_next_waypoint(start: char, end: char) -> usize {
    println!("Start: {start}, End: {end}");
    let start_index = WAYPOINTS.find(start).unwrap();
    let end_index = WAYPOINTS.find(end).unwrap();

    if end_index > start_index {
        end_index - start_index
    } else {
        (end_index + 6) - start_index
    }
}

fn solve_day_2_part_2(instructions: String) -> usize {
    let mut map = HashMap::new();

    for char in instructions.chars() {
        map.entry(char)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    map.values().sum::<usize>() * 6 - 11
}
fn solve_day_2_part_1(instructions: String) -> usize {
    let mut current_location: char = 'r';
    let mut distance = 0;
    for new_location in instructions.chars() {
        if WAYPOINTS.find(new_location).is_none() {
            continue;
        }
        distance = distance + distance_to_next_waypoint(current_location, new_location);
        current_location = new_location
    }
    distance
}

fn extract_inputs_for_day_1() -> Vec<usize> {
    let file_path = "input/1.txt";
    let file_contents = fs::read_to_string(file_path).expect("Unable to read input");
    file_contents
        .split("\n")
        .filter(|x| *x != "")
        .map(|x| x.parse().unwrap())
        .collect()
}

fn solve_day_1_2(numbers: Vec<usize>) -> usize {
    let mut map = HashMap::new();

    for number in numbers {
        if map.contains_key(&number) {
            *map.get_mut(&number).unwrap() += 1;
        } else {
            map.insert(number, 1);
        }
    }

    let mut collect: Vec<(&usize, &i32)> = map.iter().collect();
    collect.sort_by(|a, b| a.1.cmp(b.1));
    let answer = collect.index(0).0 * collect.index(1).0 * collect.index(2).0;
    answer
}

fn solve_day_1_1(numbers: Vec<usize>) -> usize {
    let mut map = HashMap::new();

    for number in numbers {
        if map.contains_key(&number) {
            *map.get_mut(&number).unwrap() += 1;
        } else {
            map.insert(number, 1);
        }
    }

    let mut collect: Vec<(&usize, &i32)> = map.iter().collect();
    collect.sort_by(|a, b| b.1.cmp(a.1));
    let answer = collect.index(0).0 * collect.index(1).0 * collect.index(2).0;
    answer
}
