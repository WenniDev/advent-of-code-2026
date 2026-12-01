use std::fs;

fn main() {
    let input_str = fs::read_to_string("input.txt").expect("Cannot find input file");
    let mut input_vec: Vec<&str> = input_str.lines().collect();
    input_vec.sort();
    let mut input_uniq = input_vec.clone();
    input_uniq.dedup();
    let mut result: Vec<(&str, usize)> = input_uniq.iter().map(|uniq| (*uniq, input_vec.iter().filter(|x| *x == uniq).count())).collect();
    result.sort_by_key(|&(_, c)| c);
    for (n, c) in &result {
        println!("{n}: {c}");
    }
}
