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
    let mut all_true = true;
    let mut total_instructions = 0;
    let inputs = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
    for line in inputs.split("\n") {
        println!("{line}");
        let mut pattern = line.as_bytes().to_vec();

        'outer: loop {
            if pattern.is_empty() {
                break;
            }
            if pattern.last().is_some_and(|x| *x == b'?') {
                pattern.pop();
            } else {
                let last = pattern.pop().unwrap();
                let position = pattern.len();
                for index in (1..position + 1).rev() {
                    let modulo_index = position % index;
                    if pattern[modulo_index] == last || pattern[modulo_index] == b'?' {
                        let mut test_pattern = pattern.clone();
                        test_pattern[modulo_index] = last;
                        if is_sequence_valid(line.as_bytes(), &test_pattern) {
                            pattern = test_pattern;
                            continue 'outer;
                        }
                    }
                }
                pattern.push(last);
                break;
            }
        }

        let valid = is_sequence_valid(line.as_bytes(), &pattern);
        all_true = all_true && valid;
        println!(
            "Is {} with length {} valid ?: {}",
            String::from_utf8_lossy(&pattern),
            pattern.len(),
            valid
        );

        if pattern.is_empty() {
            total_instructions += 1
        } else {
            total_instructions += pattern.len()
        }
    }
    println!("Is {}", all_true);
    total_instructions
}
