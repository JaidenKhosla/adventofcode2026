use std::{fs::File, io::Read, collections::{LinkedList, HashSet}};

// const DIRS: [(i32, i32); 4];

#[derive(Debug)]
struct Region
{
    grid: Vec<Vec<char>>,
    robots: Vec<(usize, usize)>,
}

impl Region
{
    pub fn from(unparsed_region: &str) -> Self
    {
        let mut grid: Vec<Vec<char>> = Vec::new();
        let mut robots: Vec<(usize, usize)> = Vec::new();

        let lines = unparsed_region.split("\n");

        for line in lines
        {
            let row = grid.len();
            grid.push(Vec::new());

            let chars = line.chars().collect::<Vec<char>>();

            for c in 0..chars.len()
            {
                grid[row].push(chars[c]);
                if chars[c] == '@'
                {
                    robots.push((row, c));
                }
            }
        }

        Region
        {
            grid,
            robots
        }
    }

    pub fn cheapest_paths(&mut self) -> Vec<u32>
    {
        // println!("Calculating cost for A!");
        let mut costs: Vec<u32> = Vec::new();

        // println!("Robots: {:?}", self.robots);
        
        for robot in &self.robots
        {
            let mut queue: LinkedList<(usize, usize)> = LinkedList::new();
            let mut visited: HashSet<(usize, usize)> = HashSet::new();

            queue.push_back(*robot);
        
            let mut cheapest_cost = 0;

            'outer: while queue.len() > 0
            {
                let queue_size = queue.len();

                for _ in 0..queue_size
                {
                    let (curr_r, curr_c) = queue.pop_front().unwrap();
    
                    match self.grid[curr_r][curr_c]
                    {
                        '#' => {                        },
                        'S' => {
                            // println!("Coords: {:?}", (curr_r, curr_c));
                            break 'outer;
                        },

                        _ => {
                            for dy in -1..=1
                            {
                                for dx in -1..=1
                                {
                                    if (dy+dx as i32).abs() != 1
                                    {
                                        continue;
                                    }

                                    let new_r = dy + curr_r as i32;
                                    let new_c = dx + curr_c as i32;

                                    if new_r < 0 || new_r as usize >= self.grid.len() || new_c < 0 || new_c as usize >= self.grid[new_r as usize].len()
                                    {
                                        continue;
                                    }

                                    let coords = (new_r as usize, new_c as usize);

                                    if visited.contains(&coords) || self.grid[coords.0][coords.1] == '#'
                                    {
                                        continue;
                                    }

                                    queue.push_back(coords);
                                    visited.insert(coords);
                                }
                            }
                        }
                    }

                    self.grid[curr_r][curr_c] = '@';

                }


                // println!("STEPS: {cheapest_cost}");
                // println!("{}", self.grid.iter().map(|a| a.iter().collect::<String>()).collect::<Vec<String>>().join("\n"));
                cheapest_cost += 1;
            }

            costs.push(cheapest_cost);

            // println!("STARTING NEW BOT");
        }

        // println!("");

        costs
    }

}

pub fn day_10()
{
    let mut input = String::new();

    let _ = File::open("./inputs/day_10.txt").unwrap().read_to_string(&mut input);

    let unparsed_regions = input.split("\n\n").collect::<Vec<&str>>();

    let mut parsed_regions = unparsed_regions.iter().map(|x| Region::from(x)).collect::<Vec<Region>>();

    let cheapest_costs = parsed_regions.iter_mut().map(|x| x.cheapest_paths()).collect::<Vec<Vec<u32>>>();

    let part_one = cheapest_costs.iter().map(|a| a.iter().map(|x| *x as u64).reduce(|b,c| b + c).unwrap()).reduce(|a, b| a * b).unwrap();

    println!("Part One: {:?}", part_one);

}