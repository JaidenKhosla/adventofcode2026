use std::{fs::File, io::Read};

pub fn day_4()
{
    let mut file = File::open("./inputs/day_4.txt").unwrap();

    let mut text = String::new();

    let _ = file.read_to_string(&mut text);

    let mut sum = 0;

    let longest_barcode = text.replace("\n", "");

    for line in text.split("\n")
    {
        
        let cheapest = get_minimum_instructions(line);
        // println!("{cheapest}");
        sum += cheapest;
    }

    println!("Part One: {sum}");
    println!("Part Two: {}", get_minimum_instructions(&longest_barcode));
}

pub fn get_minimum_instructions(line: &str) -> usize
{
    let max_instructions = line.len();
    let mut cheapest = max_instructions;
    
    let chars = line.chars().collect::<Vec<char>>();

    for size in 1..=max_instructions
    {
        let mut is_valid = true;
        let mut buffer = (0..size).map(|_| ' ').collect::<Vec<char>>();

        for char_idx in 0..max_instructions
        {
            let c = &chars[char_idx]; 

            if *c == '?' { continue; }
            else if buffer[char_idx%size] == ' ' { buffer[char_idx%size] = *c; } 
            else if buffer[char_idx%size] != *c
            {
                is_valid = false;
                break;
            }
        }

        // println!("{} -> {:?}", line, buffer);

        if is_valid
        {
            cheapest = cheapest.min(size);
            break;
        }
        
    }

    cheapest
}