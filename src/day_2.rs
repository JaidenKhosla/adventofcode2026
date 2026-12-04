use std::{cmp::Ordering, collections::HashMap, fs::File, io::Read};

const REPEATING_PATTERN: &str = "roygbv";

pub fn calculate_distance(distance_map: &HashMap<char, usize>, a: &char, b: &char) -> usize
{
    let i_0 = *distance_map.get(a).unwrap();
    let i_1 = *distance_map.get(b).unwrap();


    let dx = match i_0.cmp(&i_1)
    {
        Ordering::Equal => REPEATING_PATTERN.len(),
        Ordering::Less => i_1 - i_0,
        Ordering::Greater => REPEATING_PATTERN.len()-i_0 + i_1
    };

    return dx;
}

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
    let mut counter: HashMap<char, u32> = HashMap::new();

    for c in &sequence
    {
        counter.insert(*c, *counter.get(c).unwrap_or(&0)+1);
    }

    let mut distance = 0;

    let mut curr_char = 'r';

    for c in &sequence
    {
        let dx = calculate_distance(&map, &curr_char, &c);

        curr_char = *c;

        // println!("{} -> {} = {}", curr_char, c, dx);

        distance += dx;
    }

    
    curr_char = 'r';
    let mut rearranged_string = String::new();
    let mut distance_2 = 0;

    for _ in 0..sequence.len()
    {
        let keys = counter.keys().map(|k| *k).filter(|k| *counter.get(&k).unwrap() > 0).collect::<Vec<char>>();
        
        let mut largest_char = keys[0];
        let mut largest_distance: usize = calculate_distance(&map, &curr_char, &largest_char);

        for key in keys
        {
            
            let dx = calculate_distance(&map, &curr_char, &key);

            if dx > largest_distance
            {
                largest_char = key;
                largest_distance = dx;
            }
        }
        
        rearranged_string.push(largest_char);
        counter.insert(largest_char, counter.get(&largest_char).unwrap()-1);
        
        curr_char = largest_char;
        
        distance_2 += largest_distance;
    }

    println!("Part 1 {distance}");
    // println!("{rearranged_string}");
    println!("Part 2 {distance_2}");
    
}