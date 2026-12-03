use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let inputs = extract_inputs_for_day_3();
    println!("The answer is {}", solve_day_3_part_1(inputs));
    Ok(())
}

fn extract_inputs_for_day_3() -> String {
    let file_path = "input/3.txt";
    fs::read_to_string(file_path).expect("Unable to read input")
}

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
