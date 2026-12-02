use std::{cmp::Ordering, collections::HashMap, fs::File, io::Read};

const REPEATING_PATTERN: &str = "roygbv";

pub fn day_2()
{
    let mut map: HashMap<char, usize> = HashMap::new();    

    let chars = REPEATING_PATTERN.chars().collect::<Vec<char>>();

    for idx in 0..REPEATING_PATTERN.len()
    {
        map.insert(chars[idx], idx);
    }

    let mut input_file = File::open("./inputs/day_2.txt").expect("Day 2 file not found!");

    let mut input_string = String::new();

    let _ = input_file.read_to_string(&mut input_string);

    let sequence = input_string.chars().collect::<Vec<char>>();


    let mut distance = 0;

    let mut curr_char = 'r';

    for c in sequence
    {
        let i_0 = *map.get(&curr_char).unwrap();
        let i_1 = *map.get(&c).unwrap();

        let dx = match i_0.cmp(&i_1)
        {
            Ordering::Equal => REPEATING_PATTERN.len(),
            Ordering::Less => i_1 - i_0,
            Ordering::Greater => REPEATING_PATTERN.len()-i_0 + i_1
        };

        curr_char = c;

        println!("{} -> {} = {}", curr_char, c, dx);

        distance += dx;
    }

    println!("Day 1 {distance}");

    
}