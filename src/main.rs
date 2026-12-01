use std::fs;

fn extract_inputs(day: usize) -> Vec<usize> {
    let file_path = format!("input/{}.txt", day);
    let file_contents = fs::read_to_string(file_path).expect("Unable to read input");
    let numbers: Vec<usize> = file_contents
        .split("\n")
        .filter(|x| *x != "")
        .map(|x| x.parse().unwrap())
        .collect();
    println!("{numbers:?}");
    Vec::new()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    extract_inputs(1);
    Ok(())
}
