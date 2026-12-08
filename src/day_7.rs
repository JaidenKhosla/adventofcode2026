use std::{fs::File, io::Read, collections::{HashMap, HashSet, LinkedList}, sync::{Arc, Mutex}};

#[derive(Debug)]
enum Action {
    AT((i32, i32)),
    BETWEEN(String, String),
    InverseBetween(String, String),
    FROM(String, (i32, i32)),
}

pub fn day_7()
{
    let mut text = String::new();
    let _ = File::open("./inputs/day_7.txt").unwrap().read_to_string(&mut text);

    text = text.replace("\r", "");

    // let mut eqs: HashMap<String, (Action, Vec<String>)> = HashMap::new();
    let mut eqs: HashMap<String, Vec<(Action, Vec<String>)>> = HashMap::new();

    for line in text.split("\n")
    {
        let split = line.split(" ").map(|a| String::from(a)).collect::<Vec<String>>();

        if line.contains("is at")
        {
            let coords = get_coords(&split[3]);
            let title = split[0].clone();

            if !eqs.contains_key(&title)
            {
                eqs.insert(title.clone(), vec![]);
            }

            // eqs.insert(title, ( Action::AT(coords), vec![]));
            let _ = eqs.get_mut(&title).unwrap().push(( Action::AT(coords), vec![]));
        
        } else if line.contains("from") {
            let coords = get_coords(&split[2]);

            let title = split[0].clone();
            let destination = split[4].clone();

            
            if !eqs.contains_key(&title)
            {
                eqs.insert(title.clone(), vec![]);
            }

            let _ = eqs.get_mut(&title).unwrap().push(( Action::FROM(destination.clone(), coords), vec![destination.clone()]));

            if !eqs.contains_key(&destination)
            {
                eqs.insert(destination.clone(), vec![]);
            }

            let _ = eqs.get_mut(&destination).unwrap().push(( Action::FROM(title.clone(), (-coords.0, -coords.1)), vec![title.clone()]));

        } else if line.contains("is between")
        {
            let title = split[0].clone();
            
            let a = split[3].clone();
            let b = split[5].clone();

            if !eqs.contains_key(&title)
            {
                eqs.insert(title.clone(), vec![]);
            }

            eqs.get_mut(&title).unwrap().push((Action::BETWEEN(a.clone(), b.clone()), vec![a.clone(),b.clone()]));

            // if !eqs.contains_key(&a)
            // {
            //     eqs.insert(a.clone(), vec![]);
            // }

            // eqs.get_mut(&a).unwrap().push((Action::InverseBetween(title.clone(), b.clone()), vec![title.clone(), b.clone()]));

            // if !eqs.contains_key(&b)
            // {
            //     eqs.insert(b.clone(), vec![]);
            // }

            // eqs.get_mut(&b).unwrap().push((Action::InverseBetween(title.clone(), a.clone()), vec![title.clone(), a.clone()]));
        }

    }


    // eqs.sort_by_key(|a| a.1.)
    let mut resolved: HashMap<String, (i32, i32)> = HashMap::new();


    let mut queue: LinkedList<String> = LinkedList::new();

    let mut spares_populated = false;

    for key in eqs.keys()
    {
        queue.push_back(key.clone());
    }

    while !queue.is_empty()
    {
        let queue_size = queue.len();

        for _ in 0..queue_size
        {
            let el = queue.pop_front().unwrap();

            if resolved.contains_key(&el)
            {
                continue;
            }
    
            let collection = eqs.get(&el.clone()).unwrap();
            
            // drop(equations);
            // println!("{el} -> {:?}", dependencies);

            for eq in collection
            {

                let ( action, dependencies ) = eq;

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
                    break;
                }
                
                // println!("Evaluating: {el}");
        
                let res = match action
                {
                    Action::AT(coords) => {
                        // println!("{el} -> {:?}", coords);
                       *coords
                    },
                    Action::FROM(from, res) => {
                        let root_pos = *resolved.get(from).unwrap();
        
                        (root_pos.0 + res.0, root_pos.1 + res.1)
                    },
                    Action::BETWEEN(a, b) => {
                        let a_pos = *resolved.get(a).unwrap();
                        let b_pos = *resolved.get(b).unwrap();
        
                        ((a_pos.0+b_pos.0)/2, (a_pos.1+b_pos.1)/2)
                    },
    
                    Action::InverseBetween(root, additional_point ) => {
                        println!("Inverse action evaluated!");
                        let root_pos = *resolved.get(root).unwrap();
                        let additional_pos = *resolved.get(additional_point).unwrap();
    
                        (2*root_pos.0 - additional_pos.0, 2*root_pos.1 - additional_pos.1)
                    }
                };
        
                resolved.insert(el.clone(), res);
                break;
            }

            if !resolved.contains_key(&el)
            {
                queue.push_back(el);
            }
        }


        if queue.len() == queue_size
        {
           break;
        }
    }

    println!("EQS: {:?}", eqs);
    println!("Queue: {:?}", queue);
    println!("Resolved: {:?}", resolved);
    println!("Resolved Size: {} Queue Size: {}", resolved.len(), queue.len());
    println!("P1 SHOVEL: {:?}", resolved.get("SHOVEL").unwrap());
    println!("P2 X: {:?}", resolved.get("DPKR").unwrap());

    // println!("{:?}", resolved);
}

fn get_coords(unparsed_coords: &str) -> (i32, i32)
{
    let split = unparsed_coords.split(",").map(|a| String::from(a.replace("+", ""))).collect::<Vec<String>>();

    // println!("{:?}", split);

    ( split[0].parse().unwrap(), split[1].parse().unwrap())
}  