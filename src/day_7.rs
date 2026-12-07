use std::{fs::File, io::Read, collections::{HashMap, HashSet, LinkedList}, sync::{Arc, Mutex}};

enum Action {
    AT((i32, i32)),
    BETWEEN(String, String),
    FROM(String, (i32, i32)),
}

pub fn day_7()
{
    let mut text = String::new();
    let _ = File::open("./inputs/day_7.txt").unwrap().read_to_string(&mut text);

    text = text.replace("\r", "");

    let mut eqs: HashMap<String, (Action, Vec<String>)> = HashMap::new();

    for line in text.split("\n")
    {
        let split = line.split(" ").map(|a| String::from(a)).collect::<Vec<String>>();

        if line.contains("is at")
        {
            let coords = get_coords(&split[3]);
            let title = split[0].clone();


            eqs.insert(title, ( Action::AT(coords), vec![]));
        
        } else if line.contains("from") {
            let coords = get_coords(&split[2]);

            let title = split[0].clone();
            let destination = split[4].clone();

            eqs.insert(title, ( Action::FROM(destination.clone(), coords), vec![destination]));

        } else if line.contains("is between")
        {
            let title = split[0].clone();
            
            let a = split[3].clone();
            let b = split[5].clone();

            eqs.insert(title, (Action::BETWEEN(a.clone(), b.clone()), vec![a,b]));
        }

    }

    // eqs.sort_by_key(|a| a.1.)
    let mut resolved: HashMap<String, (i32, i32)> = HashMap::new();


    let mut queue: LinkedList<String> = LinkedList::new();



    for key in eqs.keys()
    {
        queue.push_back(key.clone());
    }

    while !queue.is_empty() && !resolved.contains_key("SHOVEL")
    {
        println!("QUEUE: {:?}", queue);
        println!("PROCESSED: {:?}", resolved);
        let el = queue.pop_front().unwrap();

        let (action, dependencies) = eqs.get(&el).unwrap();
        
        // drop(equations);
        println!("{el} -> {:?}", dependencies);

        let mut dependencies_resolved = true;

        for dependency in dependencies
        {
            if !resolved.contains_key(dependency)
            {
                dependencies_resolved = false;
                break;
            }
        }

        if !dependencies_resolved
        {
            queue.push_back(el);
            continue;
        }


        
        println!("Evaluating: {el}");

        let res = match action
        {
            Action::AT(coords) => *coords,
            Action::FROM(from, res) => {
                let root_pos = *resolved.get(from).unwrap();

                (root_pos.0 + res.0, root_pos.1 + res.1)
            },
            Action::BETWEEN(a, b) => {
                let a_pos = *resolved.get(a).unwrap();
                let b_pos = *resolved.get(b).unwrap();

                ((a_pos.0+b_pos.0)/2, (a_pos.1+b_pos.1)/2)
            }
        };

        resolved.insert(el, res);

    }


    // println!("{:?}", resolved);

    println!("P1 SHOVEL: {:?}", resolved.get("SHOVEL").unwrap());

}

fn get_coords(unparsed_coords: &str) -> (i32, i32)
{
    let split = unparsed_coords.split(",").map(|a| String::from(a.replace("+", ""))).collect::<Vec<String>>();

    // println!("{:?}", split);

    ( split[0].parse().unwrap(), split[1].parse().unwrap())
}  