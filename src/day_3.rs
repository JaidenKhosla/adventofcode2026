use std::{fs::File, io::Read};

pub fn day_3()
{
    let mut file = File::open("./inputs/day_3.txt").unwrap();

    let mut text = String::new();

    let _ = file.read_to_string(&mut text);
 

    let grid = text.split("\n").collect::<Vec<&str>>();

    let mut flags: Vec<Vec<usize>> = Vec::new();
    let mut is_square: Vec<Vec<bool>> = Vec::new();


    for r in 0..grid.len()
    {
        flags.push(Vec::new());
        is_square.push(Vec::new());

        let chars = grid[r].chars().collect::<Vec<char>>();

        for c in 0..chars.len()
        {
            if chars[c] == '#'
            {
                flags[r].push(c);
            }

            is_square[r].push(chars[c] == '#');
        }
    }


    let mut squares = 0u32;

    for r in 0..flags.len()
    {
        for c_0 in 0..flags[r].len()
        {
            for c_1 in c_0+1..flags[r].len()
            {
                let dx = c_1 - c_0;

                let r_1 = r + dx;

                if r_1 >= flags.len()
                {
                    break;
                }

                if(is_square[r_1][c_0] && is_square[r_1][c_1])
                {
                    squares += 1;
                }

            }
        }
    }

    println!("{squares}")
}