use std::{collections::{BinaryHeap, HashMap, HashSet}, fs::File, io::{BufRead, Read}};

    pub fn day_1()
    {   
        let mut input_file = File::open("./inputs/day_1.txt").expect("Day 1 file not found!");
    
        let mut input = String::new();
    
        let _ = input_file.read_to_string(&mut input);
    
        let mut freq: HashMap<u32, u32> = HashMap::new();
    
        for line in input.split("\n")
        {
            let id: u32 = line.parse().expect("Line not a number!");
    
            let initial_value = freq.get(&id).or(Some(&0)).unwrap();
    
            freq.insert(id, *initial_value+1);
        }
    
        let mut keys = freq.keys().collect::<Vec<&u32>>();
    
        keys.sort_by(|a, b| freq.get(*b).unwrap().cmp(freq.get(*a).unwrap()));
        
    
        let res_1 = keys[0] * keys[1] * keys[2];
        let res_2 = keys[keys.len()-1] * keys[keys.len()-2] * keys[keys.len()-3];
    
        println!("Part One: {res_1}");
        println!("Part Two: {res_2}");
    }