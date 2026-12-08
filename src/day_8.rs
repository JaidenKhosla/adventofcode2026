use std::{fs::File, io::Read};

pub fn day_8()
{
    let mut input = String::new();

    let _ = File::open("./inputs/day_8.txt").unwrap().read_to_string(&mut input);

    let lines = input.split("\n").map(|x| x.split(": ").nth(1).unwrap()).collect::<Vec<&str>>();

    println!("{:?}", lines);

    let seed: String = lines[0].to_string();
    let start_idx = lines[1].parse::<usize>().unwrap();
    let length = lines[2].parse::<usize>().unwrap();

    let mut password = seed;
    let mut i = 0usize;

    while password.len() < start_idx+length
    {
        password += &password[i..=i+i].chars().rev().collect::<String>();
        
        println!("Step {}: {password}", i+1);
        
        i+=1;
    }

    let generated_password = &password[start_idx-1..start_idx+length-1];

    println!("{generated_password}");
}