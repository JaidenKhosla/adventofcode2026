use std::{collections::{BTreeMap, HashMap, HashSet, LinkedList}, fs::File, io::Read};

const DESIRED_KEY: u32 = 2026;
const KNOWN_POSITIONS: [(u32, usize, usize); 3] = [(1, 47, 30), (2, 29, 59), (3, 56, 35)];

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


    let vertices = adj_map.keys().map(|x| *x).collect::<HashSet<u32>>();
    

    let res = solve(&mut adj_map, &vertices);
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

pub fn solve(adj_map: &mut HashMap<u32, HashSet<u32>>, available_vertices: &HashSet<u32>) -> u32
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

    let distance_to = |a, b| {
        let a_coords = positions.get(&a).unwrap();
        let b_coords = positions.get(&b).unwrap();

        return (u32::pow(a_coords.0.max(b_coords.0) - a_coords.0.min(b_coords.0), 2) + u32::pow(a_coords.1.max(b_coords.1) - a_coords.1.min(b_coords.1), 2))
    };
    
    type info = (u32, i32, i32, i32);

    let triltration_vars = KNOWN_POSITIONS.map(|(ID, x, y)| (ID.clone(), x as i32, y as i32, distance_to(ID, DESIRED_KEY) as i32)).into_iter().collect::<Vec<info>>();  

    let coefficients = |a: &info, b: &info| [2*(b.1 - a.1), 2*(b.2 - a.2), a.3 - b.3 + b.1*b.1 - a.1*a.1 + b.2*b.2 - a.2*a.2];

    let eq_0 = coefficients(&triltration_vars[1], &triltration_vars[0]);
    let eq_1 = coefficients(&triltration_vars[2], &triltration_vars[1]);

    println!("MATRIX: {:?} {:?}", eq_0, eq_1);


    0u32  
}