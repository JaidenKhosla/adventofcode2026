use std::{collections::{HashMap, HashSet, LinkedList}, fs::File, io::Read};

pub fn day_6()
{
    let mut file = File::open("./inputs/day_6.txt").unwrap();

    let mut text = String::new();

    let _ = file.read_to_string(&mut text);

    let mut adj_map = HashMap::<u32, HashSet<u32>>::new();

    for line in text.split("\n")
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
    let mut visited = HashMap::<u32, bool>::new();
    

    let res = solve(&mut adj_map, &vertices, &mut visited);
    println!("RES: {res}");
}


pub fn solve(adj_map: &mut HashMap<u32, HashSet<u32>>, available_vertices: &HashSet<u32>, visited: &mut HashMap<u32, bool>) -> u32
{
    println!("AVAIL_VERTICES: {:?}", available_vertices);

    let corners = available_vertices.iter().filter(|key| adj_map.get(key).unwrap().len() == 2).map(|a| *a).collect::<Vec<u32>>();

        

    let mut next = HashSet::<u32>::new();

    let mut queue = LinkedList::<u32>::new();
    
    for corner in corners
    {
        queue.push_back(corner);
    }

    while !queue.is_empty()
    {
        let vertice = queue.pop_front().unwrap();

        if adj_map.get(&vertice).unwrap().len() == 4
        {
            next.insert(vertice);
        }
        else {

            visited.insert(vertice, true);

            
            for neighbor in adj_map.get(&vertice).unwrap()
            {
                if *visited.get(neighbor).unwrap_or(&false)
                {   
                    continue;
                }

                queue.push_back(*neighbor);
            }
        }
    }

    for quad in &next
    {
        let set = adj_map.get_mut(&quad).unwrap();

        let values = set.iter().map(|x|*x).collect::<Vec<u32>>();

        for value in &values
        {
            if *visited.get(value).unwrap_or(&false)
            {
                let _ = set.remove(value);
            }
        }

    }

    // println!("NEXT: {:?}\n", next);

    if next.len() == 1
    {
        return *next.iter().nth(0).unwrap();
    }

    return solve(adj_map, &next, visited);
}