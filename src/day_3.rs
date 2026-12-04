use std::{cmp::Ordering, collections::HashSet, fs::File, io::Read, hash::Hash};


pub fn day_3()
{
    let mut file = File::open("./inputs/day_3.txt").unwrap();

    let mut text = String::new();

    let _ = file.read_to_string(&mut text);

    let mut vertices = Vec::<(usize,  usize)>::new();
    let mut map: Vec<(Vec<bool>, Vec<usize>)> = Vec::new();

    for line in text.split("\n")
    {
        let r_i = map.len();
        map.push((Vec::new(), Vec::new()));

        let mut c_i = 0;

        for c in line.chars()
        {
            map[r_i].0.push(c == '#');
            if c == '#'
            {
                map[r_i].1.push(c_i);
                vertices.push((r_i, c_i));
            }

            c_i+=1;
        }
    }

    let mut squares = 0u32;

    let rows = map.len();

    for row_i in 0..rows
    {
        let row = &map[row_i]; 
        let row_size = row.1.len();

        for i_0 in 0..row_size
        {
            for i_1 in i_0+1..row_size
            {
                let c_0 = row.1[i_0];
                let c_1 = row.1[i_1];

                let dx = c_1 - c_0;

                if row_i+dx >= rows
                {
                    break;
                }

                let r_0 = row_i + dx;


                if map[r_0].0[c_0] && map[r_0].0[c_1]
                {
                    squares+=1;
                }

            }
        }
    }

    let mut all_squares = HashSet::<(String, usize, usize, String)>::new();
    let vertice_size = vertices.len();

    for i_0 in 0..vertice_size
    {
        for i_1 in i_0+1..vertice_size
        {
            let vertice_a = &vertices[i_0];
            let vertice_b = &vertices[i_1];

            let dx = vertice_a.1 as i32 - vertice_b.1 as i32;
            let dy = vertice_a.0 as i32 - vertice_b.0 as i32;

            let potential_vertice_0 = (vertice_a.0 as i32 + dx, vertice_a.1 as i32 -dy);
            let potential_vertice_1 = (vertice_b.0 as i32 + dx, vertice_b.1 as i32 -dy);

            let is_valid = |x: (i32, i32)| x.0 >= 0 && (x.0 as usize) < map.len() && x.1 >= 0 && (x.1 as usize) < map[x.0 as usize].0.len(); 

            if !is_valid(potential_vertice_0) || !is_valid(potential_vertice_1)
            {
                continue;
            }

            let potential_vertice_0 = ( potential_vertice_0.0 as usize, potential_vertice_0.1 as usize);
            let potential_vertice_1 = ( potential_vertice_1.0 as usize, potential_vertice_1.1 as usize);

            if map[potential_vertice_0.0].0[potential_vertice_0.1] && map[potential_vertice_1.0].0[potential_vertice_1.1]
            {
                let length = ((dx*dx+dy*dy) as f32).sqrt().to_string();
                let (c_y, c_x) = ((vertice_a.0+vertice_b.0+potential_vertice_0.0+potential_vertice_1.0) / 4, (vertice_a.1+vertice_b.1+potential_vertice_0.1+potential_vertice_1.1) / 4);
                
                let slope = |point: (usize, usize)| (c_y as f32 - point.0 as f32)/(c_x as f32 - point.1 as f32);

                let mut smallest = f32::MAX;

                for s in [potential_vertice_0, potential_vertice_1, *vertice_a, *vertice_b].map(|point| slope(point))
                {
                    smallest = smallest.min(s);
                }

                all_squares.insert((length, c_x, c_y, smallest.to_string()));
            }

        }
    }
    println!("Part One: {squares}");
    println!("Part Two: {}", all_squares.len());
}
