use std::{collections::{BTreeMap, HashMap, HashSet, LinkedList}, fs::File, io::Read};

const DESIRED_KEY: u32 = 2026;

pub fn day_6()
{
    let mut file = File::open("./inputs/day_6.txt").unwrap();

    let mut text = String::new();

    let _ = file.read_to_string(&mut text);

    let mut adj_map = HashMap::<u32, HashSet<u32>>::new();

    for line in text.trim().replace("\r", "").split("\n")
    {
        let splitted_line = line.split("-").collect::<Vec<&str>>();

        let source = splitted_line[0].parse::<u32>().unwrap();
        let destinations = splitted_line[1].split(",").map(|x| x.parse::<u32>().unwrap()).collect::<Vec<u32>>();

        if !adj_map.contains_key(&source)
        {
            adj_map.insert(source, HashSet::new());
        }

        for dest in destinations
        {
            if !adj_map.contains_key(&dest)
            {
                adj_map.insert(dest, HashSet::new());
            }
            let _ = adj_map.get_mut(&dest).unwrap().insert(source);
            let _ = adj_map.get_mut(&source).unwrap().insert(dest);
        }
    }

    let mut known_positions = HashMap::new();

    known_positions.insert(1, (47, 30));
    known_positions.insert(2, (29, 59));
    known_positions.insert(3, (56, 35));

    let vertices = adj_map.keys().map(|x| *x).collect::<HashSet<u32>>();
    

    let res = solve(&mut adj_map, &vertices, &known_positions);
    println!("RES: {res}");
}

fn to_string(positions: &HashMap<u32, (u32, u32)>, corner_distance: usize) -> String
{
    let mut grid = (0..=corner_distance).map(|_| (0..=corner_distance as u32).collect::<Vec<u32>>()).collect::<Vec<Vec<u32>>>();

    for (key, (x, y)) in positions
    {
        grid[*y as usize][*x as usize] = *key;
    }

    let vert_delim = format!("\n{}\n", (0..=corner_distance).map(|_| " |  ").into_iter().collect::<Vec<&str>>().join(" "));

    grid.into_iter().rev().map(|r| r.into_iter().map(|x| format!("{:0>4}", x)).collect::<Vec<String>>().join("-")).collect::<Vec<String>>().join(&vert_delim)
}

fn bfs(adj_map: &HashMap<u32, HashSet<u32>>, starting_node: u32) -> HashMap<u32, u32>
{
    let mut distance_map = HashMap::new();
    let mut visited = HashSet::<u32>::new();

    let mut queue = LinkedList::<u32>::new();

    queue.push_back(starting_node);
    visited.insert(starting_node);

    let mut curr_distance = 0;


    while !queue.is_empty()
    {
        let curr_size = queue.len();
        // println!("{:?}", queue);

        for _ in 0..curr_size
        {
            let curr = queue.pop_front().unwrap();

            distance_map.insert(curr, curr_distance);

            
            for neighbor in adj_map.get(&curr).unwrap()
            {
                if !visited.contains(neighbor)
                {
                    queue.push_back(*neighbor);
                    let _ = visited.insert(*neighbor);
                }
            }
        }

        curr_distance += 1;
    }


    distance_map
}

pub fn solve(adj_map: &mut HashMap<u32, HashSet<u32>>, available_vertices: &HashSet<u32>, known_positions: &HashMap<u32, (u32, u32)>) -> u32
{

    let mut corners = available_vertices.iter().filter(|key| adj_map.get(key).unwrap().len() == 2).map(|a| *a).collect::<Vec<u32>>();

    corners.sort();

    println!("bfs_1");
    let map_0: HashMap<u32, u32> = bfs(adj_map, corners[0]);
    println!("bfs_1 done");

    let mut center_map = map_0.clone();

    for i in 1..corners.len()
    {
        let new_map = bfs(&adj_map, corners[i]);

        let center_map_keys = center_map.keys().map(|a| *a).collect::<Vec<u32>>();

        for key in center_map_keys
        {
            if center_map.get(&key) != new_map.get(&key)
            {
                center_map.remove(&key);
            }
        }
    }

    let center_node = *center_map.keys().nth(0).unwrap();

    println!("Center: {center_node}");


    let mut corner_2 = corners[1];
    let mut corner_distance = *map_0.get(&corner_2).unwrap();

    for corner_i in 1..4
    {
        let corner_i = corners[corner_i];
        let distance = *map_0.get(&corner_i).unwrap();

        if distance < corner_distance
        {
            corner_2 = corner_i;
            corner_distance = distance;
        }
    }

    let map_1 = bfs(adj_map, corner_2);

    // println!("MAP 0: {:?}", map_0);
    // println!("MAP 1: {:?}", map_1);

    let mut row_sums: BTreeMap<u32, HashSet<u32>> = BTreeMap::new();

    for vertice in available_vertices
    {
        let vertice = *vertice;
        
        if vertice == corners[0] || vertice == corner_2
        {
            continue;
        }

        let row_sum = map_0.get(&vertice).unwrap() + map_1.get(&vertice).unwrap();
        
        if !row_sums.contains_key(&row_sum)
        {
            row_sums.insert(row_sum, HashSet::new());
        }

        let _ = row_sums.get_mut(&row_sum).unwrap().insert(vertice);
    }

    // println!("pos: {:?}", row_sums);

    let mut positions : HashMap<u32, (u32, u32)> = HashMap::new();

    positions.insert(corners[0], (0,0));
    positions.insert(corner_2, (corner_distance, 0));

    let mut y = 0u32;

    for row in row_sums.values()
    {
        for col in row
        {
            // println!("pair {} {}", map_0.get(col).unwrap(), y);
            let distance = map_0.get(col).unwrap() - y;

            positions.insert(*col, (distance, y));
        }

        y += 1;
    }
    println!("Corner Distance: {corner_distance}");
    println!("{}", to_string(&positions, corner_distance as usize));


    // println!("Unrotated position: {:?}", positions);

    // let position_keys = positions.keys().map(|a| *a).collect::<Vec<u32>>();

    // let center_position = *positions.get(&center_node).unwrap();
    // for known_0 in 1..size
    // {
    //     for known_1 in known_0+1..size
    //     {
    //         let pos_0 = *known_positions.get(&known_0).unwrap();
    //         let pos_1 = *known_positions.get(&known_1).unwrap();

    //         let mut rel_pos_0 = *positions.get(&known_0).unwrap();
    //         let mut rel_pos_1 = *positions.get(&known_1).unwrap();

    //         //ROTATED_POS {4: (2, 2), 1: (1, 2), 2: (2, 0), 3: (2, 2), 8: (0, 1), 5: (1, 0), 7: (2, 0), 6: (1, 1), 9: (2, 1)}
    //         while pos_0.0.cmp(&pos_1.0) != rel_pos_0.0.cmp(&rel_pos_1.0) || pos_0.1.cmp(&pos_1.1) != rel_pos_0.1.cmp(&rel_pos_1.1)
    //         {   
    //             for key in &position_keys
    //             {
    //                 let position: (u32, u32) = *positions.get(&key).unwrap();
    //                 positions.insert(*key, (center_position.0 + center_position.1 - position.1, position.0 + center_position.1 - center_position.0));


    //             }

    //             println!("ROTATED_POS {:?}", positions);

    //             rel_pos_0 = *positions.get(&known_0).unwrap();
    //             rel_pos_1 = *positions.get(&known_1).unwrap();
    //         }
            
    //     }
    // }

    // println!("{:?}", positions);

    // let actual_root_pos =  *known_positions.get(&1).unwrap();
    // let rel_position = *positions.get(&DESIRED_KEY).unwrap();
    // let rel_root_position = *positions.get(&1).unwrap();

    // let final_pos = (actual_root_pos.0 + rel_position.0 - rel_root_position.0, 
    //     actual_root_pos.1 + rel_position.1 - rel_root_position.1);

    // println!("{:?}", final_pos);
    0u32

    // let mut next = HashSet::<u32>::new();

    // let mut queue = LinkedList::<u32>::new();
    
    // for corner in corners
    // {
    //     queue.push_back(corner);
    // }

    // while !queue.is_empty()
    // {
    //     let vertice = queue.pop_front().unwrap();

    //     if adj_map.get(&vertice).unwrap().len() == 4
    //     {
    //         next.insert(vertice);
    //     }
    //     else {

    //         visited.insert(vertice, true);

            
    //         for neighbor in adj_map.get(&vertice).unwrap()
    //         {
    //             if *visited.get(neighbor).unwrap_or(&false)
    //             {   
    //                 continue;
    //             }

    //             queue.push_back(*neighbor);
    //         }
    //     }
    // }

    // for quad in &next
    // {
    //     let set = adj_map.get_mut(&quad).unwrap();

    //     let values = set.iter().map(|x|*x).collect::<Vec<u32>>();

    //     for value in &values
    //     {
    //         if *visited.get(value).unwrap_or(&false)
    //         {
    //             let _ = set.remove(value);
    //         }
    //     }

    // }

    // // println!("NEXT: {:?}\n", next);

    // if next.len() == 1
    // {
    //     return *next.iter().nth(0).unwrap();
    // }

    // return solve(adj_map, &next, visited);
}