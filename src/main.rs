use std::{char, fs, str::Bytes};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let inputs = extract_inputs_for_day_3();
    println!("The answer is {}", solve_day_3_part_2(inputs));
    Ok(())
}

fn extract_inputs_for_day_3() -> String {
    let file_path = "input/3.txt";
    fs::read_to_string(file_path).expect("Unable to read input")
}

fn index_to_coords(index: usize, chars_per_row: usize) -> (isize, isize) {
    (
        (index % chars_per_row) as isize,
        (index / chars_per_row) as isize,
    )
}

fn coords_to_index(coords: (isize, isize), chars_per_row: usize, length: usize) -> Option<usize> {
    if coords.0 < 0 || coords.1 < 0 {
        return None;
    }

    let index = coords.1 as usize * (chars_per_row) + (coords.0 as usize);
    if index >= length { None } else { Some(index) }
}

fn is_index_tree_validated(index: usize, map: &[u8]) -> bool {
    if index >= map.len() {
        return false;
    }
    if map[index] == b'#' { true } else { false }
}
fn is_coords_tree_validated(coords: (isize, isize), map: &[u8], chars_per_row: usize) -> bool {
    if let Some(index) = coords_to_index(coords, chars_per_row, map.len()) {
        is_index_tree_validated(index, map)
    } else {
        false
    }
}

fn rotate_vector(vector: (isize, isize)) -> (isize, isize) {
    (-vector.1, vector.0)
}

fn add_vector_to_coords(coords: (isize, isize), vector: (isize, isize)) -> (isize, isize) {
    (coords.0 + vector.0, coords.1 + vector.1)
}

fn get_vector_index(start_index: usize, end_index: usize, chars_per_row: usize) -> (isize, isize) {
    let start_coords = index_to_coords(start_index, chars_per_row);
    let end_coords = index_to_coords(end_index, chars_per_row);
    (
        end_coords.0 as isize - start_coords.0 as isize,
        end_coords.1 as isize - start_coords.1 as isize,
    )
}

fn solve_day_3_part_2(inputs: String) -> usize {
    // Go line by line
    // When you find a tree in a line, note its coordinates
    // Then find next tree in line, note its coordinates
    // Then check if trees exist at the other two potential points
    let chars_per_row = inputs.find("\n").unwrap() + 1;
    let mut total_squares = 0;
    let map = inputs.as_bytes();

    for index in 0..map.len() {
        if is_index_tree_validated(index, map) {
            for second_index in index..map.len() {
                if is_index_tree_validated(second_index, map) {
                    let second_coords = index_to_coords(second_index, chars_per_row);
                    let vector = get_vector_index(index, second_index, chars_per_row);
                    let rotated_vector = rotate_vector(vector);
                    let third_coords = add_vector_to_coords(second_coords, rotated_vector);
                    if coords_to_index(third_coords, chars_per_row, map.len())
                        .is_some_and(|x| x > index)
                        && is_coords_tree_validated(third_coords, map, chars_per_row)
                    {
                        let second_rotated_vector = rotate_vector(rotated_vector);
                        let fourth_coords =
                            add_vector_to_coords(third_coords, second_rotated_vector);
                        if coords_to_index(fourth_coords, chars_per_row, map.len())
                            .is_some_and(|x| x > index)
                            && is_coords_tree_validated(fourth_coords, map, chars_per_row)
                        {
                            total_squares += 1;
                        }
                    }
                }
            }
        }
    }
    total_squares
}
