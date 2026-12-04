use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let inputs = extract_inputs_for_day_4();
    println!("The answer is {}", solve_day_4_part_1(inputs));
    Ok(())
}

fn extract_inputs_for_day_4() -> String {
    let file_path = "input/4.txt";
    fs::read_to_string(file_path).expect("Unable to read input")
}

fn is_sequence_valid(sequence: &[u8], pattern: &[u8]) -> bool {
    for index in 0..sequence.len() {
        if sequence[index] == b'?' || sequence[index] == pattern[index % pattern.len()] {
            continue;
        } else {
            return false;
        }
    }
    true
}
fn solve_day_4_part_1(inputs: String) -> usize {
    let inputs = "
?o?
?????
??r
?r?
??v????
";
    for line in inputs.split("\n") {
        println!("{line}");
        let pattern = "o";
        println!(
            "Is o valid?: {}",
            is_sequence_valid(line.as_bytes(), pattern.as_bytes())
        );
    }
    0
}
