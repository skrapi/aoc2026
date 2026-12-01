use std::{collections::HashMap, fs, ops::Index};

fn extract_inputs(day: usize) -> Vec<usize> {
    let file_path = format!("input/{}.txt", day);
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let inputs = extract_inputs(1);
    println!("The answer is {}", solve_day_1_2(inputs));
    Ok(())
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
