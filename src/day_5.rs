use std::{collections::HashSet, fs::File, io::Read};

const MAX_INSTRUCTIONS: u32 = 3;

pub fn day_5()
{

    let mut file = File::open("./inputs/day_5.txt").unwrap();

    let mut instructions = String::new();

    let _ = file.read_to_string(&mut instructions);

    let instructions = instructions.split(" ").map(|a| String::from(a)).collect::<Vec<String>>();

    let mut permutations = HashSet::<u32>::new();

    for instruction in &instructions { permutations.insert(evaluate_instruction(&instruction, 0)); }

    let mut set = HashSet::<u32>::new();
    let mut set2 = HashSet::<u32>::new();


    for iter in 1..
    {
        let initial_size = permutations.len();

        let current_perms = permutations.iter().map(|a| *a).collect::<Vec<u32>>();

        for instruction in &instructions
        {
            for i in 0..initial_size
            {   
                let eval = evaluate_instruction(&instruction, current_perms[i]);

                if iter < MAX_INSTRUCTIONS 
                { 
                    set.insert(eval);
                    permutations.insert(eval);
                }
                
                if eval.to_string().len() <= 4 {
                    set2.insert(eval);
                    permutations.insert(eval);
                }
            }


        }
        
        if permutations.len() == initial_size
        {
            break;
        }
        
    }

    let p1 = set.iter().fold(0, |a,b| a+b);
    let p2 = set2.iter().fold(0, |a, b| a+b);

    println!("Part One: {p1}");
    println!("Part Two: {p2}");
}

fn evaluate_instruction(instruction: &str, mut initial_value: u32) -> u32
{

    let inner_instruction = instruction.get(1..instruction.len()-1).unwrap();

    let first_char = inner_instruction.get(0..1).unwrap();

    match first_char
    {
        "b" => {
            initial_value /= 10;
        },

        "o" => {
            initial_value = to_base(initial_value, 8);
        },

        "/" => {
            let a = inner_instruction.get(1..inner_instruction.len()).unwrap().parse::<u32>().unwrap();

            initial_value /= a;
        },

        "*" => {
            let a = inner_instruction.get(1..inner_instruction.len()).unwrap().parse::<u32>().unwrap();

            initial_value *= a;
        },

        _ => {
            if inner_instruction.contains("->")
            {
                let split = inner_instruction.split("->").collect::<Vec<&str>>();

                let a = split[0]; let b = split[1];

                initial_value = initial_value.to_string().replace(a, b).parse::<u32>().unwrap();
            }
            else {
                for c in inner_instruction.chars()
                {
                    initial_value = initial_value * 10 + c.to_digit(10).unwrap();
                }

            }
        }
    }

    initial_value
}

fn to_base(mut number: u32, base: u32) -> u32
{
    let mut res = String::new();

    while number > 0
    {
        res = (number%base).to_string() + &res;
        number /= base;
    }

    res.parse().unwrap_or(0)
}